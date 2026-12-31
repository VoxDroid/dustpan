//! Every call into Windows. Nothing outside this module is unsafe.

pub mod recycle;
mod shell;

#[cfg(test)]
pub use shell::shell_knows;
pub use shell::{fixed_drives, open_shell_folder, select_in_explorer, space, volume_label};

use std::ffi::c_void;
use std::io;
use std::sync::OnceLock;

use windows::Win32::Foundation::{CloseHandle, HANDLE};
use windows::Win32::Security::Cryptography::{BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom};
use windows::Win32::Storage::FileSystem::{
    BY_HANDLE_FILE_INFORMATION, CreateDirectoryW, CreateFileW, DELETE, DeleteFileW,
    FILE_ATTRIBUTE_REPARSE_POINT, FILE_ATTRIBUTE_TAG_INFO, FILE_FLAG_BACKUP_SEMANTICS,
    FILE_FLAG_OPEN_REPARSE_POINT, FILE_FLAGS_AND_ATTRIBUTES, FILE_ID_INFO, FILE_READ_ATTRIBUTES,
    FILE_SHARE_DELETE, FILE_SHARE_READ, FILE_SHARE_WRITE, FIND_FIRST_EX_LARGE_FETCH, FileAttributeTagInfo,
    FileDispositionInfoEx, FileIdInfo, FindClose, FindExInfoBasic, FindExSearchNameMatch, FindFirstFileExW,
    FindNextFileW, GetDriveTypeW, GetFileAttributesW, GetFileInformationByHandle,
    GetFileInformationByHandleEx, GetFinalPathNameByHandleW, MOVE_FILE_FLAGS, MoveFileExW, OPEN_EXISTING,
    RemoveDirectoryW, SetFileInformationByHandle, WIN32_FIND_DATAW,
};
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Console::{
    CONSOLE_MODE, CTRL_BREAK_EVENT, CTRL_C_EVENT, GetConsoleMode, GetStdHandle, STD_INPUT_HANDLE,
    STD_OUTPUT_HANDLE, SetConsoleCtrlHandler,
};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::UI::Shell::{IsUserAnAdmin, KF_FLAG_DEFAULT, SHGetKnownFolderPath};
use windows::core::{BOOL, GUID, PCWSTR};

/// What a folder listing or a handle says about one thing, links not followed.
#[derive(Debug, Clone)]
pub struct Raw {
    pub name: Vec<u16>,
    pub attributes: u32,
    /// The reparse tag, or 0 when it is no reparse point.
    pub tag: u32,
    pub size: u64,
    /// Both in 100 ns since 1601.
    pub written: u64,
    pub created: u64,
}

fn failed(error: windows::core::Error) -> io::Error {
    let code = error.code().0 as u32;
    if code & 0xFFFF_0000 == 0x8007_0000 {
        io::Error::from_raw_os_error((code & 0xFFFF) as i32)
    } else {
        io::Error::from_raw_os_error(code as i32)
    }
}

/// A path as Windows takes it. A zero inside would cut it short and name something else.
pub(crate) fn terminated(path: &str) -> io::Result<Vec<u16>> {
    if path.contains('\0') {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "embedded null character",
        ));
    }
    Ok(path.encode_utf16().chain([0]).collect())
}

fn ticks(high: u32, low: u32) -> u64 {
    u64::from(high) << 32 | u64::from(low)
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
fn open(path: &str, access: u32, more: FILE_FLAGS_AND_ATTRIBUTES) -> io::Result<Handle> {
    let path = terminated(path)?;
    // SAFETY: `path` is a terminated string that lives until the call returns.
    unsafe {
        CreateFileW(
            PCWSTR(path.as_ptr()),
            access,
            FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE,
            None,
            OPEN_EXISTING,
            FILE_FLAG_BACKUP_SEMANTICS | more,
            None,
        )
    }
    .map(Handle)
    .map_err(failed)
}

fn raw(data: &WIN32_FIND_DATAW) -> Raw {
    let length = data
        .cFileName
        .iter()
        .position(|&c| c == 0)
        .unwrap_or(data.cFileName.len());
    let reparse = data.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0;
    Raw {
        name: data.cFileName[..length].to_vec(),
        attributes: data.dwFileAttributes,
        tag: if reparse { data.dwReserved0 } else { 0 },
        size: ticks(data.nFileSizeHigh, data.nFileSizeLow),
        written: ticks(
            data.ftLastWriteTime.dwHighDateTime,
            data.ftLastWriteTime.dwLowDateTime,
        ),
        created: ticks(
            data.ftCreationTime.dwHighDateTime,
            data.ftCreationTime.dwLowDateTime,
        ),
    }
}

/// A search that is closed again when dropped.
struct Search(HANDLE);

impl Drop for Search {
    fn drop(&mut self) {
        // SAFETY: the handle came from a successful FindFirstFileExW and is closed only here.
        let _ = unsafe { FindClose(self.0) };
    }
}

fn first(pattern: &[u16], data: &mut WIN32_FIND_DATAW) -> io::Result<Search> {
    // SAFETY: `pattern` is terminated, and `data` is the structure FindExInfoBasic fills.
    unsafe {
        FindFirstFileExW(
            PCWSTR(pattern.as_ptr()),
            FindExInfoBasic,
            std::ptr::from_mut(data).cast::<c_void>(),
            FindExSearchNameMatch,
            None,
            FIND_FIRST_EX_LARGE_FETCH,
        )
    }
    .map(Search)
    .map_err(failed)
}

/// Everything a search pattern such as `C:\x\*` matches, without `.` and `..`.
pub fn search(pattern: &str) -> io::Result<Vec<Raw>> {
    let pattern = terminated(pattern)?;
    let mut data = WIN32_FIND_DATAW::default();
    let search = match first(&pattern, &mut data) {
        Ok(search) => search,
        Err(error) if error.raw_os_error() == Some(2) => return Ok(Vec::new()), // an empty drive
        Err(error) => return Err(error),
    };
    let mut out = Vec::new();
    loop {
        let found = raw(&data);
        if found.name != [46] && found.name != [46, 46] {
            out.push(found);
        }
        // SAFETY: the search is open and `data` is valid for writes.
        if let Err(error) = unsafe { FindNextFileW(search.0, &mut data) } {
            let error = failed(error);
            return match error.raw_os_error() {
                Some(18) => Ok(out), // no more files
                _ => Err(error),
            };
        }
    }
}

/// What the folder says about exactly this one path. The path must hold no wildcards.
fn found(path: &str) -> io::Result<Raw> {
    let pattern = terminated(path)?;
    let mut data = WIN32_FIND_DATAW::default();
    first(&pattern, &mut data)?;
    Ok(raw(&data))
}

/// Like `lstat`: what is at this path, a link itself and not what it points to.
pub fn stat(path: &str) -> io::Result<Raw> {
    let handle = match open(path, FILE_READ_ATTRIBUTES.0, FILE_FLAG_OPEN_REPARSE_POINT) {
        Ok(handle) => handle,
        // Some files cannot be opened at all; their folder still knows them.
        Err(error) if matches!(error.raw_os_error(), Some(5 | 32)) => return found(path).map_err(|_| error),
        Err(error) => return Err(error),
    };
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the handle is open and `info` is valid for writes.
    unsafe { GetFileInformationByHandle(handle.0, &mut info) }.map_err(failed)?;
    let mut tag = 0;
    if info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT.0 != 0 {
        let mut about = FILE_ATTRIBUTE_TAG_INFO::default();
        // SAFETY: the buffer is the structure this class fills, with its true size.
        unsafe {
            GetFileInformationByHandleEx(
                handle.0,
                FileAttributeTagInfo,
                std::ptr::from_mut(&mut about).cast::<c_void>(),
                size_of::<FILE_ATTRIBUTE_TAG_INFO>() as u32,
            )
        }
        .map_err(failed)?;
        tag = about.ReparseTag;
    }
    Ok(Raw {
        name: Vec::new(),
        attributes: info.dwFileAttributes,
        tag,
        size: ticks(info.nFileSizeHigh, info.nFileSizeLow),
        written: ticks(
            info.ftLastWriteTime.dwHighDateTime,
            info.ftLastWriteTime.dwLowDateTime,
        ),
        created: ticks(
            info.ftCreationTime.dwHighDateTime,
            info.ftCreationTime.dwLowDateTime,
        ),
    })
}

/// Which volume and which file on it, whatever it is called.
pub fn identity(path: &str) -> io::Result<(u64, u128)> {
    let handle = open(path, FILE_READ_ATTRIBUTES.0, FILE_FLAG_OPEN_REPARSE_POINT)?;
    let mut id = FILE_ID_INFO::default();
    // SAFETY: the buffer is the structure this class fills, with its true size.
    let modern = unsafe {
        GetFileInformationByHandleEx(
            handle.0,
            FileIdInfo,
            std::ptr::from_mut(&mut id).cast::<c_void>(),
            size_of::<FILE_ID_INFO>() as u32,
        )
    };
    if modern.is_ok() {
        return Ok((id.VolumeSerialNumber, u128::from_le_bytes(id.FileId.Identifier)));
    }
    let mut info = BY_HANDLE_FILE_INFORMATION::default();
    // SAFETY: the handle is open and `info` is valid for writes.
    unsafe { GetFileInformationByHandle(handle.0, &mut info) }.map_err(failed)?;
    let index = ticks(info.nFileIndexHigh, info.nFileIndexLow);
    Ok((u64::from(info.dwVolumeSerialNumber), u128::from(index)))
}

pub fn drive_type(root: &str) -> u32 {
    let Ok(root) = terminated(root) else { return 0 };
    // SAFETY: `root` is a terminated string.
    unsafe { GetDriveTypeW(PCWSTR(root.as_ptr())) }
}

/// The one real path of what `path` opens, past links, short names and made-up drives.
pub fn final_path(path: &str) -> io::Result<String> {
    let handle = open(path, 0, FILE_FLAGS_AND_ATTRIBUTES(0))?;
    let mut text = vec![0u16; 32768];
    // SAFETY: the handle is open and the slice carries its own length.
    let length = unsafe { GetFinalPathNameByHandleW(handle.0, &mut text, Default::default()) } as usize;
    if length == 0 || length >= text.len() {
        return Err(io::Error::last_os_error());
    }
    let text = String::from_utf16_lossy(&text[..length]);
    Ok(text.strip_prefix(r"\\?\").map(str::to_string).unwrap_or(text))
}

/// Delete one file, one empty folder or one link.
///
/// This way Windows skips the read-only mark. Taking the mark off first would
/// also take it off every other name (hard link) of the same file.
pub fn delete_by_handle(path: &str) -> io::Result<()> {
    let handle = open(path, DELETE.0, FILE_FLAG_OPEN_REPARSE_POINT)?;
    let flags: u32 = 0x1 | 0x2 | 0x10; // delete, at once, even when read-only
    // SAFETY: the buffer is the one flags word this class takes, with its true size.
    unsafe {
        SetFileInformationByHandle(
            handle.0,
            FileDispositionInfoEx,
            std::ptr::from_ref(&flags).cast::<c_void>(),
            size_of::<u32>() as u32,
        )
    }
    .map_err(failed)
}

/// Fails for a program or library that cannot be written, as while it runs.
pub fn open_for_writing(path: &str) -> io::Result<()> {
    open(path, 0x4000_0000, FILE_FLAG_OPEN_REPARSE_POINT).map(drop) // GENERIC_WRITE
}

/// Gives another name. Unlike `std::fs::rename`, never replaces what is there.
pub fn rename(from: &str, to: &str) -> io::Result<()> {
    let (from, to) = (terminated(from)?, terminated(to)?);
    // SAFETY: both strings are terminated and outlive the call.
    unsafe { MoveFileExW(PCWSTR(from.as_ptr()), PCWSTR(to.as_ptr()), MOVE_FILE_FLAGS(0)) }.map_err(failed)
}

pub fn create_folder(path: &str) -> io::Result<()> {
    let path = terminated(path)?;
    // SAFETY: the string is terminated and outlives the call.
    unsafe { CreateDirectoryW(PCWSTR(path.as_ptr()), None) }.map_err(failed)
}

/// Refused while something is still in the folder.
pub fn remove_empty_folder(path: &str) -> io::Result<()> {
    let path = terminated(path)?;
    // SAFETY: the string is terminated and outlives the call.
    unsafe { RemoveDirectoryW(PCWSTR(path.as_ptr())) }.map_err(failed)
}

pub fn delete_file(path: &str) -> io::Result<()> {
    let path = terminated(path)?;
    // SAFETY: the string is terminated and outlives the call.
    unsafe { DeleteFileW(PCWSTR(path.as_ptr())) }.map_err(failed)
}

/// False only when Windows says that nothing is there.
pub fn exists(path: &str) -> bool {
    let Ok(wide) = terminated(path) else { return false };
    // SAFETY: the string is terminated and outlives the call.
    let attributes = unsafe { GetFileAttributesW(PCWSTR(wide.as_ptr())) };
    attributes != u32::MAX || !matches!(io::Error::last_os_error().raw_os_error(), Some(2 | 3))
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

pub fn is_admin() -> bool {
    // SAFETY: takes nothing and only answers.
    unsafe { IsUserAnAdmin() }.as_bool()
}

#[link(name = "ntdll")]
unsafe extern "system" {
    safe fn RtlSetProcessPlaceholderCompatibilityMode(mode: i8) -> i8;
}

pub fn show_cloud_files() {
    RtlSetProcessPlaceholderCompatibilityMode(2);
}

/// Year, month, day, hour, minute and second on this computer's clock.
pub fn local_time() -> [u16; 6] {
    // SAFETY: takes nothing and only answers.
    let now = unsafe { GetLocalTime() };
    [
        now.wYear,
        now.wMonth,
        now.wDay,
        now.wHour,
        now.wMinute,
        now.wSecond,
    ]
}

pub fn random(bytes: &mut [u8]) -> io::Result<()> {
    // SAFETY: the slice carries its own length.
    let status = unsafe { BCryptGenRandom(None, bytes, BCRYPT_USE_SYSTEM_PREFERRED_RNG) };
    if status.is_ok() {
        Ok(())
    } else {
        Err(io::Error::other("Windows gave no random number"))
    }
}

pub fn at_a_console() -> bool {
    [STD_INPUT_HANDLE, STD_OUTPUT_HANDLE].into_iter().all(|which| {
        let mut mode = CONSOLE_MODE(0);
        // SAFETY: only reads the mode of a standard handle into a local.
        unsafe { GetStdHandle(which).and_then(|handle| GetConsoleMode(handle, &mut mode)) }.is_ok()
    })
}

static STOP: OnceLock<fn()> = OnceLock::new();

unsafe extern "system" fn control(event: u32) -> BOOL {
    match STOP.get() {
        Some(stop) if event == CTRL_C_EVENT || event == CTRL_BREAK_EVENT => {
            stop();
            true.into()
        }
        _ => false.into(),
    }
}

pub fn on_ctrl_c(stop: fn()) -> io::Result<()> {
    let _ = STOP.set(stop);
    // SAFETY: `control` has the shape of a handler and stays for as long as the program.
    unsafe { SetConsoleCtrlHandler(Some(control), true) }.map_err(failed)
}

#[cfg(test)]
mod refusal_tests {
    use super::*;

    /// The way to delete on drives that do not know the newer call.
    #[test]
    fn a_file_can_be_deleted_the_old_way() {
        let file = std::env::temp_dir().join(format!("dustpan-old-way-{}", std::process::id()));
        std::fs::write(&file, b"x").unwrap();
        delete_file(file.to_str().unwrap()).unwrap();
        assert!(!file.exists());
        assert!(delete_file(file.to_str().unwrap()).is_err());
    }

    #[test]
    fn what_windows_does_not_have_is_not_made_up() {
        assert_eq!(known_folder(0), None);
        assert_eq!(drive_type("C:\0"), 0);
    }

    #[test]
    fn only_ctrl_c_and_ctrl_break_are_taken() {
        static SEEN: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        on_ctrl_c(|| {
            SEEN.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        })
        .unwrap();
        // SAFETY: the handler only looks at the number and calls the function above.
        let (taken, broken, other) =
            unsafe { (control(CTRL_C_EVENT), control(CTRL_BREAK_EVENT), control(99)) };
        assert!(taken.as_bool() && broken.as_bool() && !other.as_bool());
        assert_eq!(SEEN.load(std::sync::atomic::Ordering::SeqCst), 2);
    }
}
