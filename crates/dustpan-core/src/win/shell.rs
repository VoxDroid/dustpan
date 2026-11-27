//! Drives, and the parts of the shell that only show things.

use std::io;

use windows::Win32::Storage::FileSystem::{GetDiskFreeSpaceExW, GetLogicalDrives, GetVolumeInformationW};
use windows::Win32::System::Com::{
    COINIT_APARTMENTTHREADED, COINIT_DISABLE_OLE1DDE, CoInitializeEx, CoTaskMemFree, CoUninitialize,
};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{SHOpenFolderAndSelectItems, SHParseDisplayName, ShellExecuteW};
use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;
use windows::core::{PCWSTR, w};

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

/// Run `work` with COM ready, on a thread of its own so the caller's may be anything.
fn with_com(work: impl FnOnce() -> io::Result<()> + Send) -> io::Result<()> {
    std::thread::scope(|scope| {
        std::thread::Builder::new()
            .spawn_scoped(scope, || {
                // SAFETY: a new thread asks for the model the shell wants.
                let started =
                    unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED | COINIT_DISABLE_OLE1DDE) };
                if started.is_err() {
                    return Err(io::Error::other("Windows could not get ready"));
                }
                let answer = work();
                // SAFETY: pairs with the successful CoInitializeEx on this thread.
                unsafe { CoUninitialize() };
                answer
            })?
            .join()
            .unwrap_or_else(|_| Err(io::Error::other("Windows could not get ready")))
    })
}

/// The shell's own name for something, freed when dropped.
struct Name(*mut ITEMIDLIST);

impl Drop for Name {
    fn drop(&mut self) {
        // SAFETY: SHParseDisplayName made it with this allocator, and it is freed only here.
        unsafe { CoTaskMemFree(Some(self.0.cast_const().cast())) };
    }
}

/// Only on a thread where COM is ready.
fn parse(text: &str) -> io::Result<Name> {
    let text = terminated(text)?;
    let mut name = Name(std::ptr::null_mut());
    // SAFETY: the string is terminated and `name.0` is valid for writes.
    unsafe { SHParseDisplayName(PCWSTR(text.as_ptr()), None, &mut name.0, 0, None) }.map_err(failed)?;
    if name.0.is_null() {
        return Err(io::ErrorKind::NotFound.into());
    }
    Ok(name)
}

/// True when the shell can find this. Opens nothing.
#[cfg_attr(not(test), allow(dead_code))]
pub fn shell_knows(text: &str) -> io::Result<bool> {
    with_com(|| parse(text).map(drop)).map(|()| true)
}

pub fn select_in_explorer(path: &str) -> io::Result<()> {
    with_com(|| {
        let name = parse(path)?;
        // SAFETY: the name is alive. With no items, it itself is what gets selected.
        unsafe { SHOpenFolderAndSelectItems(name.0, None, 0) }.map_err(failed)
    })
}

/// Open one of the shell's own folders. Not for paths: opening a file would run it.
pub fn open_shell_folder(folder: &'static str) -> io::Result<()> {
    let folder = terminated(folder)?;
    with_com(move || {
        // SAFETY: all strings are terminated and outlive the call.
        let answer = unsafe {
            ShellExecuteW(
                None,
                w!("open"),
                PCWSTR(folder.as_ptr()),
                None,
                None,
                SW_SHOWNORMAL,
            )
        };
        // Anything up to 32 is an error.
        if answer.0 as usize > 32 {
            Ok(())
        } else {
            Err(io::Error::last_os_error())
        }
    })
}
