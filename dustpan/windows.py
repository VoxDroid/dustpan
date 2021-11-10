"""The few calls into Windows itself."""
import ctypes
import os
import sys
import uuid

WINDOWS = sys.platform == "win32"

KNOWN = {
    "profile": "{5E6C858F-0E22-4760-9AFE-EA3317B67173}",
    "desktop": "{B4BFCC3A-DB2C-424C-B029-7FE99A87C641}",
    "documents": "{FDD39AD0-238F-46AF-ADB4-6C85480369C7}",
    "downloads": "{374DE290-123F-4565-9164-39C4925E467B}",
    "pictures": "{33E28130-4E1E-4676-835A-98395C3BC3BB}",
    "music": "{4BD8D571-6D19-48D3-BE97-422220080E43}",
    "videos": "{18989B1D-99B5-455B-841C-AB7C74E4DDFC}",
    "local": "{F1B32785-6FBA-4FCF-9D55-7B8E7F157091}",
    "roaming": "{3EB685DB-65F9-4CF6-A03A-E3EF65729F3D}",
    "locallow": "{A520A1A4-1780-4FF6-BD18-167343C5AF16}",
    "programdata": "{62AB5D82-FDC1-4DC3-A9DD-070D1D495D97}",
    "programs": "{905E63B6-C1BF-494E-B29C-65B732D3D21A}",
    "programs86": "{7C5A40EF-A0FB-4BFC-874A-C0F2E0B9FA8E}",
    "windows": "{F38BF404-1D43-42F2-9305-67DE0B28FC23}",
    "public": "{DFDF76A2-C82A-4D63-906A-5644AC457385}",
    "onedrive": "{A52BBA46-E9E1-435F-B3D9-28DAA648C0F6}",
}


def known_folder(name):
    """Where Windows keeps one of its known folders, or '' if it has none."""
    guid = (ctypes.c_byte * 16).from_buffer_copy(uuid.UUID(KNOWN[name]).bytes_le)
    found = ctypes.c_void_p()
    shell, ole = ctypes.WinDLL("shell32"), ctypes.WinDLL("ole32")
    ole.CoTaskMemFree.argtypes = [ctypes.c_void_p]
    ole.CoTaskMemFree.restype = None
    shell.SHGetKnownFolderPath.argtypes = [ctypes.c_void_p, ctypes.c_uint32, ctypes.c_void_p, ctypes.c_void_p]
    try:
        if shell.SHGetKnownFolderPath(ctypes.byref(guid), 0, None, ctypes.byref(found)):
            return ""
        return os.path.realpath(ctypes.wstring_at(found.value))
    finally:
        ole.CoTaskMemFree(found)

FIXED = 3


def drive_type(root):
    """What GetDriveTypeW says about a root like C:\\; 3 is a built-in drive."""
    call = ctypes.WinDLL("kernel32").GetDriveTypeW
    call.argtypes = [ctypes.c_wchar_p]
    return call(root)


def final_path(path):
    """The one real path of what `path` opens, past links, short names and made-up drives."""
    kernel = ctypes.WinDLL("kernel32", use_last_error=True)
    kernel.CreateFileW.argtypes = [ctypes.c_wchar_p, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p,
                                   ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p]
    kernel.CreateFileW.restype = ctypes.c_void_p
    kernel.CloseHandle.argtypes = [ctypes.c_void_p]
    kernel.GetFinalPathNameByHandleW.argtypes = [ctypes.c_void_p, ctypes.c_wchar_p, ctypes.c_uint32, ctypes.c_uint32]
    # No access is asked for, everything is shared, and folders are allowed.
    handle = kernel.CreateFileW(path, 0, 7, None, 3, 0x02000000, None)
    if handle is None or handle == ctypes.c_void_p(-1).value:
        raise ctypes.WinError(ctypes.get_last_error())
    try:
        text = ctypes.create_unicode_buffer(32768)
        length = kernel.GetFinalPathNameByHandleW(handle, text, len(text), 0)
        if not 0 < length < len(text):
            raise ctypes.WinError(ctypes.get_last_error())
        return text.value[4:] if text.value.startswith("\\\\?\\") else text.value
    finally:
        kernel.CloseHandle(handle)

_kernel = None


def _files():
    """kernel32 with the shapes of the calls that open and delete."""
    global _kernel
    if _kernel is None:
        _kernel = ctypes.WinDLL("kernel32", use_last_error=True)
        _kernel.CreateFileW.argtypes = [ctypes.c_wchar_p, ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p,
                                        ctypes.c_uint32, ctypes.c_uint32, ctypes.c_void_p]
        _kernel.CreateFileW.restype = ctypes.c_void_p
        _kernel.CloseHandle.argtypes = [ctypes.c_void_p]
        _kernel.SetFileInformationByHandle.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_void_p, ctypes.c_uint32]
    return _kernel


def _open(path, access):
    # Shares everything, opens folders too, and opens a link itself, not what it points to.
    handle = _files().CreateFileW(path, access, 7, None, 3, 0x02000000 | 0x00200000, None)
    if handle is None or handle == ctypes.c_void_p(-1).value:
        raise ctypes.WinError(ctypes.get_last_error())
    return handle


def delete(path):
    """Delete one file, one empty folder or one link.

    This way Windows skips the read-only mark. Taking the mark off first would
    also take it off every other name (hard link) of the same file.
    """
    handle = _open(path, 0x00010000)                        # DELETE
    try:
        flags = ctypes.c_uint32(0x1 | 0x2 | 0x10)           # delete, at once, even when read-only
        if not _files().SetFileInformationByHandle(handle, 21, ctypes.byref(flags), 4):
            raise ctypes.WinError(ctypes.get_last_error())
    finally:
        _files().CloseHandle(handle)


def check_not_running(path):
    """Raises OSError when a program or library cannot be written, as while it runs."""
    _files().CloseHandle(_open(path, 0x40000000))           # GENERIC_WRITE


def drives():
    """The roots of all built-in drives."""
    mask = ctypes.WinDLL("kernel32").GetLogicalDrives()
    roots = [f"{chr(65 + n)}:\\" for n in range(26) if mask >> n & 1]
    return [root for root in roots if drive_type(root) == FIXED]


def show_cloud_files():
    """Ask Windows not to pass off cloud files as plain ones."""
    ctypes.WinDLL("ntdll").RtlSetProcessPlaceholderCompatibilityMode(ctypes.c_byte(2))


def is_admin():
    return bool(ctypes.WinDLL("shell32").IsUserAnAdmin())
