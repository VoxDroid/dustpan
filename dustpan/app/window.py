"""The one window: where to look, the list with its column and details, and the line at the bottom."""
from PyQt5.QtCore import QSettings, Qt, QTimer
from PyQt5.QtGui import QKeySequence
from PyQt5.QtWidgets import (QApplication, QCheckBox, QFileDialog, QHBoxLayout, QLabel, QLineEdit, QMainWindow, QMenu,
                             QShortcut, QSizePolicy, QStackedWidget, QVBoxLayout, QWidget)

from .. import sizes
from . import jobs, texts
from .core import Core
from .details import Details
from .model import ITEM, THING, CacheLine, Heading, ListModel, lines
from .notice import Notice
from .review import ReviewDialog
from .session import SMALL, Session
from .table import ListView
from .widgets import Button, primary
from .worker import Job


class Window(QMainWindow):
    def __init__(self, backend, parent=None):
        super().__init__(parent)
        self.backend = backend
        self.session = Session(backend.home)
        self.job, self.end, self.caches, self.dialog = None, None, (), None
        self.state, self._status = "start", jobs.Status()
        self.setWindowTitle(texts.DEMO_TITLE if backend.demo else texts.APP)
        self.resize(1180, 760)
        self.setMinimumSize(920, 560)
        self._build()
        self._shortcuts()
        self._restore()
        self.show_state("start")

    # building

    def _build(self):
        self.folder = QLineEdit()
        self.folder.setPlaceholderText(texts.EVERYTHING)
        self.folder.setAccessibleName("Folder to look in")
        self.folder.returnPressed.connect(self.scan)
        self.browse = Button("Browse")
        self.browse.clicked.connect(self._browse)
        self.browse.setEnabled(not self.backend.demo)
        if self.backend.demo:
            self.browse.setToolTip("The made-up computer has no folder window; type a path instead")
        self.scan_button = primary("Scan")
        self.scan_button.setMinimumWidth(88)
        self.scan_button.setToolTip("Scan (F5)")
        self.scan_button.clicked.connect(self._scan_or_stop)
        self.filter = QLineEdit()
        self.filter.setPlaceholderText("Filter (Ctrl+F)")
        self.filter.setAccessibleName("Filter the list by name, kind or path")
        self.filter.setClearButtonEnabled(True)
        self.filter.setFixedWidth(228)
        self.filter.textChanged.connect(self._filtered)

        top = QHBoxLayout()
        top.setSpacing(8)
        top.addWidget(QLabel("Look in"))
        top.addWidget(self.folder, 1)
        top.addWidget(self.browse)
        top.addWidget(self.scan_button)
        top.addSpacing(16)
        top.addWidget(self.filter)

        self.model = ListModel(self.session, self.backend.clock, self)
        self.table = ListView(self.model)
        self.core = Core()
        self.details = Details(self.backend)
        self.table.opened.connect(self.details.setFocus)
        self.table.pick_safe.connect(self.pick_safe)
        self.table.selectionModel().currentRowChanged.connect(lambda *_: self._show_current())
        self.table.verticalScrollBar().valueChanged.connect(self._mark_shown)
        self.table.setContextMenuPolicy(Qt.CustomContextMenu)
        self.table.customContextMenuRequested.connect(self._menu)
        self.model.dataChanged.connect(lambda *_: self._footer())
        self.core.wanted.connect(self._jump)

        list_page = QWidget()
        row = QHBoxLayout(list_page)
        row.setContentsMargins(0, 0, 0, 0)
        row.setSpacing(8)
        row.addWidget(self.core)
        row.addWidget(self.table, 1)
        row.addWidget(self.details)
        self.notice = Notice()
        self.notice.acted.connect(self._from_notice)
        self.pages = QStackedWidget()
        self.pages.addWidget(self.notice)
        self.pages.addWidget(list_page)

        self.status = QLabel()
        self.status.setObjectName("muted")
        self.status.setSizePolicy(QSizePolicy.Ignored, QSizePolicy.Preferred)   # gives way first
        self.small = QCheckBox()
        self.small.toggled.connect(self._show_small)
        self.safe_button = Button("Pick all safe")
        self.safe_button.setToolTip("Pick or release everything under Safe to clean (Ctrl+A)")
        self.safe_button.clicked.connect(self.pick_safe)
        self.picked = QLabel()
        self.review_button = primary("Review")
        self.review_button.setToolTip("See what goes where before anything happens (Ctrl+Enter)")
        self.review_button.clicked.connect(self.review)

        bottom = QHBoxLayout()
        bottom.setSpacing(12)
        bottom.addWidget(self.status, 1)
        bottom.addWidget(self.small)
        bottom.addWidget(self.safe_button)
        bottom.addSpacing(8)
        bottom.addWidget(self.picked)
        bottom.addWidget(self.review_button)

        body = QWidget()
        box = QVBoxLayout(body)
        box.setContentsMargins(12, 12, 12, 10)
        box.setSpacing(10)
        box.addLayout(top)
        box.addWidget(self.pages, 1)
        box.addLayout(bottom)
        self.setCentralWidget(body)
        for first, second in zip(chain := (self.folder, self.browse, self.scan_button, self.filter, self.table,
                                           self.details, self.small, self.safe_button, self.review_button), chain[1:]):
            QWidget.setTabOrder(first, second)
        self.folder.setFocus()

    def _shortcuts(self):
        for keys, run in (("F5", self.scan), ("Ctrl+F", self._to_filter), ("Esc", self._back),
                          ("Ctrl+Return", self.review), ("Ctrl+Enter", self.review), ("Ctrl+L", self.folder.setFocus)):
            QShortcut(QKeySequence(keys), self).activated.connect(run)

    def _restore(self):
        if self.backend.demo:
            return
        settings = QSettings("Dustpan", "Dustpan 1")
        if settings.value("geometry"):
            self.restoreGeometry(settings.value("geometry"))
        self.folder.setText(settings.value("folder", ""))

    # scanning

    def _scan_or_stop(self):
        if self.job:
            self.stop()
        else:
            self.scan()

    def scan(self):
        if self.job:
            return
        text = self.folder.text().strip().strip('"')
        root = self.backend.resolve(text) if text else self.backend.home
        everything = not text or root.lower() == self.backend.home.lower()
        problem = jobs.folder_problem(self.backend, root)
        self.session.clear()
        self.caches, self.end = (), None
        self.session.base = root
        self._refresh()
        if problem:
            self.show_state("error", problem)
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
        self._status = jobs.Status()
        self.scan_button.setText("Stop")
        self.show_state("scanning")

    def stop(self):
        if self.job:
            self.job.cancel()
            self.scan_button.setEnabled(False)
            self.status.setText("Stopping")

    def found(self, report):
        finds, self._status = report
        if finds:
            self.session.add(finds)
            first = self.table.current_line() is None
            self._refresh()
            if first:
                self.table.choose_first()
            self.show_state("scanning")
        else:
            self._footer()

    def ended(self, end):
        self.job, self.end, self.caches = None, end, end.caches
        self.scan_button.setText("Scan")
        self.scan_button.setEnabled(True)
        self._refresh()
        if self.session.items() and self.table.current_line() is None:
            self.table.choose_first()
        self.show_state("results")
        if self.model.lines:
            self.table.setFocus()

    def failed(self, why):
        self.job = None
        self.scan_button.setText("Scan")
        self.scan_button.setEnabled(True)
        self.show_state("error", why)

    def _from_notice(self):
        if self.state in ("error", "empty") and not (self.end and self.end.stopped):
            self.folder.clear()
        self.scan()

    # what is shown

    def _cache_lines(self):
        words = self.session.text.lower().split()
        return [CacheLine(cache, size) for cache, size in self.caches
                if size >= SMALL and all(word in f"{cache.title} {cache.command}".lower() for word in words)]

    def _refresh(self):
        self.model.show(lines(self.session.visible(), self._cache_lines()))
        self.core.set_lines(self.model.lines)
        self._show_current()
        self._footer()
        QTimer.singleShot(0, self._mark_shown)

    def show_state(self, state, problem=""):
        """Choose between the list and a page of words."""
        if state == "results" and not self.model.lines:
            state = "empty"
        self.state = state
        listed = state in ("results", "scanning") and bool(self.model.lines)
        if state == "start":
            self.notice.show_text(texts.START_HEAD, texts.START_BODY, "Scan")
        elif state == "scanning" and not listed:
            self.notice.show_text(texts.SCANNING_HEAD, texts.SCANNING_BODY)
        elif state == "error":
            self.notice.show_text(texts.ERROR_HEAD, problem, texts.OWN_FOLDER)
        elif state == "empty":
            count, size = self.session.hidden_small()
            if self.session.text:
                self.notice.show_text(texts.FILTER_EMPTY_HEAD, texts.FILTER_EMPTY_BODY)
            elif count:
                self.notice.show_text(texts.EMPTY_HEAD, texts.small_only(count, size))
            elif self.end and self.end.stopped:
                self.notice.show_text(texts.STOPPED_EMPTY_HEAD, texts.STOPPED_EMPTY_BODY, "Scan")
            else:
                own = texts.OWN_FOLDER if self.folder.text() else ""
                self.notice.show_text(texts.EMPTY_HEAD, texts.EMPTY_BODY, own)
        self.pages.setCurrentIndex(1 if listed else 0)
        self._footer()

    def _footer(self):
        items = self.session.items()
        self.filter.setEnabled(bool(items))
        if self.state == "scanning":
            self.status.setText(texts.status_scanning(self._status.folders, len(items), self.session.total()))
            self.status.setToolTip(self._status.where)
        elif self.end and self.state in ("results", "empty"):
            self.status.setText(texts.status_done(self.end.folders, len(items), self.session.total(),
                                                  self.end.seconds, self.end.stopped))
        else:
            total, free = self.backend.drive_use(self.backend.drive_root)
            self.status.setText(f"{self.backend.drive_root[:2]}  {sizes.show(free)} free of {sizes.show(total)}")
        count, size = self.session.hidden_small()
        if self.session.small:
            count, size = 0, 0
        self.small.setVisible(bool(count) or self.session.small)
        self.small.setText("Show small things" if self.session.small else texts.hidden(count, size))
        chosen = self.session.chosen()
        self.core.set_picked(self.session.picked)
        self.picked.setText(texts.picked(len(chosen), sum(item.size for item in chosen)))
        self.picked.setMinimumWidth(self.picked.fontMetrics().horizontalAdvance(self.picked.text()) + 8)
        self.picked.setVisible(bool(items))
        self.safe_button.setVisible(bool(items))
        self.review_button.setVisible(bool(items))
        self.review_button.setEnabled(bool(chosen) and self.state != "scanning")

    def _show_current(self):
        self.details.show_line(self.table.current_line())

    def _mark_shown(self):
        height = self.table.viewport().height()
        first = self.table.rowAt(0)
        last = self.table.rowAt(height - 1)
        if first < 0:
            self.core.set_shown(set())
            return
        last = last if last >= 0 else len(self.model.lines) - 1
        self.core.set_shown({line.key for line in self.model.lines[first:last + 1]})

    def resizeEvent(self, event):
        super().resizeEvent(event)
        self.details.setFixedWidth(312 if self.width() >= 1080 else 280)
        QTimer.singleShot(0, self._mark_shown)

    # what the person does

    def _filtered(self, text):
        self.session.text = text
        self._refresh()
        if self.end or self.job:
            self.show_state("scanning" if self.job else "results")
            if self.table.current_line() is None:
                self.table.choose_first()

    def _show_small(self, on):
        self.session.small = on
        self._refresh()
        self.show_state("scanning" if self.job else "results" if self.end else self.state)

    def pick_safe(self):
        self.session.pick_safe()
        self.model.repaint_checks()
        self._footer()

    def _jump(self, key):
        for row, line in enumerate(self.model.lines):
            if line.key == key:
                index = self.model.index(row, THING)
                self.table.setCurrentIndex(index)
                self.table.scrollTo(index, self.table.PositionAtCenter)
                self.table.setFocus()

    def _menu(self, point):
        index = self.table.indexAt(point)
        line = index.data(ITEM) if index.isValid() else None
        if line is None or isinstance(line, Heading):
            return
        self.table.setCurrentIndex(index)
        menu = QMenu(self)
        if not isinstance(line, CacheLine):
            menu.addAction("Release" if line.key in self.session.picked else "Pick", self.table.toggle_current)
        menu.addAction(self.details.copy.text(), lambda: QApplication.clipboard().setText(self.details.copy_text))
        if self.details.path and not self.backend.demo:
            menu.addAction("Open folder", self.details.open.click)
        menu.exec_(self.table.viewport().mapToGlobal(point))

    def _browse(self):
        chosen = QFileDialog.getExistingDirectory(self, "Folder to look in", self.folder.text() or self.backend.home)
        if chosen:
            self.folder.setText(chosen.replace("/", "\\"))
            self.scan()

    def _to_filter(self):
        self.filter.setFocus()
        self.filter.selectAll()

    def _back(self):
        """Esc: out of the details, else clear the filter, else stop the scan."""
        if self.details.isAncestorOf(self.focusWidget() or self) or self.focusWidget() is self.details:
            self.table.setFocus()
        elif self.filter.text():
            self.filter.clear()
            self.table.setFocus()
        elif self.job:
            self.stop()
        else:
            self.table.setFocus()

    def make_review(self):
        dialog = ReviewDialog(self.backend, self.session.chosen(), self)
        dialog.cleaned.connect(self.cleaned)
        return dialog

    def review(self):
        if self.session.chosen() and self.state != "scanning":
            self.dialog = self.make_review()
            self.dialog.exec_()
            self.dialog = None
            self.table.setFocus()

    def cleaned(self, outcomes):
        self.session.forget([o.find.path for o in outcomes if o.done or o.moved])
        self._refresh()
        if self.table.current_line() is None:
            self.table.choose_first()
        self.show_state("results")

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
            self.job.wait()         # a scan gives up at its next look at the disk
        if not self.backend.demo:
            settings = QSettings("Dustpan", "Dustpan 1")
            settings.setValue("geometry", self.saveGeometry())
            settings.setValue("folder", self.folder.text())
        super().closeEvent(event)
