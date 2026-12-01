use std::{
    fs::{File, OpenOptions},
    io::{self, Read, Seek, SeekFrom},
    os::windows::{
        fs::{MetadataExt, OpenOptionsExt},
        io::AsRawHandle,
    },
    path::{Component, Path, PathBuf, Prefix},
    time::Duration,
};

use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use windows::{
    Win32::{
        Foundation::{FILETIME, HANDLE, HWND, TRUST_E_NOSIGNATURE},
        Security::{
            Cryptography::{CERT_NAME_SIMPLE_DISPLAY_TYPE, CertGetNameStringW},
            WinTrust::{
                WINTRUST_ACTION_GENERIC_VERIFY_V2, WINTRUST_DATA, WINTRUST_DATA_0,
                WINTRUST_FILE_INFO, WTD_CACHE_ONLY_URL_RETRIEVAL, WTD_CHOICE_FILE,
                WTD_DISABLE_MD2_MD4, WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT,
                WTD_STATEACTION_CLOSE, WTD_STATEACTION_VERIFY, WTD_UI_NONE,
                WTHelperGetProvSignerFromChain, WTHelperProvDataFromStateData, WinVerifyTrust,
            },
        },
        Storage::FileSystem::{
            FILE_ATTRIBUTE_REPARSE_POINT, FILE_FLAG_OPEN_REPARSE_POINT, FILE_SHARE_READ,
        },
        System::{
            SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX},
            Threading::GetSystemTimes,
        },
    },
    core::PCWSTR,
};

const FILE_LIMIT: u64 = 64 * 1024 * 1024;

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FileObservation {
    pub bytes: u64,
    pub sha256: String,
    pub pe_machine: Option<u16>,
    pub pe_section_count: Option<u16>,
    pub signature: SignatureStatus,
    pub publisher: Option<String>,
}

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum SignatureStatus {
    VerifiedOffline,
    NoEmbeddedSignature,
    Unverified,
    NotApplicable,
}

fn valid_path(path: &Path) -> bool {
    let mut components = path.components();
    matches!(components.next(), Some(Component::Prefix(prefix)) if matches!(prefix.kind(), Prefix::Disk(_)))
        && components.next() == Some(Component::RootDir)
        && components.all(|component| match component {
            Component::Normal(value) => {
                let name = value.to_string_lossy().to_uppercase();
                let stem = name.split('.').next().unwrap_or_default().trim_end();
                let numbered = ["COM", "LPT"].iter().any(|prefix| {
                    stem.strip_prefix(prefix).is_some_and(|suffix| {
                        matches!(
                            suffix,
                            "1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9" | "¹" | "²" | "³"
                        )
                    })
                });
                !matches!(stem, "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$")
                    && !numbered
                    && !name.chars().any(|ch| {
                        ch.is_control() || matches!(ch, ':' | '*' | '?' | '"' | '<' | '>' | '|')
                    })
                    && !name.ends_with(['.', ' '])
            }
            _ => false,
        })
}

fn pe_metadata(file: &mut (impl Read + Seek)) -> io::Result<Option<(u16, u16)>> {
    let mut dos = [0; 64];
    if let Err(reason) = file.read_exact(&mut dos) {
        return if reason.kind() == io::ErrorKind::UnexpectedEof {
            Ok(None)
        } else {
            Err(reason)
        };
    }
    if !dos.starts_with(b"MZ") {
        return Ok(None);
    }
    let offset = u32::from_le_bytes([dos[60], dos[61], dos[62], dos[63]]);
    if !(64..=65_536).contains(&offset) {
        return Ok(None);
    }
    file.seek(SeekFrom::Start(u64::from(offset)))?;
    let mut header = [0; 24];
    if let Err(reason) = file.read_exact(&mut header) {
        return if reason.kind() == io::ErrorKind::UnexpectedEof {
            Ok(None)
        } else {
            Err(reason)
        };
    }
    if !header.starts_with(b"PE\0\0") {
        return Ok(None);
    }
    let machine = u16::from_le_bytes([header[4], header[5]]);
    let sections = u16::from_le_bytes([header[6], header[7]]);
    Ok((machine != 0 && (1..=96).contains(&sections)).then_some((machine, sections)))
}

/// Computes an observation from a read-only handle to a regular file on a fixed local drive.
///
/// # Errors
///
/// Returns an error for unsafe paths, files outside the size limit, and I/O failures.
pub fn observe_file(path: &Path) -> io::Result<FileObservation> {
    let reject = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "Choose a regular file on a fixed local drive.",
        )
    };
    if !valid_path(path)
        || !path.ancestors().last().is_some_and(|root| {
            super::fs::enumerate_fixed_drives().iter().any(|drive| {
                drive
                    .to_string_lossy()
                    .eq_ignore_ascii_case(&root.to_string_lossy())
            })
        })
    {
        return Err(reject());
    }
    let ancestors: Vec<_> = path.ancestors().collect();
    for ancestor in ancestors.into_iter().rev() {
        if std::fs::symlink_metadata(ancestor)?.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0
            != 0
        {
            return Err(reject());
        }
    }
    let mut file = OpenOptions::new()
        .read(true)
        .share_mode(FILE_SHARE_READ.0)
        .custom_flags(FILE_FLAG_OPEN_REPARSE_POINT.0)
        .open(path)?;
    let metadata = file.metadata()?;
    if !metadata.is_file() || metadata.file_attributes() & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
        return Err(reject());
    }
    if metadata.len() > FILE_LIMIT {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "File inspection supports files up to 64 MiB.",
        ));
    }
    let pe = pe_metadata(&mut file)?;
    file.rewind()?;
    let mut hasher = Sha256::new();
    let mut buffer = vec![0; 32 * 1024];
    let mut read_bytes = 0_u64;
    loop {
        let size = file.read(&mut buffer)?;
        if size == 0 {
            break;
        }
        read_bytes += size as u64;
        if read_bytes > metadata.len() {
            return Err(io::Error::other("The file changed during inspection."));
        }
        hasher.update(&buffer[..size]);
    }
    if read_bytes != metadata.len() {
        return Err(io::Error::other("The file changed during inspection."));
    }
    file.rewind()?;
    let (signature, publisher) = if pe.is_some() {
        verify_signature(&file, path)
    } else {
        (SignatureStatus::NotApplicable, None)
    };
    Ok(FileObservation {
        bytes: read_bytes,
        sha256: format!("{:x}", hasher.finalize()),
        pe_machine: pe.map(|value| value.0),
        pe_section_count: pe.map(|value| value.1),
        signature,
        publisher,
    })
}

#[allow(unsafe_code)]
fn verify_signature(file: &File, path: &Path) -> (SignatureStatus, Option<String>) {
    let name = super::wide_null(path);
    let mut info = WINTRUST_FILE_INFO {
        cbStruct: u32::try_from(size_of::<WINTRUST_FILE_INFO>()).unwrap_or_default(),
        pcwszFilePath: PCWSTR(name.as_ptr()),
        hFile: HANDLE(file.as_raw_handle()),
        ..Default::default()
    };
    let mut trust = WINTRUST_DATA {
        cbStruct: u32::try_from(size_of::<WINTRUST_DATA>()).unwrap_or_default(),
        dwUIChoice: WTD_UI_NONE,
        dwUnionChoice: WTD_CHOICE_FILE,
        Anonymous: WINTRUST_DATA_0 {
            pFile: &raw mut info,
        },
        dwStateAction: WTD_STATEACTION_VERIFY,
        dwProvFlags: WTD_CACHE_ONLY_URL_RETRIEVAL
            | WTD_DISABLE_MD2_MD4
            | WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT,
        ..Default::default()
    };
    let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
    // SAFETY: structs, path buffer and open read-only file outlive all WinTrust calls.
    // The provider pointers are checked and are used only before closing its state.
    unsafe {
        let status = WinVerifyTrust(HWND::default(), &raw mut action, (&raw mut trust).cast());
        let signer = if status == 0 && !trust.hWVTStateData.is_invalid() {
            let data = WTHelperProvDataFromStateData(trust.hWVTStateData);
            if data.is_null() {
                None
            } else {
                WTHelperGetProvSignerFromChain(data, 0, false, 0)
                    .as_ref()
                    .filter(|signer| signer.csCertChain > 0)
                    .and_then(|signer| signer.pasCertChain.as_ref())
                    .filter(|cert| !cert.pCert.is_null())
                    .and_then(|cert| {
                        let mut output = [0; 512];
                        let len = CertGetNameStringW(
                            cert.pCert,
                            CERT_NAME_SIMPLE_DISPLAY_TYPE,
                            0,
                            None,
                            Some(&mut output),
                        );
                        (len > 1).then(|| super::from_wide_nul(&output))
                    })
            }
        } else {
            None
        };
        trust.dwStateAction = WTD_STATEACTION_CLOSE;
        let _ = WinVerifyTrust(HWND::default(), &raw mut action, (&raw mut trust).cast());
        let signature = if status == 0 {
            SignatureStatus::VerifiedOffline
        } else if status == TRUST_E_NOSIGNATURE.0 {
            SignatureStatus::NoEmbeddedSignature
        } else {
            SignatureStatus::Unverified
        };
        (signature, signer)
    }
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DiskSnapshot {
    pub root: PathBuf,
    pub total_bytes: u64,
    pub free_bytes: u64,
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceSnapshot {
    pub cpu_percent: Option<u8>,
    pub memory_total_bytes: Option<u64>,
    pub memory_available_bytes: Option<u64>,
    pub disks: Vec<DiskSnapshot>,
}

#[allow(unsafe_code)]
fn cpu_ticks() -> Option<(u64, u64)> {
    let (mut idle, mut kernel, mut user) = (
        FILETIME::default(),
        FILETIME::default(),
        FILETIME::default(),
    );
    // SAFETY: Each output pointer refers to a writable FILETIME.
    unsafe {
        GetSystemTimes(
            Some(&raw mut idle),
            Some(&raw mut kernel),
            Some(&raw mut user),
        )
        .ok()?;
    }
    let ticks =
        |time: FILETIME| (u64::from(time.dwHighDateTime) << 32) | u64::from(time.dwLowDateTime);
    Some((ticks(idle), ticks(kernel).checked_add(ticks(user))?))
}

#[must_use]
#[allow(unsafe_code)]
pub fn sample_device() -> DeviceSnapshot {
    let start = cpu_ticks();
    std::thread::sleep(Duration::from_millis(350));
    let cpu_percent =
        start
            .zip(cpu_ticks())
            .and_then(|((start_idle, start_total), (idle, total))| {
                let interval = total.checked_sub(start_total)?;
                let idle_delta = idle.checked_sub(start_idle)?;
                let busy = interval.checked_sub(idle_delta)?;
                u8::try_from(busy.saturating_mul(100).checked_div(interval)?).ok()
            });
    let mut memory = MEMORYSTATUSEX {
        dwLength: u32::try_from(size_of::<MEMORYSTATUSEX>()).unwrap_or_default(),
        ..Default::default()
    };
    // SAFETY: memory is writable and dwLength describes exactly its initialized layout.
    let has_memory = unsafe { GlobalMemoryStatusEx(&raw mut memory).is_ok() };
    let disks = super::fs::enumerate_fixed_drives()
        .into_iter()
        .filter_map(|root| {
            let (total_bytes, free_bytes) = super::fs::query_disk_space(&root)?;
            Some(DiskSnapshot {
                root,
                total_bytes,
                free_bytes,
            })
        })
        .collect();
    DeviceSnapshot {
        cpu_percent,
        memory_total_bytes: has_memory.then_some(memory.ullTotalPhys),
        memory_available_bytes: has_memory.then_some(memory.ullAvailPhys),
        disks,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn observes_actual_file_without_executing_or_rewriting_it() {
        let folder = tempfile::tempdir().unwrap();
        let file = folder.path().join("benign.txt");
        std::fs::write(&file, b"abc").unwrap();
        let before = observe_file(&file).unwrap();
        assert_eq!(before.bytes, 3);
        assert_eq!(
            before.sha256,
            "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
        );
        assert!(before.pe_machine.is_none());
        assert!(matches!(before.signature, SignatureStatus::NotApplicable));
        std::fs::write(&file, b"changed").unwrap();
        assert_ne!(before.sha256, observe_file(&file).unwrap().sha256);
    }

    #[test]
    fn observes_actual_memory_and_cpu() {
        let sample = sample_device();
        assert!(sample.cpu_percent.is_some_and(|value| value <= 100));
        let total = sample.memory_total_bytes.unwrap();
        let available = sample.memory_available_bytes.unwrap();
        assert!(total > 0 && available <= total);
    }

    #[test]
    fn pe_metadata_is_bounded_and_does_not_invent_sections() {
        let mut input = vec![0; 88];
        input[..2].copy_from_slice(b"MZ");
        input[60..64].copy_from_slice(&64_u32.to_le_bytes());
        input[64..68].copy_from_slice(b"PE\0\0");
        input[68..70].copy_from_slice(&0x8664_u16.to_le_bytes());
        input[70..72].copy_from_slice(&2_u16.to_le_bytes());
        assert_eq!(
            pe_metadata(&mut std::io::Cursor::new(&input)).unwrap(),
            Some((0x8664, 2))
        );
        input[60..64].copy_from_slice(&u32::MAX.to_le_bytes());
        assert_eq!(
            pe_metadata(&mut std::io::Cursor::new(&input)).unwrap(),
            None
        );
    }

    #[test]
    fn file_inspection_refuses_nonlocal_and_device_names() {
        for path in [
            r"relative.exe",
            r"\\server\share\app.exe",
            r"C:\x.exe:stream",
            r"\\.\C:",
            r"C:\NUL.txt",
        ] {
            assert!(!valid_path(Path::new(path)), "{path}");
        }
        assert!(valid_path(Path::new(r"D:\approved\hello.exe")));
    }
}
