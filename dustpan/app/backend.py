"""The one place that says which computer the app works on: the real one or the made-up one."""
import os
import shutil
import time
from dataclasses import dataclass
from typing import Callable

from .. import paths, places, windows
from ..clean import Cleaner
from ..demo import DemoComputer
from ..disk import Disk
from ..examine import Examiner
from ..guard import Guard
from ..log import Log
from ..recycle import recycle
from ..remove import remove
from ..together import Together


@dataclass
class Backend:
    demo: bool
    disk: object
    places: places.Places
    drive_root: str
    log: object
    recycle: Callable
    remove: Callable
    together: Callable
    clock: Callable
    drive_use: Callable         # root -> (total, free)
    is_admin: Callable
    resolve: Callable           # what somebody typed -> the full path

    @property
    def home(self):
        return self.places.profile

    def examiner(self, disk=None):
        return Examiner(disk or self.disk, Guard(self.places), self.clock())

    def cleaner(self):
        return Cleaner(self.examiner(), self.log, self.recycle, self.remove, together=self.together)


def real():
    windows.show_cloud_files()
    known = places.from_system()
    return Backend(
        demo=False, disk=Disk(), places=known, drive_root=known.profile[:3],
        log=Log(paths.join(known.local, "dustpan")), recycle=recycle, remove=remove, together=Together,
        clock=time.time, drive_use=lambda root: tuple(shutil.disk_usage(root))[::2], is_admin=windows.is_admin,
        resolve=lambda text: paths.tidy(os.path.realpath(os.path.expandvars(os.path.expanduser(text)))))


def demo(computer=None):
    computer = computer or DemoComputer()
    return Backend(
        demo=True, disk=computer.disk, places=computer.places, drive_root=computer.drive_root,
        log=computer.log, recycle=computer.recycle, remove=computer.remove, together=computer.together,
        clock=lambda: computer.now, drive_use=lambda root: (computer.drive_total, computer.free()),
        is_admin=lambda: False, resolve=paths.tidy)
