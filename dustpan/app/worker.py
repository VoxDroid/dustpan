"""Runs one job in its own thread and brings its result back to the window."""
from PyQt5.QtCore import QThread, pyqtSignal


class Job(QThread):
    """`work()` runs in the thread; its result arrives with `ended`."""

    ended = pyqtSignal(object)

    def __init__(self, work, parent=None):
        super().__init__(parent)
        self._work = work

    def run(self):
        self.ended.emit(self._work())
