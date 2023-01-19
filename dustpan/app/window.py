"""The window: two views of the same computer, the pan, and the review step."""
from PyQt6.QtCore import QSettings, QTimer, Qt
from PyQt6.QtGui import QKeySequence, QShortcut
from PyQt6.QtWidgets import (QApplication, QCheckBox, QFileDialog, QHBoxLayout, QMainWindow, QMenu, QStackedWidget, QVBoxLayout,
                             QWidget)

from . import jobs, texts
from .bars import Bars
from .core import Core
from .details import Details
from .header import Header
from .listing import Heading, can_go
from .model import ListModel
from .notice import Notice
from .review import ReviewDialog
from .session import SMALL, Session
from .view import StrataList
from .widgets import Elided, button, label
from .worker import Job


class Window(QMainWindow):
    def __init__(self, backend, theme, parent=None):
        super().__init__(parent)
        self.backend, self.theme = backend, theme
        self.session = Session(backend.home)
        self.dialog = None
        self.state, self.job, self.end, self.caches, self.problem = "start", None, None, (), ""
        self._status = jobs.Status()
        self.setWindowTitle(texts.DEMO_TITLE if backend.demo else texts.APP)
        self.setMinimumSize(980, 620)
        self.resize(1280, 800)
        self._build()
        self._shortcuts()
        self._restore()
        theme.changed.connect(self._themed)
        self._themed()
        self.render()

    # building

    def _build(self):
        self.header, self.bars = Header(), Bars()
        bars = self.bars
        bars.folder.returnPressed.connect(self.scan)
        bars.browse.clicked.connect(self._browse)
        bars.browse.setEnabled(not self.backend.demo)
        if self.backend.demo:
            bars.browse.setToolTip("The made-up computer has no folder window; type a path instead")
        bars.scan.clicked.connect(self._scan_or_stop)
        bars.filter.textChanged.connect(self._filtered)

        picked = lambda: self.session.picked
        self.model = ListModel(picked, self)
        self.list = StrataList(self.model, self.theme, picked, "Things that can be cleaned")
        self.core = Core(self.list, self.theme, picked)
        self.details = Details(self.backend, self.theme)
        self.list.toggled.connect(self.toggle)
        self.list.pick_safe.connect(self.pick_safe)
        self.list.opened.connect(lambda line: self.details.focus())
        self.list.selectionModel().currentChanged.connect(lambda *_: self._show_current())
        self.list.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.list.customContextMenuRequested.connect(self._menu)
        self.core.wanted.connect(self._jump)

        sample = QWidget()
        row = QHBoxLayout(sample)
        row.setContentsMargins(0, 0, 0, 0)
        row.setSpacing(0)
        row.addWidget(self.core)
        row.addWidget(self.list, 1)
        self.notice = Notice()
        self.notice.acted.connect(self._from_notice)
        self.content = QStackedWidget()
        self.content.addWidget(self.notice)
        self.content.addWidget(sample)

        self.status = Elided("muted")
        self.small = QCheckBox()
        self.small.toggled.connect(self._show_small)
        self.safe_button = button("Pick all safe")
        self.safe_button.setToolTip("Pick or release everything under Safe to clean (Ctrl+A)")
        self.safe_button.clicked.connect(self.pick_safe)
        self.picked = label(wrap=False)
        self.review_button = button("Review", main=True)
        self.review_button.setToolTip("See what goes where before anything happens (Ctrl+Enter)")
        self.review_button.clicked.connect(self.review)
        bottom = QHBoxLayout()
        bottom.setContentsMargins(20, 10, 20, 10)
        bottom.setSpacing(12)
        bottom.addWidget(self.status, 1)
        bottom.addWidget(self.small)
        bottom.addWidget(self.safe_button)
        bottom.addSpacing(8)
        bottom.addWidget(self.picked)
        bottom.addWidget(self.review_button)

        column = QVBoxLayout()
        column.setContentsMargins(0, 0, 0, 0)
        column.setSpacing(0)
        column.addWidget(self.bars)
        column.addWidget(self.content, 1)
        column.addLayout(bottom)
        browse = QWidget()
        row = QHBoxLayout(browse)
        row.setContentsMargins(0, 0, 0, 0)
        row.setSpacing(0)
        row.addLayout(column, 1)
        row.addWidget(self.details)

        body = QWidget()
        body.setObjectName("paper")
        box = QVBoxLayout(body)
        box.setContentsMargins(0, 0, 0, 0)
        box.setSpacing(0)
        box.addWidget(self.header)
        box.addWidget(browse, 1)
        self.setCentralWidget(body)

        bars.folder.setFocus()

    def _shortcuts(self):
        for keys, run in (("F5", self.scan), ("Ctrl+F", self._to_filter), ("Esc", self._back),
                          ("Ctrl+Return", self.review), ("Ctrl+Enter", self.review),
                          ("Ctrl+L", self.bars.folder.setFocus)):
            QShortcut(QKeySequence(keys), self).activated.connect(run)

    def _restore(self):
        if self.backend.demo:
            return
        settings = QSettings("Dustpan", "Dustpan 2")
        if settings.value("geometry"):
            self.restoreGeometry(settings.value("geometry"))
        self.bars.folder.setText(settings.value("folder", ""))

    def _themed(self):
        self.list.viewport().update()

    def resizeEvent(self, event):
        super().resizeEvent(event)
        self.details.setFixedWidth(330)
        self.core.setFixedWidth(280)

    # what can go

    def _scan_or_stop(self):
        if self.job:
            self.stop()
        else:
            self.scan()

    def scan(self):
        if self.job:
            return
        text = self.bars.folder.text().strip().strip('"')
        root = self.backend.resolve(text) if text else self.backend.home
        everything = not text or root.lower() == self.backend.home.lower()
        self.problem = jobs.folder_problem(self.backend, root)
        self.session.clear()
        self.session.base = root
        self.caches, self.end = (), None
        if self.problem:
            self.state = "error"
            self.render()
            return
        self.begin()
        backend = self.backend
        self.job = Job(lambda emit, cancelled: jobs.scan_job(backend, root, everything, emit, cancelled), self)
        self.job.report.connect(self.found)
        self.job.ended.connect(self.ended)
        self.job.failed.connect(self.failed)
        self.job.start()

    def begin(self):
        """The window as it is while a scan runs."""
        self.state, self._status = "scanning", jobs.Status()
        self.render()
        self.list.setFocus()

    def stop(self):
        if self.job:
            self.job.cancel()
            self.bars.scan.setEnabled(False)
            self.status.setText("Stopping")

    def found(self, report):
        finds, self._status = report
        if finds:
            self.session.add(finds)
            self.render()
        else:
            self._chrome()

    def ended(self, end):
        self.job, self.end, self.caches = None, end, end.caches
        self.state = "results"
        self.render()

    def failed(self, why):
        self.job, self.state, self.problem = None, "error", why
        self.render()

    # what is shown

    def _cache_pairs(self):
        words = self.session.text.lower().split()
        return [(cache, size) for cache, size in self.caches
                if size >= SMALL and all(word in f"{cache.title} {cache.command}".lower() for word in words)]

    def _lines(self):
        if self.state not in ("scanning", "results"):
            return []
        return can_go(self.session.visible(), self._cache_pairs(), self.backend.clock())

    def render(self):
        """Bring the whole browse screen in step with what is known."""
        lines = self._lines()
        self.model.show(lines)
        self.core.forget()
        if lines:
            self.content.setCurrentIndex(1)
            if self.list.current_line() is None:
                self.list.choose_first()
        else:
            self._words()
            self.content.setCurrentIndex(0)
        self._chrome()
        self._show_current()
        QTimer.singleShot(0, self.core.update)

    def _words(self):
        notice = self.notice
        if self.state == "start":
            notice.show_text(texts.START_HEAD, texts.START_BODY, "Scan")
        elif self.state == "scanning":
            notice.show_text(texts.SCANNING_HEAD, texts.SCANNING_BODY)
        elif self.state == "error":
            notice.show_text(texts.ERROR_HEAD, self.problem, texts.OWN_FOLDER, main=False)
        else:
            count, size = self.session.hidden_small()
            if self.session.text:
                notice.show_text(texts.FILTER_EMPTY_HEAD, texts.FILTER_EMPTY_BODY)
            elif count:
                notice.show_text(texts.EMPTY_HEAD, texts.small_only(count, size))
            elif self.end and self.end.stopped:
                notice.show_text(texts.STOPPED_EMPTY_HEAD, texts.STOPPED_EMPTY_BODY, "Scan")
            else:
                own = texts.OWN_FOLDER if self.bars.folder.text() else ""
                notice.show_text(texts.EMPTY_HEAD, texts.EMPTY_BODY, own, main=False)

    def _from_notice(self):
        if self.state == "error" or self.state == "results" and not (self.end and self.end.stopped):
            self.bars.folder.clear()
        self.scan()

    def _chrome(self):
        """The bars, the header's drive line and the pan."""
        bars, items = self.bars, self.session.items()
        bars.scan.setText("Stop" if self.state == "scanning" else "Scan")
        bars.scan.setEnabled(True)
        bars.filter.setEnabled(bool(items))
        count, size = self.session.hidden_small()
        self.small.setVisible(bool(items) and (bool(count) or self.session.small))
        self.small.setText("Show small things" if self.session.small else texts.hidden(count, size))
        status, tip = "", ""
        if self.state == "scanning":
            status = texts.status_scanning(self._status.folders, len(items), self.session.total())
            status += f"   {self._status.where}"
            tip = self._status.where
        elif self.state == "results" and self.end:
            status = texts.status_done(self.end.folders, len(items), self.session.total(), self.end.seconds,
                                       self.end.stopped)
        self.status.setText(status)
        self.status.setToolTip(tip)
        chosen = self.session.chosen()
        self.picked.setText(texts.picked(len(chosen), sum(item.size for item in chosen)))
        self.picked.setVisible(bool(items))
        self.safe_button.setVisible(bool(items))
        self.review_button.setVisible(bool(items))
        self.review_button.setEnabled(bool(chosen) and self.state != "scanning")

    def _show_current(self):
        line = self.list.current_line() if self.content.currentIndex() == 1 else None
        self.details.show_line(line)
        self.details.setVisible(self.content.currentIndex() == 1)

    # what the person does

    def toggle(self, key):
        self.session.toggle(key)
        self._repaint_picks()

    def pick_safe(self):
        if self.state == "results" or self.state == "scanning":
            self.session.pick_safe()
            self._repaint_picks()

    def _repaint_picks(self):
        self.model.picks_changed()
        self.core.update()
        self._chrome()

    def _filtered(self, text):
        self.session.text = text
        self.render()

    def _show_small(self, on):
        self.session.small = on
        self.render()

    def _jump(self, key):
        self.list.choose(key, center=True)
        self.list.setFocus()

    def _menu(self, point):
        line = self.list.indexAt(point).isValid() and self.list.indexAt(point).data(Qt.ItemDataRole.UserRole)
        if not line or isinstance(line, Heading):
            return
        self.list.choose(line.key)
        menu = QMenu(self)
        if line.pick:
            menu.addAction("Release" if line.pick in self.session.picked else "Pick",
                           self.list.toggle_current)
        if self.details.copy_text:
            menu.addAction(self.details.copy.text(), lambda: QApplication.clipboard().setText(self.details.copy_text))
        if self.details.path and not self.backend.demo:
            menu.addAction("Open folder", self.details.open.click)
        menu.exec(self.list.viewport().mapToGlobal(point))

    def _browse(self):
        start = self.bars.folder.text() or self.backend.home
        chosen = QFileDialog.getExistingDirectory(self, "Folder to look in", start)
        if chosen:
            self.bars.folder.setText(chosen.replace("/", "\\"))
            self.scan()

    def _to_filter(self):
        self.bars.filter.setFocus()
        self.bars.filter.selectAll()

    def _back(self):
        """Esc: one step back from wherever one is."""
        if self.details.has_focus():
            self.list.setFocus()
        elif self.bars.filter.text():
            self.bars.filter.clear()
            self.list.setFocus()
        elif self.job:
            self.stop()
        else:
            self.list.setFocus()

    # review

    def make_review(self):
        dialog = ReviewDialog(self.backend, self.session.chosen(), self)
        dialog.cleaned.connect(self.cleaned)
        return dialog

    def review(self):
        if self.session.chosen() and self.state != "scanning":
            self.dialog = self.make_review()
            self.dialog.exec()
            self.dialog = None
            self.list.setFocus()

    def cleaned(self, outcomes):
        self.session.forget([o.find.path for o in outcomes if o.done or o.moved])
        self.render()

    def closeEvent(self, event):
        if self.dialog and self.dialog.job:      # let the thing it is on finish
            self.dialog.reject()
            dialog = self.dialog

            def close_after():      # stay open when something is not where it was: that must be seen
                if not any(o.moved for o in dialog.outcomes):
                    self.close()
            dialog.job.finished.connect(close_after)
            event.ignore()
            return
        if self.job:
            self.job.cancel()
            self.job.wait()             # a scan gives up at its next look at the disk
        if not self.backend.demo:
            settings = QSettings("Dustpan", "Dustpan 2")
            settings.setValue("geometry", self.saveGeometry())
            settings.setValue("folder", self.bars.folder.text())
        super().closeEvent(event)
