use std::{
    ffi::c_void,
    io,
    ptr::null_mut,
    time::{Duration, Instant},
};

use shieldplus_contracts::ipc::MAX_PIPE_FRAME_BYTES;
use windows::{
    Win32::{
        Foundation::{
            CloseHandle, ERROR_FILE_NOT_FOUND, ERROR_MORE_DATA, ERROR_PIPE_BUSY,
            ERROR_PIPE_CONNECTED, HANDLE, HLOCAL, INVALID_HANDLE_VALUE, LocalFree,
        },
        Security::{
            Authorization::{
                ConvertSidToStringSidW, ConvertStringSecurityDescriptorToSecurityDescriptorW,
                SDDL_REVISION_1,
            },
            CreateWellKnownSid, EqualSid, GetTokenInformation, PSECURITY_DESCRIPTOR, PSID,
            SECURITY_ATTRIBUTES, TOKEN_GROUPS, TOKEN_QUERY, TOKEN_USER, TokenGroups,
            TokenRestrictedSids, TokenUser, WinBuiltinAdministratorsSid,
        },
        Storage::FileSystem::{
            CreateFileW, FILE_FLAG_FIRST_PIPE_INSTANCE, FILE_GENERIC_READ, FILE_GENERIC_WRITE,
            FILE_SHARE_NONE, FlushFileBuffers, OPEN_EXISTING, PIPE_ACCESS_DUPLEX, ReadFile,
            WriteFile,
        },
        System::{
            Pipes::{
                ConnectNamedPipe, CreateNamedPipeW, DisconnectNamedPipe,
                GetNamedPipeClientProcessId, PIPE_READMODE_BYTE, PIPE_REJECT_REMOTE_CLIENTS,
                PIPE_TYPE_BYTE, PIPE_UNLIMITED_INSTANCES, PIPE_WAIT, WaitNamedPipeW,
            },
            Threading::{
                GetCurrentProcess, OpenProcess, OpenProcessToken, PROCESS_QUERY_LIMITED_INFORMATION,
            },
        },
    },
    core::{PCWSTR, PWSTR},
};

use crate::wide_null;

const BUFFER_SIZE: u32 = 64 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallerIdentity {
    pub pid: u32,
    pub sid: String,
    pub is_admin: bool,
    pub is_same_user: bool,
}

pub struct PipeStream {
    handle: HANDLE,
    disconnect_on_drop: bool,
}

// SAFETY: Win32 pipe HANDLEs can be transferred to a dedicated I/O worker thread.
#[allow(unsafe_code)]
unsafe impl Send for PipeStream {}

impl Drop for PipeStream {
    fn drop(&mut self) {
        if !self.handle.is_invalid() {
            // SAFETY: `self.handle` is a valid Win32 handle owned exclusively by this `PipeStream`.
            #[allow(unsafe_code)]
            unsafe {
                if self.disconnect_on_drop {
                    let _ = DisconnectNamedPipe(self.handle);
                }
                let _ = CloseHandle(self.handle);
            }
            self.handle = INVALID_HANDLE_VALUE;
        }
    }
}

impl PipeStream {
    /// Reads one length-prefixed frame bounded to `MAX_PIPE_FRAME_BYTES`.
    ///
    /// # Errors
    /// Returns an `io::Error` if the pipe closes or the length prefix exceeds the 1 MiB limit.
    pub fn read_frame(&mut self) -> io::Result<Vec<u8>> {
        let mut len_buf = [0_u8; 4];
        self.read_exact(&mut len_buf)?;
        let len = u32::from_le_bytes(len_buf) as usize;
        if len == 0 || len > MAX_PIPE_FRAME_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "IPC frame size is invalid or exceeds limit.",
            ));
        }
        let mut payload = vec![0_u8; len];
        self.read_exact(&mut payload)?;
        Ok(payload)
    }

    /// Writes one length-prefixed frame bounded to `MAX_PIPE_FRAME_BYTES`.
    ///
    /// # Errors
    /// Returns an `io::Error` if the payload exceeds `MAX_PIPE_FRAME_BYTES` or writing fails.
    pub fn write_frame(&mut self, payload: &[u8]) -> io::Result<()> {
        if payload.is_empty() || payload.len() > MAX_PIPE_FRAME_BYTES {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "IPC frame size is invalid or exceeds limit.",
            ));
        }
        let len = u32::try_from(payload.len())
            .map_err(|_| io::Error::new(io::ErrorKind::InvalidInput, "frame too large"))?;
        let mut frame = Vec::with_capacity(4 + payload.len());
        frame.extend_from_slice(&len.to_le_bytes());
        frame.extend_from_slice(payload);
        self.write_all(&frame)?;
        // SAFETY: `self.handle` is an open pipe handle.
        #[allow(unsafe_code)]
        unsafe {
            let _ = FlushFileBuffers(self.handle);
        }
        Ok(())
    }

    fn read_exact(&mut self, mut buf: &mut [u8]) -> io::Result<()> {
        while !buf.is_empty() {
            let chunk_len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
            let mut read = 0_u32;
            // SAFETY: `self.handle` is valid and `buf` points to writable memory of `chunk_len` bytes.
            #[allow(unsafe_code)]
            let res = unsafe {
                ReadFile(
                    self.handle,
                    Some(&mut buf[..chunk_len as usize]),
                    Some(&raw mut read),
                    None,
                )
            };
            res.map_err(|e| io::Error::other(e.to_string()))?;
            if read == 0 {
                return Err(io::Error::from(io::ErrorKind::UnexpectedEof));
            }
            buf = &mut buf[read as usize..];
        }
        Ok(())
    }

    fn write_all(&mut self, mut buf: &[u8]) -> io::Result<()> {
        while !buf.is_empty() {
            let chunk_len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
            let mut written = 0_u32;
            // SAFETY: `self.handle` is valid and `buf` points to readable memory of `chunk_len` bytes.
            #[allow(unsafe_code)]
            let res = unsafe {
                WriteFile(
                    self.handle,
                    Some(&buf[..chunk_len as usize]),
                    Some(&raw mut written),
                    None,
                )
            };
            res.map_err(|e| io::Error::other(e.to_string()))?;
            if written == 0 {
                return Err(io::Error::from(io::ErrorKind::WriteZero));
            }
            buf = &buf[written as usize..];
        }
        Ok(())
    }
}

/// Creates a bound Win32 named pipe server instance before waiting for clients.
///
/// # Errors
/// Returns an `io::Error` if SDDL parsing or `CreateNamedPipeW` fails.
pub fn bind_pipe_instance(
    pipe_name: &str,
    allow_authenticated_users: bool,
    first_instance: bool,
) -> io::Result<PipeStream> {
    let mut sddl = if allow_authenticated_users {
        // SYSTEM, Builtin Admins, LocalService: Full Control; Authenticated Users: Read/Write only.
        "D:(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;LS)(A;;GRGW;;;AU)".to_owned()
    } else {
        // Current user SID, Builtin Admins, Owner, and SYSTEM (covers both elevated split tokens and same-user callers).
        let mut base = "D:(A;;GA;;;SY)(A;;GA;;;BA)(A;;GA;;;OW)".to_owned();
        if let Ok(sid) = current_process_user_sid()
            && sid.starts_with("S-1-")
            && !sid.chars().any(|c| matches!(c, '(' | ')' | ';' | '\0'))
        {
            use std::fmt::Write;
            let _ = write!(base, "(A;;GA;;;{sid})");
        }
        base
    };
    for sid in current_process_restricted_service_sids() {
        use std::fmt::Write;
        let _ = write!(sddl, "(A;;GA;;;{sid})");
    }
    let wide_sddl = wide_null(&sddl);
    let mut sd = PSECURITY_DESCRIPTOR::default();
    // SAFETY: `wide_sddl` is NUL-terminated UTF-16; `sd` receives a LocalAlloc descriptor freed below.
    #[allow(unsafe_code)]
    unsafe {
        ConvertStringSecurityDescriptorToSecurityDescriptorW(
            PCWSTR(wide_sddl.as_ptr()),
            SDDL_REVISION_1,
            &raw mut sd,
            None,
        )
        .map_err(|e| io::Error::other(format!("SDDL parse failed: {e}")))?;
    }

    let sa = SECURITY_ATTRIBUTES {
        nLength: u32::try_from(size_of::<SECURITY_ATTRIBUTES>()).unwrap_or(0),
        lpSecurityDescriptor: sd.0,
        bInheritHandle: false.into(),
    };
    let open_mode = PIPE_ACCESS_DUPLEX
        | if first_instance {
            FILE_FLAG_FIRST_PIPE_INSTANCE
        } else {
            windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0)
        };
    let wide_name = wide_null(pipe_name);

    // SAFETY: `wide_name` is NUL-terminated; `sa` points to valid `SECURITY_ATTRIBUTES` during call.
    #[allow(unsafe_code)]
    let handle = unsafe {
        let created = CreateNamedPipeW(
            PCWSTR(wide_name.as_ptr()),
            open_mode,
            PIPE_TYPE_BYTE | PIPE_READMODE_BYTE | PIPE_WAIT | PIPE_REJECT_REMOTE_CLIENTS,
            PIPE_UNLIMITED_INSTANCES,
            BUFFER_SIZE,
            BUFFER_SIZE,
            5_000,
            Some(&raw const sa),
        );
        let _ = LocalFree(Some(HLOCAL(sd.0)));
        created
    };

    if handle.is_invalid() {
        return Err(io::Error::last_os_error());
    }
    Ok(PipeStream {
        handle,
        disconnect_on_drop: true,
    })
}

/// Waits for one local client on a previously bound pipe instance and inspects its token.
///
/// # Errors
/// Returns an `io::Error` if waiting or client token inspection fails.
pub fn wait_pipe_client(stream: PipeStream) -> io::Result<(PipeStream, CallerIdentity)> {
    // SAFETY: `stream.handle` is a newly created valid named pipe server instance.
    #[allow(unsafe_code)]
    let connected = unsafe { ConnectNamedPipe(stream.handle, None) };
    if let Err(err) = connected
        && err.code() != ERROR_PIPE_CONNECTED.to_hresult()
    {
        return Err(io::Error::other(format!("ConnectNamedPipe failed: {err}")));
    }

    let identity = inspect_pipe_client(stream.handle)?;
    Ok((stream, identity))
}

/// Creates a secured Win32 named pipe instance and waits for one local client connection,
/// verifying its OS process token and SID before returning.
///
/// # Errors
/// Returns an `io::Error` if SDDL parsing, pipe creation, client accept, or token inspection fails.
pub fn accept_pipe_client(
    pipe_name: &str,
    allow_authenticated_users: bool,
    first_instance: bool,
) -> io::Result<(PipeStream, CallerIdentity)> {
    let stream = bind_pipe_instance(pipe_name, allow_authenticated_users, first_instance)?;
    wait_pipe_client(stream)
}

/// Connects to an existing local named pipe server within `timeout`.
///
/// # Errors
/// Returns an `io::Error` if the pipe does not exist, access is denied, or waiting times out.
pub fn connect_pipe(pipe_name: &str, timeout: Duration) -> io::Result<PipeStream> {
    let wide_name = wide_null(pipe_name);
    let deadline = Instant::now() + timeout;
    loop {
        // SAFETY: `wide_name` is NUL-terminated UTF-16.
        #[allow(unsafe_code)]
        let res = unsafe {
            CreateFileW(
                PCWSTR(wide_name.as_ptr()),
                (FILE_GENERIC_READ | FILE_GENERIC_WRITE).0,
                FILE_SHARE_NONE,
                None,
                OPEN_EXISTING,
                windows::Win32::Storage::FileSystem::FILE_FLAGS_AND_ATTRIBUTES(0),
                None,
            )
        };
        match res {
            Ok(handle) if !handle.is_invalid() => {
                return Ok(PipeStream {
                    handle,
                    disconnect_on_drop: false,
                });
            }
            Ok(_) => return Err(io::Error::last_os_error()),
            Err(err) if err.code() == ERROR_PIPE_BUSY.to_hresult() && Instant::now() < deadline => {
                let remaining = deadline
                    .saturating_duration_since(Instant::now())
                    .as_millis()
                    .clamp(10, 500);
                // SAFETY: `wide_name` is NUL-terminated UTF-16.
                #[allow(unsafe_code)]
                unsafe {
                    let _ = WaitNamedPipeW(
                        PCWSTR(wide_name.as_ptr()),
                        u32::try_from(remaining).unwrap_or(500),
                    );
                }
            }
            Err(err)
                if err.code() == ERROR_FILE_NOT_FOUND.to_hresult() && Instant::now() < deadline =>
            {
                std::thread::sleep(Duration::from_millis(10));
            }
            Err(err) => {
                return Err(io::Error::new(
                    io::ErrorKind::NotConnected,
                    format!("Named pipe connect failed: {err}"),
                ));
            }
        }
    }
}

/// Inspects the OS process token of the connected named-pipe client. Fails closed on error.
fn inspect_pipe_client(pipe_handle: HANDLE) -> io::Result<CallerIdentity> {
    let mut pid = 0_u32;
    // SAFETY: `pipe_handle` is a connected server pipe handle.
    #[allow(unsafe_code)]
    unsafe {
        GetNamedPipeClientProcessId(pipe_handle, &raw mut pid)
            .map_err(|e| io::Error::new(io::ErrorKind::PermissionDenied, e.to_string()))?;
    }

    // SAFETY: Opening process with `PROCESS_QUERY_LIMITED_INFORMATION` only reads metadata/token.
    #[allow(unsafe_code)]
    let process = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid) }
        .map_err(|e| io::Error::new(io::ErrorKind::PermissionDenied, e.to_string()))?;
    let _proc_guard = OwnedWinHandle(process);

    let mut client_token = HANDLE::default();
    // SAFETY: `process` is a valid process handle and `client_token` receives a new handle.
    #[allow(unsafe_code)]
    unsafe {
        OpenProcessToken(process, TOKEN_QUERY, &raw mut client_token)
            .map_err(|e| io::Error::new(io::ErrorKind::PermissionDenied, e.to_string()))?;
    }
    let _token_guard = OwnedWinHandle(client_token);

    let client_sid = query_token_user_sid(client_token)?;
    let is_admin = is_token_admin(client_token)?;
    let server_sid = current_process_user_sid().unwrap_or_default();

    Ok(CallerIdentity {
        pid,
        is_same_user: !server_sid.is_empty() && client_sid == server_sid,
        sid: client_sid,
        is_admin,
    })
}

/// Returns the SID string of the current process token user.
///
/// # Errors
/// Returns an `io::Error` if the process token cannot be queried.
pub fn current_process_user_sid() -> io::Result<String> {
    let mut token = HANDLE::default();
    // SAFETY: `GetCurrentProcess()` returns a pseudo-handle that does not need closing; `token` is closed by guard.
    #[allow(unsafe_code)]
    unsafe {
        OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token)
            .map_err(|e| io::Error::other(e.to_string()))?;
    }
    let _guard = OwnedWinHandle(token);
    query_token_user_sid(token)
}

/// Returns whether the current process token has Builtin Administrators membership enabled.
#[must_use]
pub fn is_current_process_admin() -> bool {
    let mut token = HANDLE::default();
    // SAFETY: `GetCurrentProcess()` is always valid; `token` is wrapped in RAII guard.
    #[allow(unsafe_code)]
    let opened = unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) };
    if opened.is_err() {
        return false;
    }
    let _guard = OwnedWinHandle(token);
    is_token_admin(token).unwrap_or(false)
}

fn query_token_user_sid(token: HANDLE) -> io::Result<String> {
    let mut needed = 0_u32;
    // SAFETY: First call queries required buffer size.
    #[allow(unsafe_code)]
    let first = unsafe { GetTokenInformation(token, TokenUser, None, 0, &raw mut needed) };
    if let Err(err) = first
        && err.code() != ERROR_MORE_DATA.to_hresult()
        && needed == 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            err.to_string(),
        ));
    }
    let mut buffer = vec![0_u64; (needed as usize).div_ceil(size_of::<u64>())];
    // SAFETY: `buffer` is 8-byte aligned and sized at least `needed` bytes for `TOKEN_USER`.
    #[allow(unsafe_code)]
    unsafe {
        GetTokenInformation(
            token,
            TokenUser,
            Some(buffer.as_mut_ptr().cast::<c_void>()),
            needed,
            &raw mut needed,
        )
        .map_err(|e| io::Error::new(io::ErrorKind::PermissionDenied, e.to_string()))?;
    }
    // SAFETY: `GetTokenInformation(TokenUser)` initializes an aligned `TOKEN_USER` at start of `buffer`.
    #[allow(unsafe_code)]
    let sid = unsafe { (*buffer.as_ptr().cast::<TOKEN_USER>()).User.Sid };
    sid_ptr_to_string(sid)
}

fn current_process_restricted_service_sids() -> Vec<String> {
    let mut token = HANDLE::default();
    // SAFETY: `GetCurrentProcess()` is a pseudo-handle; `token` is closed by `OwnedWinHandle`.
    #[allow(unsafe_code)]
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY, &raw mut token) }.is_err() {
        return Vec::new();
    }
    let _guard = OwnedWinHandle(token);

    let mut needed = 0_u32;
    // SAFETY: First call queries `TOKEN_GROUPS` length for `TokenRestrictedSids`.
    #[allow(unsafe_code)]
    let _ = unsafe { GetTokenInformation(token, TokenRestrictedSids, None, 0, &raw mut needed) };
    if needed == 0 {
        return Vec::new();
    }
    let mut buffer = vec![0_u64; (needed as usize).div_ceil(size_of::<u64>())];
    // SAFETY: `buffer` is 8-byte aligned and sized at least `needed` bytes for `TOKEN_GROUPS`.
    #[allow(unsafe_code)]
    if unsafe {
        GetTokenInformation(
            token,
            TokenRestrictedSids,
            Some(buffer.as_mut_ptr().cast::<c_void>()),
            needed,
            &raw mut needed,
        )
    }
    .is_err()
    {
        return Vec::new();
    }
    // SAFETY: `buffer` holds an initialized `TOKEN_GROUPS` structure from `TokenRestrictedSids`.
    #[allow(unsafe_code)]
    let groups_header = unsafe { &*buffer.as_ptr().cast::<TOKEN_GROUPS>() };
    let count = groups_header.GroupCount as usize;
    let first_group_ptr = &raw const groups_header.Groups[0];
    let mut sids = Vec::new();
    for idx in 0..count {
        // SAFETY: `idx < GroupCount` fits within the returned `TOKEN_GROUPS` allocation.
        #[allow(unsafe_code)]
        let sid = unsafe { (*first_group_ptr.add(idx)).Sid };
        if let Ok(text) = sid_ptr_to_string(sid)
            && text.starts_with("S-1-5-80-")
        {
            sids.push(text);
        }
    }
    sids
}

fn sid_ptr_to_string(sid: PSID) -> io::Result<String> {
    let mut sid_pwstr = PWSTR(null_mut());
    // SAFETY: `sid` is a valid initialized Win32 `PSID`; `sid_pwstr` is freed via `LocalFree`.
    #[allow(unsafe_code)]
    unsafe {
        ConvertSidToStringSidW(sid, &raw mut sid_pwstr)
            .map_err(|e| io::Error::new(io::ErrorKind::PermissionDenied, e.to_string()))?;
        let text = sid_pwstr
            .to_string()
            .map_err(|e| io::Error::other(e.to_string()));
        let _ = LocalFree(Some(HLOCAL(sid_pwstr.0.cast::<c_void>())));
        text
    }
}

fn is_token_admin(token: HANDLE) -> io::Result<bool> {
    const SE_GROUP_ENABLED: u32 = 0x0000_0004;

    let mut sid_size = 68_u32;
    let mut admin_sid = vec![0_u8; sid_size as usize];
    // SAFETY: `admin_sid` holds `SECURITY_MAX_SID_SIZE` (68) bytes for `WinBuiltinAdministratorsSid`.
    #[allow(unsafe_code)]
    unsafe {
        CreateWellKnownSid(
            WinBuiltinAdministratorsSid,
            None,
            Some(PSID(admin_sid.as_mut_ptr().cast::<c_void>())),
            &raw mut sid_size,
        )
        .map_err(|e| io::Error::other(e.to_string()))?;
    }
    let built_in_admin_ptr = PSID(admin_sid.as_mut_ptr().cast::<c_void>());

    let mut needed = 0_u32;
    // SAFETY: First call queries `TOKEN_GROUPS` buffer length using `TOKEN_QUERY` only.
    #[allow(unsafe_code)]
    let first = unsafe { GetTokenInformation(token, TokenGroups, None, 0, &raw mut needed) };
    if let Err(err) = first
        && err.code() != ERROR_MORE_DATA.to_hresult()
        && needed == 0
    {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            err.to_string(),
        ));
    }
    let mut buffer = vec![0_u64; (needed as usize).div_ceil(size_of::<u64>())];
    // SAFETY: `buffer` is 8-byte aligned and sized at least `needed` bytes for `TOKEN_GROUPS`.
    #[allow(unsafe_code)]
    unsafe {
        GetTokenInformation(
            token,
            TokenGroups,
            Some(buffer.as_mut_ptr().cast::<c_void>()),
            needed,
            &raw mut needed,
        )
        .map_err(|e| io::Error::new(io::ErrorKind::PermissionDenied, e.to_string()))?;
    }
    // SAFETY: `buffer` starts with an initialized `TOKEN_GROUPS` header followed by `GroupCount` entries.
    #[allow(unsafe_code)]
    let groups_header = unsafe { &*buffer.as_ptr().cast::<TOKEN_GROUPS>() };
    let count = groups_header.GroupCount as usize;
    let first_group_ptr = &raw const groups_header.Groups[0];
    for idx in 0..count {
        // SAFETY: `idx < GroupCount` fits inside `needed` bytes returned by `GetTokenInformation`.
        #[allow(unsafe_code)]
        let group = unsafe { &*first_group_ptr.add(idx) };
        if (group.Attributes & SE_GROUP_ENABLED) != 0 {
            // SAFETY: Both SIDs are valid initialized Win32 SIDs.
            #[allow(unsafe_code)]
            if unsafe { EqualSid(group.Sid, built_in_admin_ptr) }.is_ok() {
                return Ok(true);
            }
        }
    }
    Ok(false)
}

struct OwnedWinHandle(HANDLE);

impl Drop for OwnedWinHandle {
    fn drop(&mut self) {
        if !self.0.is_invalid() {
            // SAFETY: Handle is exclusively owned by `OwnedWinHandle`.
            #[allow(unsafe_code)]
            unsafe {
                let _ = CloseHandle(self.0);
            }
        }
    }
}
