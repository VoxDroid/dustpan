"""Pictures of the app's own window on the made-up computer, one per state."""
import time

from PyQt5.QtCore import Qt
from PyQt5.QtWidgets import QApplication

from .. import paths
from . import backend, jobs
from .window import Window

STATES = ("start", "scanning", "results", "details", "picked", "empty", "error")
PICKS = ("kettle", "tidepool", "plotter", "Hollow", "render-7f21")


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


def pick(window, names):
    window.session.picked = {item.key for item in window.session.items()
                             if any(item.title.startswith(name) for name in names)}
    window.model.repaint_checks()
    window._footer()


def select(window, title):
    for item in window.session.items():
        if item.title == title:
            window._jump(item.key)
    settle()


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
    home = window.backend.home
    if state == "scanning":
        half_scanned(window)
    elif state == "empty":
        scan(window, paths.join(home, "Music"))
    elif state == "error":
        scan(window, "C:\\Windows")
    elif state != "start":
        scan(window)
    if state == "details":
        select(window, "harbor-site")
        window.details.setFocus()
    if state == "picked":
        pick(window, PICKS)
    settle()
    if not window.grab().save(target):
        raise SystemExit(f"Could not write {target}")
