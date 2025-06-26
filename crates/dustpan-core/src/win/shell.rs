//! Drives, and the parts of the shell that only show things.

use windows::Win32::Storage::FileSystem::GetLogicalDrives;

use super::drive_type;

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
