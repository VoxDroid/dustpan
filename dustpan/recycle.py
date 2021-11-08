"""Moves one file or folder to the Recycle Bin, or fails without touching it.

This uses IFileOperation, the interface behind Explorer's own delete. Windows
quietly deletes for good what does not fit in the bin, so a listener goes
along: just before the deletion it sees whether the item will be recycled, and
stops everything when it will not.
"""
import ctypes
import os
import uuid
from ctypes import POINTER, byref, c_void_p

from . import paths
from .paths import wide
from .interrupt import Held

HRESULT, DWORD, UINT = ctypes.c_long, ctypes.c_uint32, ctypes.c_uint
TEXT = ctypes.c_wchar_p

FLAGS = (0x4            # FOF_SILENT
         | 0x10         # FOF_NOCONFIRMATION
         | 0x40         # FOF_ALLOWUNDO
         | 0x400        # FOF_NOERRORUI
         | 0x2000       # FOF_NO_CONNECTED_ELEMENTS: page.htm must not take page_files along
         | 0x80000      # FOFX_RECYCLEONDELETE
         | 0x100000)    # FOFX_EARLYFAILURE
WILL_RECYCLE = 0x80     # TSF_DELETE_RECYCLE_IF_POSSIBLE
E_ABORT = -2147467260
E_NOINTERFACE = -2147467262
FILE_PATH = 0x80058000  # SIGDN_FILESYSPATH

# Slots in the tables of functions, counted from zero.
RELEASE, GET_NAME = 2, 5
ADVISE, SET_FLAGS, DELETE_ITEM, PERFORM, ANY_ABORTED = 3, 5, 18, 21, 22


class NotRecycled(OSError):
    pass


def _guid(text):
    return (ctypes.c_byte * 16).from_buffer_copy(uuid.UUID(text).bytes_le)


UNKNOWN = _guid("00000000-0000-0000-C000-000000000046")
SINK = _guid("04B0F1A7-9490-44BC-96E1-4296A31252E2")
OPERATION_CLASS = _guid("3AD05575-8857-4850-9277-11B85BDB8E09")
OPERATION = _guid("947AAB5F-0A5C-4C13-B4D6-4BF7836FC9F8")
ITEM = _guid("43826D1E-E718-42EE-BC55-A1E261C37BFE")


def _call(thing, slot, kinds, *values):
    """Call one function of a COM object. Raises OSError when it fails."""
    table = ctypes.cast(thing, POINTER(POINTER(c_void_p))).contents
    result = ctypes.WINFUNCTYPE(HRESULT, c_void_p, *kinds)(table[slot])(thing, *values)
    if result < 0:
        raise OSError(f"Windows error {result & 0xFFFFFFFF:#010x}")


def _release(thing):
    if thing:
        table = ctypes.cast(thing, POINTER(POINTER(c_void_p))).contents
        ctypes.WINFUNCTYPE(ctypes.c_ulong, c_void_p)(table[RELEASE])(thing)


def _path_of(item):
    """The path of a shell item, or '' when it has none."""
    text = c_void_p()
    try:
        _call(item, GET_NAME, [DWORD, c_void_p], FILE_PATH, byref(text))
        return ctypes.wstring_at(text.value)
    except OSError:
        return ""
    finally:
        free = ctypes.WinDLL("ole32").CoTaskMemFree
        free.argtypes, free.restype = [c_void_p], None
        free(text)


class Listener:
    """An IFileOperationProgressSink that only lets one item go, and only to the bin."""

    def __init__(self, path):
        self.path, self.allowed, self.result, self.bin_path = paths.key(path), False, None, ""
        self.held = Held()
        one, many = c_void_p, [DWORD, c_void_p]
        # What each function takes after `this`, in the order of the table.
        shapes = [[], [HRESULT],                                                    # start, finish
                  many + [TEXT], many + [TEXT, HRESULT, one],                       # rename
                  many + [one, TEXT], many + [one, TEXT, HRESULT, one],             # move
                  many + [one, TEXT], many + [one, TEXT, HRESULT, one],             # copy
                  many, many + [HRESULT, one],                                      # delete
                  many + [TEXT], many + [TEXT, TEXT, DWORD, HRESULT, one],          # new
                  [UINT, UINT], [], [], []]                                         # progress and timers
        kinds = [ctypes.WINFUNCTYPE(HRESULT, c_void_p, *shape) for shape in shapes]
        # Renames, moves, copies and new items are not what was asked for.
        actions = [self._fine, self._fine, self._stop, self._fine, self._stop, self._fine, self._stop, self._fine,
                   self._before, self._after, self._stop, self._fine, self._fine, self._fine, self._fine, self._fine]
        self._kept = [
            ctypes.WINFUNCTYPE(HRESULT, c_void_p, c_void_p, POINTER(c_void_p))(self._query),
            ctypes.WINFUNCTYPE(ctypes.c_ulong, c_void_p)(lambda this: 1),
            ctypes.WINFUNCTYPE(ctypes.c_ulong, c_void_p)(lambda this: 1),
            *[kind(action) for kind, action in zip(kinds, actions)]]
        self._table = (c_void_p * len(self._kept))(*[ctypes.cast(f, c_void_p).value for f in self._kept])
        self._object = c_void_p(ctypes.addressof(self._table))
        self.pointer = c_void_p(ctypes.addressof(self._object))

    def _query(self, this, wanted, out):
        asked = ctypes.string_at(wanted, 16)
        if asked in (bytes(UNKNOWN), bytes(SINK)):
            out[0] = this
            return 0
        out[0] = None
        return E_NOINTERFACE

    def _fine(self, *_):
        return 0

    def _stop(self, *_):
        return E_ABORT

    def _before(self, this, flags, item):
        # An error raised in here would be swallowed and count as consent.
        try:
            if not self.held.stopped and flags & WILL_RECYCLE and paths.key(_path_of(item)) == self.path:
                self.allowed = True
                return 0
        except Exception:
            pass
        self.allowed = False
        return E_ABORT

    def _after(self, this, flags, item, result, new):
        self.result = result
        try:
            self.bin_path = _path_of(new) if new else ""
        except Exception:
            pass
        return 0


def recycle(path):
    """Recycle one item. Returns where it is in the bin; raises NotRecycled.

    Ctrl+C is held back until Windows is done. Python would raise it inside the
    listener, where it gets lost and Windows reads a random number as the answer.
    """
    listener = Listener(path)
    try:
        with listener.held:
            return _recycle(path, listener)
    finally:
        if listener.held.stopped:
            raise KeyboardInterrupt


def _recycle(path, listener):
    ole, shell = ctypes.WinDLL("ole32"), ctypes.WinDLL("shell32")
    shell.SHCreateItemFromParsingName.argtypes = [TEXT, c_void_p, c_void_p, c_void_p]
    ole.CoCreateInstance.argtypes = [c_void_p, c_void_p, DWORD, c_void_p, c_void_p]
    ole.CoInitializeEx.argtypes = [c_void_p, DWORD]
    started = ole.CoInitializeEx(None, 2)       # one thread, as IFileOperation wants
    if started < 0:
        raise NotRecycled("Windows could not get ready")
    operation, item = c_void_p(), c_void_p()
    try:
        if ole.CoCreateInstance(OPERATION_CLASS, None, 23, OPERATION, byref(operation)) < 0:
            raise NotRecycled("the Recycle Bin cannot be reached")
        if shell.SHCreateItemFromParsingName(path, None, ITEM, byref(item)) < 0:
            raise NotRecycled("Windows cannot find it; the path may be too long")
        if paths.key(_path_of(item)) != paths.key(path):
            raise NotRecycled("Windows understands this path differently")
        try:
            _call(operation, SET_FLAGS, [DWORD], FLAGS)
            _call(operation, DELETE_ITEM, [c_void_p, c_void_p], item, listener.pointer)
            _call(operation, PERFORM, [])
        except OSError as error:
            if listener.allowed or listener.result is not None:
                raise NotRecycled(f"it may be in use, or hold paths that are too long ({error})") from None
            raise NotRecycled("it does not go to the Recycle Bin, it may be too big for it") from None
        if listener.result is None or listener.result < 0 or not listener.bin_path:
            if os.path.lexists(wide(path)):
                raise NotRecycled("Windows did not move it to the Recycle Bin")
            raise NotRecycled("it is gone, but Windows does not say that it is in the Recycle Bin")
        return listener.bin_path
    finally:
        _release(item)
        _release(operation)
        ole.CoUninitialize()
