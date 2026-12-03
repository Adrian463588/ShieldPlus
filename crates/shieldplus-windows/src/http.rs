use std::{
    ffi::c_void,
    fs::{self, File},
    io::Write,
    path::Path,
};

use windows::{
    Win32::{
        Foundation::GetLastError,
        Networking::WinHttp::{
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, WINHTTP_DISABLE_REDIRECTS, WINHTTP_FLAG_SECURE,
            WINHTTP_OPTION_DISABLE_FEATURE, WINHTTP_QUERY_LOCATION, WINHTTP_QUERY_STATUS_CODE,
            WinHttpCloseHandle, WinHttpConnect, WinHttpOpen, WinHttpOpenRequest,
            WinHttpQueryDataAvailable, WinHttpQueryHeaders, WinHttpReadData,
            WinHttpReceiveResponse, WinHttpSendRequest, WinHttpSetOption, WinHttpSetTimeouts,
        },
    },
    core::PCWSTR,
};

use crate::wide_null;

const ALLOWED_HTTPS_HOSTS: &[&str] = &[
    "api.github.com",
    "github.com",
    "objects.githubusercontent.com",
    "release-assets.githubusercontent.com",
    "codeload.github.com",
];

const MAX_REDIRECT_HOPS: usize = 5;

#[derive(Debug)]
pub enum HttpFetchError {
    InvalidUrl(String),
    Offline(String),
    HttpStatus { status: u32, detail: String },
    TooLarge { limit_bytes: usize },
    Io(String),
}

impl std::fmt::Display for HttpFetchError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidUrl(msg) | Self::Offline(msg) | Self::Io(msg) => f.write_str(msg),
            Self::HttpStatus { status, detail } => write!(f, "HTTP {status}: {detail}"),
            Self::TooLarge { limit_bytes } => {
                write!(f, "Download exceeded maximum allowed {limit_bytes} bytes.")
            }
        }
    }
}

impl std::error::Error for HttpFetchError {}

/// Validates `url` as an approved HTTPS URL targeting an allowlisted GitHub host.
///
/// # Errors
/// Returns `HttpFetchError::InvalidUrl` for non-HTTPS schemes, credentials, or disallowed hosts.
pub fn parse_allowed_https_url(url: &str) -> Result<(String, u16, String), HttpFetchError> {
    let trimmed = url.trim();
    let Some(rest) = trimmed.strip_prefix("https://") else {
        return Err(HttpFetchError::InvalidUrl(
            "Only HTTPS URLs are permitted for update checks.".to_owned(),
        ));
    };
    let (authority, path_part) = match rest.find('/') {
        Some(idx) => (&rest[..idx], &rest[idx..]),
        None => (rest, "/"),
    };
    if authority.is_empty() || authority.contains('@') {
        return Err(HttpFetchError::InvalidUrl(
            "Invalid HTTPS authority.".to_owned(),
        ));
    }
    let (host, port) = match authority.rsplit_once(':') {
        Some((h, p)) => {
            let parsed_port = p
                .parse::<u16>()
                .map_err(|_| HttpFetchError::InvalidUrl("Invalid HTTPS port.".to_owned()))?;
            (h, parsed_port)
        }
        None => (authority, 443_u16),
    };
    let lower_host = host.to_ascii_lowercase();
    if !ALLOWED_HTTPS_HOSTS.contains(&lower_host.as_str()) {
        return Err(HttpFetchError::InvalidUrl(format!(
            "Host '{lower_host}' is not in the approved update source allowlist."
        )));
    }
    Ok((lower_host, port, path_part.to_owned()))
}

/// Fetches UTF-8 / binary bytes over OS `SChannel` TLS `WinHTTP` from an allowlisted HTTPS endpoint.
///
/// # Errors
/// Returns `HttpFetchError` if offline, TLS fails, status is non-2xx, or payload exceeds `max_bytes`.
pub fn fetch_https_bytes(
    url: &str,
    max_bytes: usize,
    timeout_ms: i32,
) -> Result<Vec<u8>, HttpFetchError> {
    let mut out = Vec::new();
    stream_https(url, max_bytes, timeout_ms, |chunk| {
        out.extend_from_slice(chunk);
        Ok(())
    })?;
    Ok(out)
}

/// Streams a verified allowlisted HTTPS download directly into `dest` (`tmp` + atomic rename).
///
/// # Errors
/// Returns `HttpFetchError` on network failure, non-2xx HTTP status, size cap breach, or disk write failure.
pub fn download_https_to_file(
    url: &str,
    dest: &Path,
    max_bytes: usize,
    timeout_ms: i32,
) -> Result<u64, HttpFetchError> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| HttpFetchError::Io(e.to_string()))?;
    }
    let tmp_path = dest.with_extension("part");
    let _ = fs::remove_file(&tmp_path);
    let mut file = File::create(&tmp_path).map_err(|e| HttpFetchError::Io(e.to_string()))?;
    let mut written = 0_u64;
    let res = stream_https(url, max_bytes, timeout_ms, |chunk| {
        file.write_all(chunk)
            .map_err(|e| HttpFetchError::Io(e.to_string()))?;
        written = written.saturating_add(chunk.len() as u64);
        Ok(())
    });
    drop(file);
    if let Err(err) = res {
        let _ = fs::remove_file(&tmp_path);
        return Err(err);
    }
    if dest.exists() {
        let _ = fs::remove_file(dest);
    }
    fs::rename(&tmp_path, dest).map_err(|e| {
        let _ = fs::remove_file(&tmp_path);
        HttpFetchError::Io(e.to_string())
    })?;
    Ok(written)
}

struct WinHttpHandle(*mut c_void);

impl Drop for WinHttpHandle {
    fn drop(&mut self) {
        if !self.0.is_null() {
            // SAFETY: Handle was returned by WinHttpOpen / Connect / OpenRequest.
            #[allow(unsafe_code)]
            unsafe {
                let _ = WinHttpCloseHandle(self.0);
            }
        }
    }
}

enum HopOutcome {
    Done,
    Redirect(String),
}

fn stream_https(
    start_url: &str,
    max_bytes: usize,
    timeout_ms: i32,
    mut on_chunk: impl FnMut(&[u8]) -> Result<(), HttpFetchError>,
) -> Result<(), HttpFetchError> {
    let mut current_url = start_url.to_owned();
    let user_agent = wide_null(concat!("ShieldPlus/", env!("CARGO_PKG_VERSION")));
    // SAFETY: `user_agent` is NUL-terminated UTF-16; WinHTTP session opened with OS proxy auto-detect.
    #[allow(unsafe_code)]
    let session = WinHttpHandle(unsafe {
        WinHttpOpen(
            PCWSTR(user_agent.as_ptr()),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            PCWSTR::null(),
            PCWSTR::null(),
            0,
        )
    });
    if session.0.is_null() {
        return Err(map_last_winhttp_error("Failed opening WinHTTP session."));
    }
    // SAFETY: Valid WinHTTP session handle with positive timeout values.
    #[allow(unsafe_code)]
    unsafe {
        let _ = WinHttpSetTimeouts(session.0, timeout_ms, timeout_ms, timeout_ms, timeout_ms);
    }

    for _hop in 0..=MAX_REDIRECT_HOPS {
        match fetch_single_hop(session.0, &current_url, max_bytes, &mut on_chunk)? {
            HopOutcome::Done => return Ok(()),
            HopOutcome::Redirect(next_url) => current_url = next_url,
        }
    }

    Err(HttpFetchError::HttpStatus {
        status: 310,
        detail: "Too many redirects from update server.".to_owned(),
    })
}

fn fetch_single_hop(
    session: *mut c_void,
    url: &str,
    max_bytes: usize,
    on_chunk: &mut impl FnMut(&[u8]) -> Result<(), HttpFetchError>,
) -> Result<HopOutcome, HttpFetchError> {
    let (host, port, path) = parse_allowed_https_url(url)?;
    let host_w = wide_null(&host);
    let path_w = wide_null(&path);
    let verb_w = wide_null("GET");
    let headers_w: Vec<u16> = "Accept: application/vnd.github+json\r\n"
        .encode_utf16()
        .collect();

    // SAFETY: `host_w` is NUL-terminated UTF-16; session handle stays live for this scope.
    #[allow(unsafe_code)]
    let conn = WinHttpHandle(unsafe { WinHttpConnect(session, PCWSTR(host_w.as_ptr()), port, 0) });
    if conn.0.is_null() {
        return Err(map_last_winhttp_error("Unable to connect to update host."));
    }
    // SAFETY: HTTPS flag enforces TLS without disabling certificate validation.
    #[allow(unsafe_code)]
    let req = WinHttpHandle(unsafe {
        WinHttpOpenRequest(
            conn.0,
            PCWSTR(verb_w.as_ptr()),
            PCWSTR(path_w.as_ptr()),
            PCWSTR::null(),
            PCWSTR::null(),
            std::ptr::null(),
            WINHTTP_FLAG_SECURE,
        )
    });
    if req.0.is_null() {
        return Err(map_last_winhttp_error(
            "Failed creating HTTPS update request.",
        ));
    }

    // Disable automatic redirects so every hop is re-validated against ALLOWED_HTTPS_HOSTS.
    let disable_redirects = WINHTTP_DISABLE_REDIRECTS;
    // SAFETY: Option value points to stack u32 matching `size_of::<u32>()`.
    #[allow(unsafe_code)]
    unsafe {
        let _ = WinHttpSetOption(
            Some(req.0),
            WINHTTP_OPTION_DISABLE_FEATURE,
            Some(std::slice::from_raw_parts(
                (&raw const disable_redirects).cast::<u8>(),
                size_of::<u32>(),
            )),
        );
        WinHttpSendRequest(req.0, Some(&headers_w), None, 0, 0, 0)
            .map_err(|_| map_last_winhttp_error("Unable to reach update server."))?;
        WinHttpReceiveResponse(req.0, std::ptr::null_mut())
            .map_err(|_| map_last_winhttp_error("No response received from update server."))?;
    }

    let status = query_status_code(req.0)?;
    if matches!(status, 301 | 302 | 303 | 307 | 308) {
        let location = query_location_header(req.0).ok_or_else(|| HttpFetchError::HttpStatus {
            status,
            detail: "Redirect response missing Location header.".to_owned(),
        })?;
        return Ok(HopOutcome::Redirect(location));
    }
    if !(200..300).contains(&status) {
        return Err(HttpFetchError::HttpStatus {
            status,
            detail: format!("Server returned status {status}."),
        });
    }

    let mut total = 0_usize;
    let mut buf = [0_u8; 16 * 1024];
    loop {
        let mut avail = 0_u32;
        // SAFETY: Valid request handle and output integer pointer.
        #[allow(unsafe_code)]
        unsafe {
            WinHttpQueryDataAvailable(req.0, &raw mut avail)
                .map_err(|_| map_last_winhttp_error("Connection dropped during download."))?;
        }
        if avail == 0 {
            break;
        }
        let want = usize::try_from(avail).unwrap_or(buf.len()).min(buf.len());
        let mut read = 0_u32;
        // SAFETY: `buf` holds at least `want` writable bytes.
        #[allow(unsafe_code)]
        unsafe {
            WinHttpReadData(
                req.0,
                buf.as_mut_ptr().cast::<c_void>(),
                u32::try_from(want).unwrap_or(16_384),
                &raw mut read,
            )
            .map_err(|_| map_last_winhttp_error("Error reading update payload."))?;
        }
        let n = read as usize;
        if n == 0 {
            break;
        }
        total = total.saturating_add(n);
        if total > max_bytes {
            return Err(HttpFetchError::TooLarge {
                limit_bytes: max_bytes,
            });
        }
        on_chunk(&buf[..n])?;
    }
    Ok(HopOutcome::Done)
}

fn query_status_code(req: *mut c_void) -> Result<u32, HttpFetchError> {
    let mut code = 0_u32;
    let mut len = u32::try_from(size_of::<u32>()).unwrap_or(4);
    let mut header_index = 0_u32;
    // SAFETY: Queries numeric HTTP status code into initialized stack `u32`.
    #[allow(unsafe_code)]
    let ok = unsafe {
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_STATUS_CODE
                | windows::Win32::Networking::WinHttp::WINHTTP_QUERY_FLAG_NUMBER,
            PCWSTR::null(),
            Some((&raw mut code).cast::<c_void>()),
            &raw mut len,
            &raw mut header_index,
        )
    };
    ok.map_err(|_| map_last_winhttp_error("Unable to read HTTP status code."))?;
    Ok(code)
}

fn query_location_header(req: *mut c_void) -> Option<String> {
    let mut wide_buf = vec![0_u16; 2048];
    let mut byte_len = u32::try_from(wide_buf.len() * 2).unwrap_or(4096);
    let mut header_index = 0_u32;
    // SAFETY: `wide_buf` owns `byte_len` writable bytes for UTF-16 Location URL.
    #[allow(unsafe_code)]
    let ok = unsafe {
        WinHttpQueryHeaders(
            req,
            WINHTTP_QUERY_LOCATION,
            PCWSTR::null(),
            Some(wide_buf.as_mut_ptr().cast::<c_void>()),
            &raw mut byte_len,
            &raw mut header_index,
        )
    };
    if ok.is_err() {
        return None;
    }
    let chars = (byte_len as usize) / 2;
    Some(
        String::from_utf16_lossy(&wide_buf[..chars.min(wide_buf.len())])
            .trim_end_matches('\0')
            .to_owned(),
    )
}

fn map_last_winhttp_error(context: &str) -> HttpFetchError {
    // SAFETY: Thread-local Win32 last error retrieval.
    #[allow(unsafe_code)]
    let code = unsafe { GetLastError().0 };
    // WinHTTP offline/connectivity codes: 12007 (name not resolved), 12029 (cannot connect),
    // 12002 (timeout), 12163 (connection aborted/offline).
    if matches!(code, 12002 | 12007 | 12029 | 12030 | 12031 | 12163) {
        HttpFetchError::Offline(format!(
            "{context} Device appears offline or update server is unreachable (code {code})."
        ))
    } else {
        HttpFetchError::Io(format!("{context} (WinHTTP error {code})"))
    }
}
