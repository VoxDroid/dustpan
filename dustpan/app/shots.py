"""Pictures of the app's own window on the made-up computer, one per state."""
import time

from PyQt5.QtCore import Qt
from PyQt5.QtWidgets import QApplication

from .. import paths
from . import backend, jobs
from .window import Window

STATES = ("start", "scanning", "results")


def settle():
    for _ in range(3):
        QApplication.processEvents()


def wait(window):
    while window.job:
        QApplication.processEvents()
        time.sleep(0.005)
    settle()


def offscreen(widget):
    """Lay a widget out as if shown, without putting it on the screen."""
    widget.setAttribute(Qt.WA_DontShowOnScreen)
    widget.show()
    settle()
    return widget


def scan(window, folder=""):
    window.folder.setText(folder)
    window.scan()
    wait(window)


def half_scanned(window):
    reports = []
    jobs.scan_job(window.backend, window.backend.home, True, reports.append, lambda: False)
    finds = [find for part, _ in reports for find in part]
    window.begin()
    where = paths.join(window.backend.home, "code", "tiny-atlas", "src")
    window.found((finds[:len(finds) // 2], jobs.Status(1873, where)))


def take(state, target):
    """Render `state` to the PNG `target`."""
    window = offscreen(Window(backend.demo()))
    if state == "scanning":
        half_scanned(window)
    elif state == "results":
        scan(window)
    settle()
    if not window.grab().save(target):
        raise SystemExit(f"Could not write {target}")
