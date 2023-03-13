"""The tools above the list: where to look and the filter, or the way down into the drive."""
from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import (QCheckBox, QHBoxLayout, QLineEdit, QProgressBar, QStackedWidget, QVBoxLayout, QWidget)

from . import texts
from .widgets import Elided, button


class Bars(QWidget):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.setObjectName("bar")
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground)

        self.folder = QLineEdit()
        self.folder.setPlaceholderText(texts.EVERYTHING)
        self.folder.setAccessibleName("Folder to look in")
        self.folder.setMaximumWidth(440)
        self.scan = button("Scan")
        self.scan.setMinimumWidth(84)
        self.scan.setToolTip("Scan (F5)")
        self.filter = QLineEdit()
        self.filter.setPlaceholderText("Filter (Ctrl+F)")
        self.filter.setAccessibleName("Filter the list by name, kind or path")
        self.filter.setClearButtonEnabled(True)
        self.filter.setMaximumWidth(240)
        can = QWidget()
        row = QHBoxLayout(can)
        row.setContentsMargins(0, 0, 0, 0)
        row.setSpacing(8)
        row.addWidget(self.folder, 5)
        row.addWidget(self.scan)
        row.addStretch(1)
        row.addWidget(self.filter, 3)

        self.place = Elided("big")
        self.up = button("Up")
        self.up.setToolTip("Back to the folder above (Backspace)")
        drive = QWidget()
        row = QHBoxLayout(drive)
        row.setContentsMargins(0, 0, 0, 0)
        row.addWidget(self.place, 1)
        row.addWidget(self.up)

        self.tools = QStackedWidget()
        self.tools.addWidget(can)
        self.tools.addWidget(drive)
        self.tools.setFixedHeight(36)

        self.status = Elided("muted")
        self.small = QCheckBox()
        line = QHBoxLayout()
        line.addWidget(self.status, 1)
        line.addWidget(self.small)

        self.busy = QProgressBar()
        self.busy.setRange(0, 0)
        self.busy.setTextVisible(False)

        box = QVBoxLayout(self)
        box.setContentsMargins(0, 0, 0, 0)
        box.setSpacing(0)
        inner = QVBoxLayout()
        inner.setContentsMargins(20, 12, 16, 7)
        inner.setSpacing(7)
        inner.addWidget(self.tools)
        inner.addLayout(line)
        box.addLayout(inner)
        box.addWidget(self.busy)
        self.set_busy(False)

    def set_busy(self, on):
        policy = self.busy.sizePolicy()
        policy.setRetainSizeWhenHidden(True)
        self.busy.setSizePolicy(policy)
        self.busy.setVisible(on)
