"""Pictures of the app's own window on the made-up computer, one per state."""
import time

from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QApplication

from .. import paths
from . import backend, jobs
from .header import DRIVE
from .plan import Plan
from .theme import Theme
from .window import Window

STATES = ("start", "scanning", "results", "details", "picked", "review", "done", "empty", "error", "drive")
PICKS = ("kettle", "tidepool", "plotter", "hollow-lanes", "render-7f21")


def settle():
    for _ in range(4):
        QApplication.processEvents()


def wait(window):
    while window.job or window.drive_job or window.reviewing.job:
        QApplication.processEvents()
        time.sleep(0.005)
    settle()


def offscreen(widget):
    """Lay a widget out as if shown, without putting it on the screen."""
    widget.setAttribute(Qt.WidgetAttribute.WA_DontShowOnScreen)
    widget.show()
    settle()
    return widget


def scan(window, folder=""):
    window.bars.folder.setText(folder)
    window.scan()
    wait(window)


def pick(window, titles):
    for item in window.session.items():
        if item.title in titles:
            window.toggle(item.key)


def half_scanned(window):
    reports = []
    jobs.scan_job(window.backend, window.backend.home, True, reports.append, lambda: False)
    finds = [find for part, _ in reports for find in part]
    window.begin()
    where = paths.join(window.backend.home, "code", "tiny-atlas", "src")
    window.found((finds[:len(finds) // 2], jobs.Status(1873, where)))


def prepare(window, state):
    home = window.backend.home
    if state == "scanning":
        half_scanned(window)
    elif state == "empty":
        scan(window, paths.join(home, "Music"))
    elif state == "error":
        scan(window, "C:\\Windows")
    elif state != "start":
        scan(window)
    settle()
    if state == "details":
        harbor = next(i for i in window.session.items() if i.title == "harbor-site" and i.rule.key == "node-modules")
        window.list.choose(harbor.key, center=True)
        window.details.focus()
    if state in ("picked", "review", "done"):
        pick(window, PICKS + ("harbor-site",) if state == "done" else PICKS)
    if state in ("review", "done"):
        window.review()
    if state == "done":
        plan = Plan(tuple(window.session.chosen()))
        window.reviewing.finish(jobs.clean_job(window.backend, plan, lambda report: None, lambda: False))
    if state == "drive":
        window.show_tab(DRIVE)
        window.measure_drive()
        wait(window)
        window.list.setFocus()


def take(state, target, dark=False):
    """Render `state` to the PNG `target`."""
    theme = Theme("dark" if dark else "light")
    theme.apply()
    window = offscreen(Window(backend.demo(), theme))
    prepare(window, state)
    settle()
    if not window.grab().save(target):
        raise SystemExit(f"Could not write {target}")
    window.close()
