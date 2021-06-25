"""Moves one file or folder to the Recycle Bin, or fails without touching it.

This uses IFileOperation, the interface behind Explorer's own delete.
"""
import ctypes
import os
import uuid
from ctypes import POINTER, byref, c_void_p

from .paths import wide

HRESULT, DWORD, UINT = ctypes.c_long, ctypes.c_uint32, ctypes.c_uint
TEXT = ctypes.c_wchar_p

FLAGS = (0x4            # FOF_SILENT
         | 0x10         # FOF_NOCONFIRMATION
         | 0x40         # FOF_ALLOWUNDO
         | 0x400        # FOF_NOERRORUI
         | 0x80000      # FOFX_RECYCLEONDELETE
         | 0x100000)    # FOFX_EARLYFAILURE

# Slots in the tables of functions, counted from zero.
RELEASE, SET_FLAGS, DELETE_ITEM, PERFORM = 2, 5, 18, 21


class NotRecycled(OSError):
    pass


def _guid(text):
    return (ctypes.c_byte * 16).from_buffer_copy(uuid.UUID(text).bytes_le)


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


def recycle(path):
    """Recycle one item. Raises NotRecycled."""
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
        try:
            _call(operation, SET_FLAGS, [DWORD], FLAGS)
            _call(operation, DELETE_ITEM, [c_void_p, c_void_p], item, None)
            _call(operation, PERFORM, [])
        except OSError as error:
            raise NotRecycled(str(error)) from None
        if os.path.lexists(wide(path)):
            raise NotRecycled("Windows did not move it to the Recycle Bin")
    finally:
        _release(item)
        _release(operation)
        ole.CoUninitialize()
