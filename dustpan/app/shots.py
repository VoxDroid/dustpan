"""Pictures of the app's own window on the made-up computer, one per state."""
import time

from PyQt6.QtCore import QPoint, QRect, Qt
from PyQt6.QtGui import QColor, QPainter
from PyQt6.QtWidgets import QApplication

from .. import paths
from . import backend, jobs
from .plan import Plan
from .theme import Theme
from .window import Window

STATES = ("start", "scanning", "results", "details", "picked", "review", "done", "empty", "error")
PICKS = ("kettle", "tidepool", "plotter", "hollow-lanes", "render-7f21")


def settle():
    for _ in range(4):
        QApplication.processEvents()


def wait(window):
    while window.job or window.dialog and window.dialog.job:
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
        window.details.setFocus()
    if state in ("picked", "review", "done"):
        pick(window, PICKS + ("harbor-site",) if state == "done" else PICKS)
    if state in ("review", "done"):
        dialog = offscreen(window.make_review())
        if state == "done":
            plan = Plan(tuple(window.session.chosen()))
            dialog.finish(jobs.clean_job(window.backend, plan, lambda report: None, lambda: False))
        return dialog
    return None


def over(window, dialog):
    """The dialog where it would be, over the dimmed window."""
    picture = window.grab()
    front = dialog.grab()
    ratio = picture.devicePixelRatio()
    painter = QPainter(picture)
    painter.fillRect(QRect(QPoint(0, 0), window.size()), QColor(20, 30, 28, 90))
    size = front.size() / ratio
    at = QPoint((window.width() - size.width()) // 2, (window.height() - size.height()) // 2)
    painter.fillRect(QRect(at, size).adjusted(-1, -1, 1, 1), QColor("#8f958e"))
    painter.drawPixmap(at, front)
    painter.end()
    return picture


def take(state, target):
    """Render `state` to the PNG `target`."""
    theme = Theme()
    theme.apply()
    window = offscreen(Window(backend.demo(), theme))
    dialog = prepare(window, state)
    settle()
    picture = over(window, dialog) if dialog else window.grab()
    if not picture.save(target):
        raise SystemExit(f"Could not write {target}")
    window.close()
