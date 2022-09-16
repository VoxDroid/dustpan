"""Pictures of the app's own window on the made-up computer, one per state."""
import time

from PyQt5.QtCore import Qt
from PyQt5.QtWidgets import QApplication

from . import backend
from .window import Window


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


def take(target):
    """Render the window after a scan to the PNG `target`."""
    window = offscreen(Window(backend.demo()))
    scan(window)
    settle()
    if not window.grab().save(target):
        raise SystemExit(f"Could not write {target}")
