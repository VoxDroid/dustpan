"""Where things are on this computer."""
import os
import sys
from dataclasses import dataclass, field

from . import paths
from . import windows


@dataclass
class Places:
    profile: str
    local: str
    keep: dict = field(default_factory=dict)    # name -> folder that must never go
    system: tuple = ()                          # nothing inside these is ours
    data: tuple = ()                            # application data: only by a rule about that spot
    cloud: tuple = ()                           # synced folders
    downloads: str = ""

    @property
    def temp(self):
        """The user's own temp folder. A TEMP that points elsewhere is ignored."""
        return paths.join(self.local, "Temp")


class NoPlaces(Exception):
    """Windows did not say where the important folders are."""


def from_system():
    known = {name: windows.known_folder(name) for name in windows.KNOWN}
    known = {name: paths.tidy(path) for name, path in known.items() if path}
    missing = {"profile", "local", "roaming", "windows", "programs", "programdata"} - set(known)
    if missing:
        raise NoPlaces("Windows does not say where these are: " + ", ".join(sorted(missing)))
    keep = dict(known)
    keep["the folder you are in"] = paths.tidy(os.path.realpath(os.getcwd()))
    keep["Python"] = paths.tidy(os.path.realpath(sys.prefix))
    keep["the real Python"] = paths.tidy(os.path.realpath(sys.base_prefix))
    keep["dustpan itself"] = paths.tidy(os.path.dirname(os.path.realpath(__file__)))
    cloud = [known["onedrive"]] if "onedrive" in known else []
    cloud += [paths.tidy(os.path.realpath(os.environ[n])) for n in ("OneDrive", "OneDriveConsumer", "OneDriveCommercial") if os.environ.get(n)]
    return Places(
        profile=known["profile"], local=known["local"], keep=keep,
        system=tuple(known[n] for n in ("windows", "programs", "programs86", "programdata", "public") if n in known),
        data=tuple(known[n] for n in ("local", "roaming", "locallow") if n in known)
        + (paths.join(known["profile"], "AppData"),),
        cloud=tuple(cloud), downloads=known.get("downloads", ""))
