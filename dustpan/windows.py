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


def is_admin():
    return bool(ctypes.WinDLL("shell32").IsUserAnAdmin())
