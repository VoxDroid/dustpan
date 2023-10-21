//! Every call into Windows. Nothing outside this module is unsafe.

use std::ffi::c_void;
use std::io;

use windows::core::{GUID, PCWSTR};
use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Storage::FileSystem::{
    CreateFileW, GetDriveTypeW, GetFinalPathNameByHandleW, FILE_FLAG_BACKUP_SEMANTICS, FILE_SHARE_DELETE,
    FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};

fn failed(error: windows::core::Error) -> io::Error {
    let code = error.code().0 as u32;
    if code & 0xFFFF_0000 == 0x8007_0000 {
        io::Error::from_raw_os_error((code & 0xFFFF) as i32)
    } else {
        io::Error::from_raw_os_error(code as i32)
    }
}

/// A path as Windows takes it.
pub(crate) fn terminated(path: &str) -> Vec<u16> {
    path.encode_utf16().chain([0]).collect()
}

/// An open handle that is closed again when dropped.
struct Handle(HANDLE);

impl Drop for Handle {
    fn drop(&mut self) {
        // SAFETY: the handle came from a successful CreateFileW and is closed only here.
        let _ = unsafe { CloseHandle(self.0) };
    }
}

/// Shares everything and opens folders too.
fn open(path: &str) -> io::Result<Handle> {
    let path = terminated(path);
    // SAFETY: `path` is a terminated string that lives until the call returns.
    unsafe {
        CreateFileW(
            PCWSTR(path.as_ptr()),
            0,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS,
            None,
        )
    }
    .map(Handle)
    .map_err(failed)
}

pub fn drive_type(root: &str) -> u32 {
    let root = terminated(root);
    // SAFETY: `root` is a terminated string.
    unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) }
}

/// The one real path of what `path` opens, past links, short names and made-up drives.
pub fn final_path(path: &str) -> io::Result<String> {
    let handle = open(path)?;
    let mut text = vec![0u16; 32768];
    // SAFETY: the handle is open and the slice carries its own length.
    let length = unsafe { GetFinalPathNameByHandleW(handle.0, &mut text, Default::default()) } as usize;
    if length == 0 || length >= text.len() {
        return Err(io::Error::last_os_error());
    }
    let text = String::from_utf16_lossy(&text[..length]);
    Ok(text.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(text))
}

/// Where Windows keeps one of its known folders, if it has it.
pub fn known_folder(id: u128) -> Option<String> {
    let id = GUID::from_u128(id);
    // SAFETY: `id` is a valid GUID. The string that comes back is read before it is freed,
    // and freed exactly once with the allocator Windows made it with.
    unsafe {
        let found = SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None).ok()?;
        let text = found.to_string().ok();
        CoTaskMemFree(Some(found.0.cast::<c_void>().cast_const()));
        text
    }
}
