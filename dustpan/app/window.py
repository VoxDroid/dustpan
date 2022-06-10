"""The one window: where to look, the list, and the line at the bottom."""
from PyQt5.QtCore import Qt
from PyQt5.QtGui import QKeySequence
from PyQt5.QtWidgets import (
    QFileDialog,
    QHBoxLayout,
    QHeaderView,
    QLabel,
    QLineEdit,
    QMainWindow,
    QPushButton,
    QShortcut,
    QSizePolicy,
    QStackedWidget,
    QTreeWidget,
    QTreeWidgetItem,
    QVBoxLayout,
    QWidget,
)

from .. import ages, sizes
from . import jobs, texts
from .notice import Notice
from .session import Session
from .widgets import primary
from .worker import Job


class Window(QMainWindow):
    def __init__(self, backend, parent=None):
        super().__init__(parent)
        self.backend = backend
        self.session = Session(backend.home)
        self.job, self.end = None, None
        self.state, self._status = "start", jobs.Status()
        self.setWindowTitle(texts.DEMO_TITLE if backend.demo else texts.APP)
        self.resize(1180, 760)
        self.setMinimumSize(920, 560)
        self._build()
        self._shortcuts()
        self.show_state("start")

    # building

    def _build(self):
        self.folder = QLineEdit()
        self.folder.setPlaceholderText(texts.EVERYTHING)
        self.folder.returnPressed.connect(self.scan)
        self.browse = QPushButton("Browse")
        self.browse.clicked.connect(self._browse)
        self.browse.setEnabled(not self.backend.demo)
        if self.backend.demo:
            self.browse.setToolTip("The made-up computer has no folder window; type a path instead")
        self.scan_button = primary("Scan")
        self.scan_button.setMinimumWidth(88)
        self.scan_button.clicked.connect(self._scan_or_stop)
        top = QHBoxLayout()
        top.setSpacing(8)
        top.addWidget(QLabel("Look in"))
        top.addWidget(self.folder, 1)
        top.addWidget(self.browse)
        top.addWidget(self.scan_button)

        self.table = QTreeWidget()
        self.table.setHeaderLabels(["What", "Where", "Kind", "Why it can go", "Changed", "Size"])
        self.table.setRootIsDecorated(False)
        self.table.header().setStretchLastSection(False)
        self.table.header().setSectionResizeMode(0, QHeaderView.Stretch)
        for column, width in enumerate((220, 110, 248, 92, 84), 1):
            self.table.setColumnWidth(column, width)

        list_page = QWidget()
        row = QHBoxLayout(list_page)
        row.setContentsMargins(0, 0, 0, 0)
        row.setSpacing(8)
        row.addWidget(self.table, 1)
        self.notice = Notice()
        self.pages = QStackedWidget()
        self.pages.addWidget(self.notice)
        self.pages.addWidget(list_page)

        self.status = QLabel()
        self.status.setObjectName("muted")
        self.status.setSizePolicy(QSizePolicy.Ignored, QSizePolicy.Preferred)   # gives way first
        bottom = QHBoxLayout()
        bottom.setSpacing(12)
        bottom.addWidget(self.status, 1)

        body = QWidget()
        box = QVBoxLayout(body)
        box.setContentsMargins(12, 12, 12, 10)
        box.setSpacing(10)
        box.addLayout(top)
        box.addWidget(self.pages, 1)
        box.addLayout(bottom)
        self.setCentralWidget(body)
        self.folder.setFocus()

    def _shortcuts(self):
        QShortcut(QKeySequence("Esc"), self).activated.connect(self.stop)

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
        self.end = None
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
            self._refresh()
            self.show_state("scanning")
        else:
            self._footer()

    def ended(self, end):
        self.job, self.end = None, end
        self.scan_button.setText("Scan")
        self.scan_button.setEnabled(True)
        self._refresh()
        self.show_state("results")
        if self.session.items():
            self.table.setFocus()

    def failed(self, why):
        self.job = None
        self.scan_button.setText("Scan")
        self.scan_button.setEnabled(True)
        self.show_state("error", why)

    # what is shown

    def _refresh(self):
        self.table.clear()
        shown = self.session.visible()
        for safe, title, note in ((True, texts.SAFE_HEADING, texts.SAFE_NOTE), (False, texts.CHECK_HEADING, texts.CHECK_NOTE)):
            part = [item for item in shown if item.safe == safe]
            if not part:
                continue
            heading = QTreeWidgetItem(self.table, [f"{title}, {note}, {sizes.show(sum(item.size for item in part))}"])
            heading.setFirstColumnSpanned(True)
            heading.setFlags(Qt.ItemIsEnabled)
            for item in part:
                QTreeWidgetItem(self.table, [item.title, item.where, item.kind_name, texts.REASONS[item.rule.key],
                                             ages.ago(self.backend.clock() - item.changed), sizes.show(item.size)])
        self._footer()

    def show_state(self, state, problem=""):
        """Choose between the list and a page of words."""
        if state == "results" and not self.session.items():
            state = "empty"
        self.state = state
        listed = state in ("results", "scanning") and bool(self.session.items())
        if state == "start":
            self.notice.show_text(texts.START_HEAD, texts.START_BODY)
        elif state == "scanning" and not listed:
            self.notice.show_text(texts.SCANNING_HEAD, texts.SCANNING_BODY)
        elif state == "error":
            self.notice.show_text(texts.ERROR_HEAD, problem)
        elif state == "empty":
            self.notice.show_text(texts.EMPTY_HEAD, texts.EMPTY_BODY)
        self.pages.setCurrentIndex(1 if listed else 0)
        self._footer()

    def _footer(self):
        items = self.session.items()
        if self.state == "scanning":
            self.status.setText(texts.status_scanning(self._status.folders, len(items), self.session.total()))
        elif self.end and self.state in ("results", "empty"):
            self.status.setText(texts.status_done(self.end.folders, len(items), self.session.total()))
        else:
            self.status.clear()

    # what the person does

    def _browse(self):
        chosen = QFileDialog.getExistingDirectory(self, "Folder to look in", self.folder.text() or self.backend.home)
        if chosen:
            self.folder.setText(chosen.replace("/", "\\"))
            self.scan()
