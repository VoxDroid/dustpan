"""The tools above the list: where to look and the filter."""
from PyQt6.QtWidgets import QHBoxLayout, QLineEdit, QWidget

from . import texts
from .widgets import button, label


class Bars(QWidget):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.folder = QLineEdit()
        self.folder.setPlaceholderText(texts.EVERYTHING)
        self.folder.setAccessibleName("Folder to look in")
        self.browse = button("Browse")
        self.scan = button("Scan", main=True)
        self.scan.setMinimumWidth(84)
        self.scan.setToolTip("Scan (F5)")
        self.filter = QLineEdit()
        self.filter.setPlaceholderText("Filter (Ctrl+F)")
        self.filter.setAccessibleName("Filter the list by name, kind or path")
        self.filter.setClearButtonEnabled(True)
        self.filter.setFixedWidth(228)

        row = QHBoxLayout(self)
        row.setContentsMargins(12, 12, 12, 0)
        row.setSpacing(8)
        row.addWidget(label("", "Look in", wrap=False))
        row.addWidget(self.folder, 1)
        row.addWidget(self.browse)
        row.addWidget(self.scan)
        row.addSpacing(16)
        row.addWidget(self.filter)
