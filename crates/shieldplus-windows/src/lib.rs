#![cfg(windows)]

pub mod fs;
pub mod inspection;
pub mod integrity;
pub mod network;
pub mod pipe;
pub mod system;

use std::ffi::OsStr;
use std::os::windows::ffi::OsStrExt;

/// Converts a UTF-8 or OS string into a NUL-terminated UTF-16 buffer for Win32 APIs.
#[must_use]
pub(crate) fn wide_null(value: impl AsRef<OsStr>) -> Vec<u16> {
    value
        .as_ref()
        .encode_wide()
        .chain(std::iter::once(0))
        .collect()
}

/// Converts a NUL-terminated UTF-16 slice into a lossy Rust `String`.
#[must_use]
pub(crate) fn from_wide_nul(slice: &[u16]) -> String {
    let end = slice.iter().position(|&ch| ch == 0).unwrap_or(slice.len());
    String::from_utf16_lossy(&slice[..end])
}
