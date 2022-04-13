"""The one window: where to look, the list, and the line at the bottom."""
import os
import time

from PyQt5.QtCore import Qt
from PyQt5.QtWidgets import (
    QApplication,
    QHBoxLayout,
    QLabel,
    QLineEdit,
    QListWidget,
    QMainWindow,
    QPushButton,
    QSizePolicy,
    QVBoxLayout,
    QWidget,
)

from .. import paths, report
from ..examine import Examiner, Find
from ..guard import Guard
from ..scan import scan


class Window(QMainWindow):
    def __init__(self, disk, places, parent=None):
        super().__init__(parent)
        self.disk, self.places = disk, places
        self.finds = []
        self.state = "start"
        self.setWindowTitle("Dustpan")
        self.resize(1180, 760)
        self.setMinimumSize(920, 560)
        self._build()
        self.show_state("start")

    # building

    def _build(self):
        self.folder = QLineEdit()
        self.folder.setPlaceholderText("Your folder")
        self.folder.returnPressed.connect(self.scan)
        self.scan_button = QPushButton("Scan")
        self.scan_button.setMinimumWidth(88)
        self.scan_button.clicked.connect(self.scan)
        top = QHBoxLayout()
        top.setSpacing(8)
        top.addWidget(QLabel("Look in"))
        top.addWidget(self.folder, 1)
        top.addWidget(self.scan_button)

        self.table = QListWidget()

        self.status = QLabel()
        self.status.setSizePolicy(QSizePolicy.Ignored, QSizePolicy.Preferred)   # gives way first
        bottom = QHBoxLayout()
        bottom.setSpacing(12)
        bottom.addWidget(self.status, 1)

        body = QWidget()
        box = QVBoxLayout(body)
        box.setContentsMargins(12, 12, 12, 10)
        box.setSpacing(10)
        box.addLayout(top)
        box.addWidget(self.table, 1)
        box.addLayout(bottom)
        self.setCentralWidget(body)
        self.folder.setFocus()

    # scanning

    def scan(self):
        text = self.folder.text().strip()
        root = paths.tidy(os.path.realpath(text)) if text else self.places.profile
        self.finds = []
        self._refresh()
        QApplication.setOverrideCursor(Qt.WaitCursor)
        try:
            examiner = Examiner(self.disk, Guard(self.places), time.time())
            self.finds = [one for one in scan(examiner, root) if isinstance(one, Find)]
        finally:
            QApplication.restoreOverrideCursor()
        self._refresh()
        self.show_state("results")

    # what is shown

    def _refresh(self):
        self.table.clear()
        for find in self.finds:
            self.table.addItem(report.visible(find.path))
        self._footer()

    def show_state(self, state):
        if state == "results" and not self.finds:
            state = "empty"
        self.state = state
        self._footer()

    def _footer(self):
        found = len(self.finds)
        if self.state in ("results", "empty"):
            self.status.setText(f"{found:,} things found" if found else "Nothing found")
        else:
            self.status.clear()

    # what the person does
