//! Drives, and the parts of the shell that only show things.

use std::io;

use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetLogicalDrives};

use super::{drive_type, failed, terminated};

const FIXED: u32 = 3;

pub fn fixed_drives() -> Vec<String> {
    // SAFETY: takes nothing and only answers.
    let present = unsafe { GetLogicalDrives() };
    (0..26u8)
        .filter(|n| present & (1 << n) != 0)
        .map(|n| format!("{}:\\", char::from(b'A' + n)))
        .filter(|root| drive_type(root) == FIXED)
        .collect()
}

/// `(total, free)` bytes, as far as this user may use them.
pub fn space(root: &str) -> io::Result<(u64, u64)> {
    let root = terminated(root)?;
    let (mut free, mut total) = (0u64, 0u64);
    // SAFETY: the string is terminated, and both numbers are valid for writes.
    unsafe { GetDiskFreeSpaceExW(PCWSTR(root.as_ptr()), Some(&mut free), Some(&mut total), None) }
        .map_err(failed)?;
    Ok((total, free))
}
