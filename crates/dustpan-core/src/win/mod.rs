//! Every call into Windows. Nothing outside this module is unsafe.

use windows::core::PCWSTR;
use windows::Win32::Storage::FileSystem::GetDriveTypeW;

/// A path as Windows takes it.
pub(crate) fn terminated(path: &str) -> Vec<u16> {
    path.encode_utf16().chain([0]).collect()
}

pub fn drive_type(root: &str) -> u32 {
    let root = terminated(root);
    // SAFETY: `root` is a terminated string.
    unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) }
}
