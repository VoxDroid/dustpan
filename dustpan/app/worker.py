"""Runs one job in its own thread and brings its reports back to the window."""
from PyQt5.QtCore import QThread, pyqtSignal


class Job(QThread):
    """`work(emit)` runs in the thread; its result arrives with `ended`."""

    report = pyqtSignal(object)
    ended = pyqtSignal(object)
    failed = pyqtSignal(str)

    def __init__(self, work, parent=None):
        super().__init__(parent)
        self._work = work

    def run(self):
        try:
            result = self._work(self.report.emit)
        except Exception as error:      # a thread that dies silently would leave the window waiting
            self.failed.emit(str(error) or type(error).__name__)
        else:
            self.ended.emit(result)
