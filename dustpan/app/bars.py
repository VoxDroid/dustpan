"""The tools above the list: where to look and the filter."""
from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QHBoxLayout, QLineEdit, QVBoxLayout, QWidget

from . import texts
from .widgets import button, label


class Bars(QWidget):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.setObjectName("bar")
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground)

        self.folder = QLineEdit()
        self.folder.setPlaceholderText(texts.EVERYTHING)
        self.folder.setAccessibleName("Folder to look in")
        self.folder.setMaximumWidth(440)
        self.browse = button("Browse")
        self.scan = button("Scan", main=True)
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
        row.addWidget(label("", "Look in", wrap=False))
        row.addWidget(self.folder, 5)
        row.addWidget(self.browse)
        row.addWidget(self.scan)
        row.addStretch(1)
        row.addWidget(self.filter, 3)

        can.setFixedHeight(36)

        box = QVBoxLayout(self)
        box.setContentsMargins(0, 0, 0, 0)
        box.setSpacing(0)
        inner = QVBoxLayout()
        inner.setContentsMargins(20, 12, 16, 7)
        inner.setSpacing(7)
        inner.addWidget(can)
        box.addLayout(inner)
