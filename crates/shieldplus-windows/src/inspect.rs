use std::{fs::File, io::Read, os::windows::io::AsRawHandle, path::Path, ptr};

use shieldplus_contracts::security_intel::{SignatureTrustStatus, StaticPeInspection};
use windows::{
    Win32::{
        Foundation::{HANDLE, HWND},
        Security::{
            Cryptography::{
                CERT_CONTEXT, CERT_NAME_SIMPLE_DISPLAY_TYPE,
                CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED, CERT_QUERY_FORMAT_FLAG_BINARY,
                CERT_QUERY_OBJECT_FILE,
                Catalog::{
                    CATALOG_INFO, CryptCATAdminAcquireContext, CryptCATAdminCalcHashFromFileHandle,
                    CryptCATAdminEnumCatalogFromHash, CryptCATAdminReleaseCatalogContext,
                    CryptCATAdminReleaseContext, CryptCATCatalogInfoFromContext,
                },
                CertCloseStore, CertFreeCertificateContext, CertGetNameStringW, CryptMsgClose,
                CryptMsgGetAndVerifySigner, CryptQueryObject, HCERTSTORE,
            },
            WinTrust::{
                WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_FILE_INFO,
                WTD_CHOICE_FILE, WTD_REVOCATION_CHECK_NONE, WTD_REVOKE_NONE, WTD_STATEACTION_CLOSE,
                WTD_STATEACTION_VERIFY, WTD_UI_NONE, WinVerifyTrust,
            },
        },
    },
    core::PCWSTR,
};

use crate::{from_wide_nul, wide_null};

const MAX_HEADER_READ_BYTES: usize = 256 * 1024;
const TRUST_E_NOSIGNATURE_HR: i32 = 0x800B_0100_u32.cast_signed();
const TRUST_E_SUBJECT_FORM_UNKNOWN_HR: i32 = 0x800B_0003_u32.cast_signed();
const CERT_E_REVOKED_HR: i32 = 0x800B_010C_u32.cast_signed();
const TRUST_E_EXPLICIT_DISTRUST_HR: i32 = 0x800B_0111_u32.cast_signed();

#[derive(Default)]
struct ParsedPe {
    is_pe: bool,
    machine: Option<String>,
    is_64_bit: bool,
    subsystem: Option<String>,
    section_count: u16,
    section_names: Vec<String>,
    compile_timestamp_unix: Option<u32>,
    has_authenticode_dir: bool,
    warnings: Vec<String>,
}

/// Inspects a file's bounded PE headers and Windows Authenticode/Catalog signature trust (`E12-F04`).
/// Never executes the inspected target and never panics on malformed or truncated headers.
#[must_use]
pub fn inspect_pe_and_trust(path: &Path, sha256: impl Into<String>) -> StaticPeInspection {
    let path_str = path.to_string_lossy().into_owned();
    let sha256_str = sha256.into();

    let mut buffer = Vec::new();
    let read_err = match File::open(path) {
        Ok(file) => {
            let mut limited = file.take(MAX_HEADER_READ_BYTES as u64);
            if let Err(err) = limited.read_to_end(&mut buffer) {
                Some(format!("Failed reading file header: {err}"))
            } else {
                None
            }
        }
        Err(err) => Some(format!("Failed opening file: {err}")),
    };

    if let Some(error) = read_err {
        return StaticPeInspection {
            path: path_str,
            is_pe: false,
            machine: None,
            is_64_bit: false,
            subsystem: None,
            section_count: 0,
            section_names: Vec::new(),
            compile_timestamp_unix: None,
            has_authenticode_dir: false,
            signature_status: SignatureTrustStatus::Unknown,
            publisher: None,
            sha256: sha256_str,
            warnings: Vec::new(),
            error: Some(error),
        };
    }

    let mut parsed = parse_pe_bytes(&buffer);
    let (signature_status, publisher, trust_warning) = verify_file_signature(path);
    if let Some(warn) = trust_warning {
        parsed.warnings.push(warn);
    }
    if parsed.is_pe
        && !parsed.has_authenticode_dir
        && signature_status == SignatureTrustStatus::Unsigned
    {
        parsed.warnings.push(
            "No Authenticode security directory and no matching Windows catalog signature found."
                .to_owned(),
        );
    }

    StaticPeInspection {
        path: path_str,
        is_pe: parsed.is_pe,
        machine: parsed.machine,
        is_64_bit: parsed.is_64_bit,
        subsystem: parsed.subsystem,
        section_count: parsed.section_count,
        section_names: parsed.section_names,
        compile_timestamp_unix: parsed.compile_timestamp_unix,
        has_authenticode_dir: parsed.has_authenticode_dir,
        signature_status,
        publisher,
        sha256: sha256_str,
        warnings: parsed.warnings,
        error: None,
    }
}

fn read_u16_le(bytes: &[u8], offset: usize) -> Option<u16> {
    let slice = bytes.get(offset..offset.checked_add(2)?)?;
    Some(u16::from_le_bytes([slice[0], slice[1]]))
}

fn read_u32_le(bytes: &[u8], offset: usize) -> Option<u32> {
    let slice = bytes.get(offset..offset.checked_add(4)?)?;
    Some(u32::from_le_bytes([slice[0], slice[1], slice[2], slice[3]]))
}

fn parse_pe_bytes(bytes: &[u8]) -> ParsedPe {
    if bytes.len() < 64 || read_u16_le(bytes, 0) != Some(0x5A4D) {
        return ParsedPe::default();
    }
    let Some(e_lfanew) = read_u32_le(bytes, 0x3C).map(|v| v as usize) else {
        return ParsedPe::default();
    };
    let Some(sig) = read_u32_le(bytes, e_lfanew) else {
        return ParsedPe::default();
    };
    if sig != 0x0000_4550 {
        return ParsedPe::default();
    }

    let coff_offset = e_lfanew.saturating_add(4);
    let Some(machine_id) = read_u16_le(bytes, coff_offset) else {
        return ParsedPe::default();
    };
    let Some(section_count) = read_u16_le(bytes, coff_offset + 2) else {
        return ParsedPe::default();
    };
    let compile_timestamp_unix = read_u32_le(bytes, coff_offset + 4);
    let Some(opt_size) = read_u16_le(bytes, coff_offset + 16).map(usize::from) else {
        return ParsedPe::default();
    };
    let opt_offset = coff_offset.saturating_add(20);
    let opt_magic = read_u16_le(bytes, opt_offset);
    let is_64_bit = opt_magic == Some(0x020B);

    let subsystem = if opt_size >= 70 && matches!(opt_magic, Some(0x010B | 0x020B)) {
        read_u16_le(bytes, opt_offset + 68).map(subsystem_label)
    } else {
        None
    };

    // DataDirectory[4] = IMAGE_DIRECTORY_ENTRY_SECURITY (RVA/file offset + Size).
    let sec_dir_offset = match opt_magic {
        Some(0x010B) => Some(opt_offset + 96 + 4 * 8),
        Some(0x020B) => Some(opt_offset + 112 + 4 * 8),
        _ => None,
    };
    let has_authenticode_dir = sec_dir_offset
        .filter(|off| *off + 8 <= opt_offset + opt_size)
        .and_then(|off| {
            let addr = read_u32_le(bytes, off)?;
            let size = read_u32_le(bytes, off + 4)?;
            Some(addr > 0 && size > 0)
        })
        .unwrap_or(false);

    let mut warnings = Vec::new();
    if section_count == 0 {
        warnings.push("PE header reports zero sections.".to_owned());
    }

    let sections_start = opt_offset.saturating_add(opt_size);
    let capped_sections = usize::from(section_count.min(64));
    let mut section_names = Vec::with_capacity(capped_sections);
    for idx in 0..capped_sections {
        let entry_start = sections_start.saturating_add(idx * 40);
        let Some(raw_name) = bytes.get(entry_start..entry_start + 8) else {
            break;
        };
        let end = raw_name.iter().position(|&b| b == 0).unwrap_or(8);
        let name = String::from_utf8_lossy(&raw_name[..end]).into_owned();
        if name.to_ascii_uppercase().contains("UPX") {
            warnings.push(format!("Packed section marker detected ({name})."));
        }
        section_names.push(name);
    }

    ParsedPe {
        is_pe: true,
        machine: Some(machine_label(machine_id)),
        is_64_bit,
        subsystem,
        section_count,
        section_names,
        compile_timestamp_unix,
        has_authenticode_dir,
        warnings,
    }
}

fn machine_label(id: u16) -> String {
    match id {
        0x8664 => "x86_64 (AMD64)".to_owned(),
        0x014C => "x86 (I386)".to_owned(),
        0xAA64 => "ARM64".to_owned(),
        other => format!("0x{other:04X}"),
    }
}

fn subsystem_label(id: u16) -> String {
    match id {
        1 => "Native".to_owned(),
        2 => "Windows GUI".to_owned(),
        3 => "Windows CUI".to_owned(),
        9 => "Windows CE GUI".to_owned(),
        10 => "EFI Application".to_owned(),
        other => format!("Subsystem {other}"),
    }
}

fn verify_file_signature(path: &Path) -> (SignatureTrustStatus, Option<String>, Option<String>) {
    let status_hr = run_wintrust_file(path);
    match status_hr {
        0 => {
            let publisher = extract_embedded_publisher(path);
            (SignatureTrustStatus::Verified, publisher, None)
        }
        TRUST_E_NOSIGNATURE_HR | TRUST_E_SUBJECT_FORM_UNKNOWN_HR => {
            if let Some((cat_status, cat_publisher)) = verify_via_system_catalog(path) {
                (cat_status, cat_publisher, None)
            } else {
                (SignatureTrustStatus::Unsigned, None, None)
            }
        }
        CERT_E_REVOKED_HR | TRUST_E_EXPLICIT_DISTRUST_HR => (
            SignatureTrustStatus::Revoked,
            extract_embedded_publisher(path),
            Some("Authenticode certificate is revoked or explicitly untrusted.".to_owned()),
        ),
        other => (
            SignatureTrustStatus::Untrusted,
            extract_embedded_publisher(path),
            Some(format!(
                "WinVerifyTrust failed with HRESULT 0x{:08X}.",
                other.cast_unsigned()
            )),
        ),
    }
}

fn run_wintrust_file(path: &Path) -> i32 {
    let wide = wide_null(path);
    let mut file_info = WINTRUST_FILE_INFO {
        cbStruct: u32::try_from(size_of::<WINTRUST_FILE_INFO>()).unwrap_or(32),
        pcwszFilePath: PCWSTR(wide.as_ptr()),
        hFile: HANDLE::default(),
        pgKnownSubject: ptr::null_mut(),
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    let mut data = WINTRUST_DATA {
        cbStruct: u32::try_from(size_of::<WINTRUST_DATA>()).unwrap_or(88),
        dwUIChoice: WTD_UI_NONE,
        fdwRevocationChecks: WTD_REVOKE_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_REVOCATION_CHECK_NONE,
        ..WINTRUST_DATA::default()
    };
    data.Anonymous.pFile = &raw mut file_info;

    // SAFETY: `wide`, `file_info`, `action`, and `data` live across the synchronous `WinVerifyTrust` call,
    // and any allocated `hWVTStateData` is immediately closed below.
    #[allow(unsafe_code)]
    let hr = unsafe { WinVerifyTrust(HWND::default(), &raw mut action, (&raw mut data).cast()) };

    data.dwStateAction = WTD_STATEACTION_CLOSE;
    // SAFETY: Closes state data allocated by the matching `WTD_STATEACTION_VERIFY` call above.
    #[allow(unsafe_code)]
    unsafe {
        let _ = WinVerifyTrust(HWND::default(), &raw mut action, (&raw mut data).cast());
    }
    hr
}

fn extract_embedded_publisher(path: &Path) -> Option<String> {
    let wide = wide_null(path);
    let mut store = HCERTSTORE::default();
    let mut msg: *mut core::ffi::c_void = ptr::null_mut();
    // SAFETY: Queries embedded PKCS#7 Authenticode signature block in read-only mode.
    #[allow(unsafe_code)]
    let ok = unsafe {
        CryptQueryObject(
            CERT_QUERY_OBJECT_FILE,
            wide.as_ptr().cast(),
            CERT_QUERY_CONTENT_FLAG_PKCS7_SIGNED_EMBED,
            CERT_QUERY_FORMAT_FLAG_BINARY,
            0,
            None,
            None,
            None,
            Some(&raw mut store),
            Some(&raw mut msg),
            None,
        )
    };
    if ok.is_err() {
        return None;
    }

    let mut publisher = None;
    if !msg.is_null() {
        let mut signer_ctx: *mut CERT_CONTEXT = ptr::null_mut();
        // SAFETY: `msg` was initialized by `CryptQueryObject`; retrieved cert context is freed below.
        #[allow(unsafe_code)]
        let verified = unsafe {
            CryptMsgGetAndVerifySigner(msg.cast_const(), None, 0, Some(&raw mut signer_ctx), None)
        };
        if verified.is_ok() && !signer_ctx.is_null() {
            let mut name_buf = vec![0_u16; 256];
            // SAFETY: `signer_ctx` is non-null valid `CERT_CONTEXT` owned until `CertFreeCertificateContext`.
            #[allow(unsafe_code)]
            let written = unsafe {
                CertGetNameStringW(
                    signer_ctx.cast_const(),
                    CERT_NAME_SIMPLE_DISPLAY_TYPE,
                    0,
                    None,
                    Some(&mut name_buf),
                )
            };
            if written > 1 {
                let text = from_wide_nul(&name_buf);
                if !text.is_empty() {
                    publisher = Some(text);
                }
            }
            // SAFETY: Releases certificate context returned by `CryptMsgGetAndVerifySigner`.
            #[allow(unsafe_code)]
            unsafe {
                let _ = CertFreeCertificateContext(Some(signer_ctx.cast_const()));
            }
        }
        // SAFETY: Closes message handle allocated by `CryptQueryObject`.
        #[allow(unsafe_code)]
        unsafe {
            let _ = CryptMsgClose(Some(msg.cast_const()));
        }
    }
    if !store.is_invalid() {
        // SAFETY: Closes certificate store allocated by `CryptQueryObject`.
        #[allow(unsafe_code)]
        unsafe {
            let _ = CertCloseStore(Some(store), 0);
        }
    }
    publisher
}

fn verify_via_system_catalog(path: &Path) -> Option<(SignatureTrustStatus, Option<String>)> {
    let file = File::open(path).ok()?;
    let handle = HANDLE(file.as_raw_handle());
    let mut cat_admin: isize = 0;
    // SAFETY: Acquires read-only Windows catalog administrator handle and releases it below.
    #[allow(unsafe_code)]
    unsafe {
        CryptCATAdminAcquireContext(&raw mut cat_admin, None, None).ok()?;
    }

    let mut hash_len = 0_u32;
    // SAFETY: Queries required hash length for open file handle.
    #[allow(unsafe_code)]
    let _ = unsafe { CryptCATAdminCalcHashFromFileHandle(handle, &raw mut hash_len, None, None) };
    if hash_len == 0 || hash_len > 128 {
        // SAFETY: Releases acquired catalog admin context on early return.
        #[allow(unsafe_code)]
        unsafe {
            let _ = CryptCATAdminReleaseContext(cat_admin, 0);
        }
        return None;
    }

    let mut hash = vec![0_u8; hash_len as usize];
    // SAFETY: `hash` buffer matches `hash_len`.
    #[allow(unsafe_code)]
    let hashed = unsafe {
        CryptCATAdminCalcHashFromFileHandle(
            handle,
            &raw mut hash_len,
            Some(hash.as_mut_ptr()),
            None,
        )
    };
    if !hashed.as_bool() {
        // SAFETY: Releases catalog admin context on failure.
        #[allow(unsafe_code)]
        unsafe {
            let _ = CryptCATAdminReleaseContext(cat_admin, 0);
        }
        return None;
    }

    // SAFETY: Enumerates first matching Windows catalog containing the file hash.
    #[allow(unsafe_code)]
    let cat_info = unsafe { CryptCATAdminEnumCatalogFromHash(cat_admin, &hash, None, None) };
    let mut outcome = None;
    if cat_info != 0 {
        let mut info = CATALOG_INFO {
            cbStruct: u32::try_from(size_of::<CATALOG_INFO>()).unwrap_or(524),
            wszCatalogFile: [0_u16; 260],
        };
        // SAFETY: `cat_info` is a valid catalog handle freed immediately below.
        #[allow(unsafe_code)]
        let got_info = unsafe { CryptCATCatalogInfoFromContext(cat_info, &raw mut info, 0) };
        if got_info.is_ok() {
            let cat_path_str = from_wide_nul(&info.wszCatalogFile);
            let cat_path = Path::new(&cat_path_str);
            let hr = run_wintrust_file(cat_path);
            let status = match hr {
                0 => SignatureTrustStatus::Verified,
                CERT_E_REVOKED_HR | TRUST_E_EXPLICIT_DISTRUST_HR => SignatureTrustStatus::Revoked,
                _ => SignatureTrustStatus::Untrusted,
            };
            let publisher = extract_embedded_publisher(cat_path)
                .or_else(|| Some("Microsoft Windows Catalog".to_owned()));
            outcome = Some((status, publisher));
        }
        // SAFETY: Releases catalog entry handle returned by `CryptCATAdminEnumCatalogFromHash`.
        #[allow(unsafe_code)]
        unsafe {
            let _ = CryptCATAdminReleaseCatalogContext(cat_admin, cat_info, 0);
        }
    }

    // SAFETY: Releases catalog admin context acquired above.
    #[allow(unsafe_code)]
    unsafe {
        let _ = CryptCATAdminReleaseContext(cat_admin, 0);
    }
    outcome
}
