"""The one place that says which computer the app works on: the real one or the made-up one."""
import os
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


@dataclass
class Backend:
    demo: bool
    disk: object
    places: places.Places
    log: object
    recycle: Callable
    remove: Callable
    clock: Callable
    resolve: Callable           # what somebody typed -> the full path

    @property
    def home(self):
        return self.places.profile

    def examiner(self, disk=None):
        return Examiner(disk or self.disk, Guard(self.places), self.clock())

    def cleaner(self):
        return Cleaner(self.examiner(), self.log, self.recycle, self.remove)


def real():
    windows.show_cloud_files()
    known = places.from_system()
    return Backend(
        demo=False, disk=Disk(), places=known,
        log=Log(paths.join(known.local, "dustpan")), recycle=recycle, remove=remove,
        clock=time.time,
        resolve=lambda text: paths.tidy(os.path.realpath(os.path.expandvars(os.path.expanduser(text)))))


def demo(computer=None):
    computer = computer or DemoComputer()
    return Backend(
        demo=True, disk=computer.disk, places=computer.places,
        log=computer.log, recycle=computer.recycle, remove=computer.remove,
        clock=lambda: computer.now,
        resolve=paths.tidy)
