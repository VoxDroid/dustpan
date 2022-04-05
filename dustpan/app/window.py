"""The one window: a button and the list."""
import time

from PyQt5.QtWidgets import (
    QHBoxLayout,
    QListWidget,
    QMainWindow,
    QPushButton,
    QVBoxLayout,
    QWidget,
)

from .. import report
from ..examine import Examiner, Find
from ..guard import Guard
from ..scan import scan


class Window(QMainWindow):
    def __init__(self, disk, places, parent=None):
        super().__init__(parent)
        self.disk, self.places = disk, places
        self.finds = []
        self.setWindowTitle("Dustpan")
        self.resize(1180, 760)
        self.setMinimumSize(920, 560)
        self._build()

    # building

    def _build(self):
        self.scan_button = QPushButton("Scan")
        self.scan_button.setMinimumWidth(88)
        self.scan_button.clicked.connect(self.scan)
        top = QHBoxLayout()
        top.setSpacing(8)
        top.addWidget(self.scan_button)
        top.addStretch()

        self.table = QListWidget()

        body = QWidget()
        box = QVBoxLayout(body)
        box.setContentsMargins(12, 12, 12, 10)
        box.setSpacing(10)
        box.addLayout(top)
        box.addWidget(self.table, 1)
        self.setCentralWidget(body)

    # scanning

    def scan(self):
        root = self.places.profile
        self.finds = []
        self._refresh()
        examiner = Examiner(self.disk, Guard(self.places), time.time())
        self.finds = [one for one in scan(examiner, root) if isinstance(one, Find)]
        self._refresh()

    # what is shown

    def _refresh(self):
        self.table.clear()
        for find in self.finds:
            self.table.addItem(report.visible(find.path))

    # what the person does
