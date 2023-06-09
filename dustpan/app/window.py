"""The window: two views of the same computer, the pan, and the review step."""
from PyQt6.QtCore import QSettings, QTimer, Qt
from PyQt6.QtGui import QKeySequence, QShortcut
from PyQt6.QtWidgets import (QApplication, QHBoxLayout, QMainWindow, QMenu, QStackedWidget, QVBoxLayout, QWidget)

from .. import paths, sizes
from . import drive, jobs, texts
from .bars import Bars
from .core import Core
from .details import Details
from .header import CAN, DRIVE, Header
from .listing import Heading, can_go
from .model import ListModel
from .notice import Notice
from .pan import Pan
from .review import Review
from .session import SMALL, Session
from .view import StrataList
from .worker import Job


class Window(QMainWindow):
    def __init__(self, backend, theme, parent=None):
        super().__init__(parent)
        self.backend, self.theme = backend, theme
        self.session = Session(backend.home)
        self.tab = CAN
        # What can go
        self.state, self.job, self.end, self.caches, self.problem = "start", None, None, (), ""
        self._status = jobs.Status()
        # What fills the drive
        self.drive_state, self.drive_job, self.tree, self.names = "start", None, None, []
        self._drive_status = jobs.Status()
        self._places = {}           # tab or folder -> the key that was current there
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
        self.header.chosen.connect(self.show_tab)
        self.header.theme.clicked.connect(self._next_theme)
        bars = self.bars
        bars.folder.returnPressed.connect(self.scan)
        bars.scan.clicked.connect(self._scan_or_stop)
        bars.filter.textChanged.connect(self._filtered)
        bars.small.toggled.connect(self._show_small)
        bars.again.clicked.connect(self._drive_or_stop)
        bars.crumbs.went.connect(self._up_to)

        picked = lambda: self.session.picked
        self.model = ListModel(picked, self)
        self.list = StrataList(self.model, self.theme, picked, "Things that can be cleaned")
        self.core = Core(self.list, self.theme, picked)
        self.details = Details(self.backend, self.theme)
        self.list.toggled.connect(self.toggle)
        self.list.pick_safe.connect(self.pick_safe)
        self.list.opened.connect(self._opened)
        self.list.up.connect(self.up)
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
        self.notice = Notice(self.theme)
        self.notice.acted.connect(self._from_notice)
        self.content = QStackedWidget()
        self.content.addWidget(self.notice)
        self.content.addWidget(sample)

        self.pan = Pan(self.theme)
        self.pan.pick_safe.clicked.connect(self.pick_safe)
        self.pan.empty.clicked.connect(self.empty_pan)
        self.pan.review.clicked.connect(self.review)

        column = QVBoxLayout()
        column.setContentsMargins(0, 0, 0, 0)
        column.setSpacing(0)
        column.addWidget(self.bars)
        column.addWidget(self.content, 1)
        column.addWidget(self.pan)
        browse = QWidget()
        row = QHBoxLayout(browse)
        row.setContentsMargins(0, 0, 0, 0)
        row.setSpacing(0)
        row.addLayout(column, 1)
        row.addWidget(self.details)

        self.reviewing = Review(self.backend, self.theme)
        self.reviewing.closed.connect(self.leave_review)
        self.reviewing.cleaned.connect(self.cleaned)
        # Looked up each time: a new scan starts a new set of picks.
        self.reviewing.taken_out.connect(lambda key: self.session.picked.discard(key))

        self.screens = QStackedWidget()
        self.screens.addWidget(browse)
        self.screens.addWidget(self.reviewing)
        body = QWidget()
        body.setObjectName("paper")
        box = QVBoxLayout(body)
        box.setContentsMargins(0, 0, 0, 0)
        box.setSpacing(0)
        box.addWidget(self.header)
        box.addWidget(self.screens, 1)
        self.setCentralWidget(body)

        order = (self.header.tabs[CAN], self.header.tabs[DRIVE], self.header.theme, bars.folder, bars.scan, bars.filter,
                 bars.small, self.list, self.details.area, self.details.open, self.details.copy, self.pan.pick_safe,
                 self.pan.empty, self.pan.review)
        for first, second in zip(order, order[1:]):
            QWidget.setTabOrder(first, second)
        bars.folder.setFocus()

    def _shortcuts(self):
        for keys, run in (("F5", self.refresh), ("Ctrl+F", self._to_filter), ("Esc", self._back),
                          ("Ctrl+Return", self.review), ("Ctrl+Enter", self.review), ("Alt+Up", self.up),
                          ("Ctrl+L", self.bars.folder.setFocus), ("Ctrl+1", lambda: self.show_tab(CAN)),
                          ("Ctrl+2", lambda: self.show_tab(DRIVE))):
            QShortcut(QKeySequence(keys), self).activated.connect(run)

    def _restore(self):
        if self.backend.demo:
            return
        settings = QSettings("Dustpan", "Dustpan 2")
        if settings.value("geometry"):
            self.restoreGeometry(settings.value("geometry"))
        self.bars.folder.setText(settings.value("folder", ""))

    def _themed(self):
        self.header.theme.setText(texts.THEMES[self.theme.mode])
        self.list.viewport().update()

    def _next_theme(self):
        self.theme.next_mode()
        self.header.theme.setText(texts.THEMES[self.theme.mode])
        if not self.backend.demo:
            QSettings("Dustpan", "Dustpan 2").setValue("theme", self.theme.mode)

    def resizeEvent(self, event):
        super().resizeEvent(event)
        side = 330 if self.width() >= 1200 else 290
        self.details.setFixedWidth(side)
        self.core.setFixedWidth(max(190, min(300, int((self.width() - side) * .29))))

    # what can go

    def _scan_or_stop(self):
        if self.job:
            self.stop()
        else:
            self.scan()

    def scan(self):
        if self.job or self.screens.currentIndex():
            return
        text = self.bars.folder.text().strip().strip('"')
        root = self.backend.resolve(text) if text else self.backend.home
        everything = not text or root.lower() == self.backend.home.lower()
        self.problem = jobs.folder_problem(self.backend, root)
        self.session.clear()
        self.session.base = root
        self.caches, self.end = (), None
        self._places.pop(CAN, None)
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
            self.bars.status.setText("Stopping")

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

    # what fills the drive

    def _drive_or_stop(self):
        if self.drive_job:
            self.drive_job.cancel()
            self.bars.again.setEnabled(False)
        else:
            self.measure_drive()

    def measure_drive(self):
        if self.drive_job:
            return
        self.tree, self.names = None, []
        self.drive_state, self._drive_status = "working", jobs.Status()
        backend = self.backend
        def work(emit, cancelled):
            top = jobs.tree_job(backend, backend.drive_root, emit, cancelled)
            return drive.Tree(top) if top else None     # also sorted out here: a real drive is large

        self.drive_job = Job(work, self)
        self.drive_job.report.connect(self._drive_progress)
        self.drive_job.ended.connect(self.drive_ended)
        self.drive_job.failed.connect(self._drive_failed)
        self.drive_job.start()
        self.render()

    def _drive_progress(self, report):
        _, self._drive_status = report
        if self.tab == DRIVE:
            self._chrome()

    def drive_ended(self, tree):
        self.drive_job, self.tree = None, tree
        self.drive_state = "ready" if tree else "stopped"
        self.render()

    def _drive_failed(self, why):
        self.drive_job, self.drive_state, self.problem = None, "error", why
        self.render()

    def _go(self, names):
        current = self.list.current_line()
        self._places[tuple(self.names)] = current.key if current else ""
        came_from = paths.key(self.tree.walk(self.names)[1])
        deeper = len(names) > len(self.names)
        self.names = list(names)
        self.render()
        # Going up lands on the folder that was left.
        wanted = self._places.get(tuple(names), "") if deeper else came_from
        if not wanted or not self.list.choose(wanted, center=True):
            self.list.choose_first()

    def up(self):
        if self.tab == DRIVE and self.names:
            self._go(self.names[:-1])

    def _up_to(self, keep):
        self._go(self.names[:keep])
        self.list.setFocus()

    def _opened(self, line):
        if self.tab == DRIVE and line.node and line.node[0].folder and line.node[0].below:
            self._go([*self.names, line.node[0].name])
        else:
            self.details.focus()

    # what is shown

    def show_tab(self, name):
        if self.screens.currentIndex():
            return
        current = self.list.current_line()
        self._places[self.tab] = (current.key if current else "", self.list.verticalScrollBar().value())
        self.tab = name
        self.header.tabs[name].setChecked(True)
        self.model.show([])
        self.list.setCurrentIndex(self.model.index(-1))
        self.render()
        key, scroll = self._places.get(name, ("", 0))
        if key and self.list.choose(key):
            self.list.verticalScrollBar().setValue(scroll)
        self.list.setFocus()

    def _cache_pairs(self):
        words = self.session.text.lower().split()
        return [(cache, size) for cache, size in self.caches
                if size >= SMALL and all(word in f"{cache.title} {cache.command}".lower() for word in words)]

    def _lines(self):
        if self.tab == CAN:
            if self.state not in ("scanning", "results"):
                return []
            return can_go(self.session.visible(), self._cache_pairs(), self.backend.clock())
        if not self.tree:
            return []
        items = self.session.items()
        finds = [find for item in items for find in item.finds]
        keys = {paths.key(item.finds[0].path): item.key for item in items if item.count == 1}
        return drive.lines(self.tree, self.names, drive.going(finds), keys, self.backend.drive_use(self.backend.drive_root))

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
            self.notice.sample.show_drive(self.backend.drive_root, *self.backend.drive_use(self.backend.drive_root))
            self.content.setCurrentIndex(0)
        self._chrome()
        self._show_current()
        QTimer.singleShot(0, self.core.update)

    def _words(self):
        notice = self.notice
        if self.tab == DRIVE:
            if self.drive_state == "working":
                notice.show_text(texts.DRIVE_WORKING_HEAD, "Every folder of the drive is read once.")
            elif self.drive_state == "stopped":
                notice.show_text(texts.DRIVE_STOPPED_HEAD, texts.DRIVE_STOPPED_BODY, texts.DRIVE_START_BUTTON)
            elif self.drive_state == "error":
                notice.show_text(texts.ERROR_HEAD, self.problem, texts.DRIVE_START_BUTTON)
            else:
                notice.show_text(texts.DRIVE_START_HEAD, texts.DRIVE_START_BODY, texts.DRIVE_START_BUTTON)
        elif self.state == "start":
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
        if self.tab == DRIVE:
            self.measure_drive()
            return
        if self.state == "error" or self.state == "results" and not (self.end and self.end.stopped):
            self.bars.folder.clear()
        self.scan()

    def _chrome(self):
        """The bars, the header's drive line and the pan."""
        bars, items = self.bars, self.session.items()
        total, free = self.backend.drive_use(self.backend.drive_root)
        self.header.drive.setText(f"{self.backend.drive_root[:2]}  {texts.free_of(free, total)}")
        bars.tools.setCurrentIndex(self.tab == DRIVE)
        bars.scan.setText("Stop" if self.state == "scanning" else "Scan")
        bars.scan.setEnabled(True)
        bars.again.setText("Stop" if self.drive_job else "Add it up again")
        bars.again.setEnabled(True)
        bars.again.setVisible(bool(self.drive_job) or self.drive_state == "ready")
        bars.filter.setEnabled(bool(items))
        count, size = self.session.hidden_small()
        bars.small.setVisible(self.tab == CAN and bool(items) and (bool(count) or self.session.small))
        bars.small.setText("Show small things" if self.session.small else texts.hidden(count, size))
        status, tip = "", ""
        if self.tab == DRIVE:
            bars.set_busy(bool(self.drive_job))
            bars.crumbs.show_path(self.backend.drive_root, self.names)
            if self.drive_job:
                status = f"Read {texts.number(self._drive_status.folders, 'folder')}   {self._drive_status.where}"
            elif self.tree:
                node, path = self.tree.walk(self.names)
                status = f"{sizes.show(node.size)} in {path}. Enter opens a folder, Backspace goes back up."
                if not items:
                    status = f"{sizes.show(node.size)} in {path}. Scan under What can go to see what of it can go."
        else:
            bars.set_busy(bool(self.job))
            if self.state == "scanning":
                status = texts.status_scanning(self._status.folders, len(items), self.session.total())
                status += f"   {self._status.where}"
                tip = self._status.where
            elif self.state == "results" and self.end:
                status = texts.status_done(self.end.folders, len(items), self.session.total(), self.end.seconds,
                                           self.end.stopped)
        bars.status.setText(status)
        bars.status.setToolTip(tip)
        self.pan.show_picked(self.session.chosen(), self.session.total(), bool(items), self.state != "scanning")
        self.pan.setVisible(bool(items))

    def _show_current(self):
        total, _ = self.backend.drive_use(self.backend.drive_root)
        line = self.list.current_line() if self.content.currentIndex() == 1 else None
        self.details.show_line(line, total)
        self.details.setVisible(self.content.currentIndex() == 1)

    # what the person does

    def toggle(self, key):
        self.session.toggle(key)
        self._repaint_picks()

    def pick_safe(self):
        if self.state == "results" or self.state == "scanning":
            self.session.pick_safe()
            self._repaint_picks()

    def empty_pan(self):
        self.session.picked.clear()
        self._repaint_picks()
        self.list.setFocus()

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
            menu.addAction("Take out of the pan" if line.pick in self.session.picked else "Put in the pan",
                           self.list.toggle_current)
        if self.details.copy_text:
            menu.addAction(self.details.copy.text(), lambda: QApplication.clipboard().setText(self.details.copy_text))
        if self.details.path and not self.backend.demo:
            menu.addAction("Open folder", self.details.open.click)
        menu.exec(self.list.viewport().mapToGlobal(point))

    def refresh(self):
        if self.screens.currentIndex():
            return
        if self.tab == DRIVE:
            self.measure_drive()
        else:
            self.scan()

    def _to_filter(self):
        if self.screens.currentIndex():
            return
        if self.tab != CAN:
            self.show_tab(CAN)
        self.bars.filter.setFocus()
        self.bars.filter.selectAll()

    def _back(self):
        """Esc: one step back from wherever one is."""
        if self.screens.currentIndex():
            self.reviewing.leave()
        elif self.details.has_focus():
            self.list.setFocus()
        elif self.tab == CAN and self.bars.filter.text():
            self.bars.filter.clear()
            self.list.setFocus()
        elif self.tab == CAN and self.job:
            self.stop()
        elif self.tab == DRIVE and self.drive_job:
            self.drive_job.cancel()
        elif self.tab == DRIVE and self.names:
            self.up()
        else:
            self.list.setFocus()

    # review

    def review(self):
        if self.screens.currentIndex() or not self.session.chosen() or self.state == "scanning":
            return
        self.screens.setCurrentIndex(1)
        for tab in self.header.tabs.values():
            tab.setEnabled(False)
        self.reviewing.open(self.session.chosen())

    def leave_review(self):
        self.screens.setCurrentIndex(0)
        for tab in self.header.tabs.values():
            tab.setEnabled(True)
        self.render()
        self.list.setFocus()

    def cleaned(self, outcomes):
        gone = [o.find.path for o in outcomes if o.done or o.moved]
        self.session.forget(gone)
        if gone:        # the sizes of the drive are no longer true
            self.tree, self.names, self.drive_state = None, [], "start"
        self._chrome()

    def _close_after_cleaning(self):
        """Stay open when something is not where it was: that must be seen."""
        if not any(o.moved for o in self.reviewing.outcomes):
            self.close()

    def closeEvent(self, event):
        if self.reviewing.job:          # let the thing it is on finish, then close
            self.reviewing.ask_stop()
            self.reviewing.job.finished.connect(self._close_after_cleaning)
            event.ignore()
            return
        for job in (self.job, self.drive_job):
            if job:
                job.cancel()
                job.wait()              # it gives up at its next look at the disk
        if not self.backend.demo:
            settings = QSettings("Dustpan", "Dustpan 2")
            settings.setValue("geometry", self.saveGeometry())
            settings.setValue("folder", self.bars.folder.text())
        super().closeEvent(event)
