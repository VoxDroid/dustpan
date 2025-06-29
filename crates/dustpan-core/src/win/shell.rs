//! Drives, and the parts of the shell that only show things.

use std::io;

use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetLogicalDrives, GetVolumeInformationW};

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

/// The name of the volume, or '' when it has none or does not say.
pub fn volume_label(root: &str) -> String {
    let Ok(root) = terminated(root) else {
        return String::new();
    };
    let mut name = [0u16; 261];
    // SAFETY: the string is terminated and the slice carries its own length.
    let told =
        unsafe { GetVolumeInformationW(PCWSTR(root.as_ptr()), Some(&mut name), None, None, None, None) };
    if told.is_err() {
        return String::new();
    }
    let length = name.iter().position(|&c| c == 0).unwrap_or(name.len());
    String::from_utf16_lossy(&name[..length])
}
