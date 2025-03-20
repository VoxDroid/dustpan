//! IFileOperation with a listener that only lets one item go, and only to the bin.

use std::ffi::c_void;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::ptr::NonNull;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use windows::core::{implement, Ref, HRESULT, PCWSTR};
use windows::Win32::Foundation::{E_ABORT, RPC_E_CHANGED_MODE};
use windows::Win32::System::Com::{
    CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, CLSCTX_ALL, COINIT_APARTMENTTHREADED,
};
use windows::Win32::UI::Shell::{
    FileOperation, IFileOperation, IFileOperationProgressSink, IFileOperationProgressSink_Impl, IShellItem,
    SHCreateItemFromParsingName, FILEOPERATION_FLAGS, SIGDN_FILESYSPATH,
};

use super::terminated;
use crate::recycle::{may_go, Heard};

const FLAGS: u32 = 0x4          // FOF_SILENT
    | 0x10                      // FOF_NOCONFIRMATION
    | 0x40                      // FOF_ALLOWUNDO
    | 0x400                     // FOF_NOERRORUI
    | 0x2000                    // FOF_NO_CONNECTED_ELEMENTS: page.htm must not take page_files along
    | 0x0008_0000               // FOFX_RECYCLEONDELETE
    | 0x0010_0000; // FOFX_EARLYFAILURE

/// The path of a shell item, or '' when it has none.
fn path_of(item: &IShellItem) -> String {
    // SAFETY: the item is alive. The string is read before it is freed, exactly once.
    unsafe {
        let Ok(text) = item.GetDisplayName(SIGDN_FILESYSPATH) else {
            return String::new();
        };
        let path = text.to_string().unwrap_or_default();
        CoTaskMemFree(Some(text.0.cast::<c_void>().cast_const()));
        path
    }
}

/// A borrowed cancel flag, without its lifetime: COM objects cannot carry one.
#[derive(Clone, Copy)]
struct Flag(NonNull<AtomicBool>);

// SAFETY: it only points at an AtomicBool, which any thread may read.
unsafe impl Send for Flag {}
// SAFETY: as above.
unsafe impl Sync for Flag {}

/// What the listener and its caller both see.
struct Shared {
    path: String,
    /// The caller's cancel flag, taken away before the caller lets go of it.
    cancel: Mutex<Option<Flag>>,
    heard: Mutex<Heard>,
}

impl std::fmt::Debug for Shared {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Shared")
            .field("path", &self.path)
            .finish_non_exhaustive()
    }
}

impl Shared {
    fn stopped(&self) -> bool {
        let cancel = self.cancel.lock().unwrap_or_else(PoisonError::into_inner);
        // SAFETY: a pointer that is still here points to the flag `run` borrows; `run`
        // takes it away under this lock before it returns.
        cancel.is_none_or(|flag| unsafe { flag.0.as_ref() }.load(Ordering::SeqCst))
    }

    fn heard(&self) -> std::sync::MutexGuard<'_, Heard> {
        self.heard.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[implement(IFileOperationProgressSink)]
struct Listener(Arc<Shared>);

fn refuse() -> windows::core::Result<()> {
    Err(E_ABORT.into())
}

#[allow(non_snake_case)]
impl IFileOperationProgressSink_Impl for Listener_Impl {
    fn StartOperations(&self) -> windows::core::Result<()> {
        Ok(())
    }
    fn FinishOperations(&self, _: HRESULT) -> windows::core::Result<()> {
        Ok(())
    }
    // Renames, moves, copies and new items are not what was asked for.
    fn PreRenameItem(&self, _: u32, _: Ref<'_, IShellItem>, _: &PCWSTR) -> windows::core::Result<()> {
        refuse()
    }
    fn PostRenameItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<'_, IShellItem>,
    ) -> windows::core::Result<()> {
        Ok(())
    }
    fn PreMoveItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
    ) -> windows::core::Result<()> {
        refuse()
    }
    fn PostMoveItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<'_, IShellItem>,
    ) -> windows::core::Result<()> {
        Ok(())
    }
    fn PreCopyItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
    ) -> windows::core::Result<()> {
        refuse()
    }
    fn PostCopyItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
        _: HRESULT,
        _: Ref<'_, IShellItem>,
    ) -> windows::core::Result<()> {
        Ok(())
    }
    fn PreDeleteItem(&self, flags: u32, item: Ref<'_, IShellItem>) -> windows::core::Result<()> {
        // Anything that goes wrong in here is a no.
        let allowed = catch_unwind(AssertUnwindSafe(|| {
            may_go(
                &self.0.path,
                self.0.stopped(),
                flags,
                &item.as_ref().map(path_of).unwrap_or_default(),
            )
        }))
        .unwrap_or(false);
        self.0.heard().allowed = allowed;
        if allowed {
            Ok(())
        } else {
            refuse()
        }
    }
    fn PostDeleteItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        result: HRESULT,
        new: Ref<'_, IShellItem>,
    ) -> windows::core::Result<()> {
        let bin_path = catch_unwind(AssertUnwindSafe(|| new.as_ref().map(path_of)))
            .ok()
            .flatten();
        let mut heard = self.0.heard();
        heard.result = Some(result.0);
        heard.bin_path = bin_path.unwrap_or_default();
        Ok(())
    }
    fn PreNewItem(&self, _: u32, _: Ref<'_, IShellItem>, _: &PCWSTR) -> windows::core::Result<()> {
        refuse()
    }
    fn PostNewItem(
        &self,
        _: u32,
        _: Ref<'_, IShellItem>,
        _: &PCWSTR,
        _: &PCWSTR,
        _: u32,
        _: HRESULT,
        _: Ref<'_, IShellItem>,
    ) -> windows::core::Result<()> {
        Ok(())
    }
    fn UpdateProgress(&self, _: u32, _: u32) -> windows::core::Result<()> {
        Ok(())
    }
    fn ResetTimer(&self) -> windows::core::Result<()> {
        Ok(())
    }
    fn PauseTimer(&self) -> windows::core::Result<()> {
        Ok(())
    }
    fn ResumeTimer(&self) -> windows::core::Result<()> {
        Ok(())
    }
}

/// How far Windows got.
#[derive(Debug)]
pub enum Trouble {
    NotReady,
    NoBin,
    NotFound,
    /// The path of the shell item; the caller decides that it is another one.
    OtherPath,
    /// An HRESULT from setting up or doing the operation, and what was heard by then.
    Failed(i32, Heard),
}

/// Recycle one item on a thread of its own, so that the caller's thread may be anything.
pub fn run(path: &str, key: String, cancel: &AtomicBool) -> Result<Heard, Trouble> {
    let shared = Arc::new(Shared {
        path: key,
        cancel: Mutex::new(Some(Flag(NonNull::from(cancel)))),
        heard: Mutex::new(Heard::default()),
    });
    let heard = std::thread::scope(|scope| {
        let shared = shared.clone();
        std::thread::Builder::new()
            .stack_size(4 << 20)
            .spawn_scoped(scope, move || on_this_thread(path, &shared))
            .map_or(Err(Trouble::NotReady), |thread| {
                thread.join().unwrap_or(Err(Trouble::NotReady))
            })
    });
    *shared.cancel.lock().unwrap_or_else(PoisonError::into_inner) = None;
    heard
}

/// CoInitializeEx that is undone when dropped.
struct Apartment;

impl Drop for Apartment {
    fn drop(&mut self) {
        // SAFETY: pairs with the successful CoInitializeEx on this thread.
        unsafe { CoUninitialize() };
    }
}

fn on_this_thread(path: &str, shared: &Arc<Shared>) -> Result<Heard, Trouble> {
    // SAFETY: a new thread asks for the one-thread model that IFileOperation wants.
    let started = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
    if started.is_err() || started == RPC_E_CHANGED_MODE {
        return Err(Trouble::NotReady);
    }
    // Declared first, so that it is left last.
    let _apartment = Apartment;
    // SAFETY: COM is ready on this thread, and no outer object is used.
    let operation: IFileOperation =
        unsafe { CoCreateInstance(&FileOperation, None, CLSCTX_ALL) }.map_err(|_| Trouble::NoBin)?;
    let wide = terminated(path).map_err(|_| Trouble::NotFound)?;
    // SAFETY: the string is terminated and outlives the call.
    let item: IShellItem =
        unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None) }.map_err(|_| Trouble::NotFound)?;
    if crate::paths::key(&path_of(&item)) != crate::paths::key(path) {
        return Err(Trouble::OtherPath);
    }
    let listener: IFileOperationProgressSink = Listener(shared.clone()).into();
    // SAFETY: all three objects are alive for the whole of these calls.
    let done = unsafe {
        operation
            .SetOperationFlags(FILEOPERATION_FLAGS(FLAGS))
            .and_then(|()| operation.DeleteItem(&item, &listener))
            .and_then(|()| operation.PerformOperations())
    };
    let heard = shared.heard().clone();
    match done {
        Ok(()) => Ok(heard),
        Err(error) => Err(Trouble::Failed(error.code().0, heard)),
    }
}
