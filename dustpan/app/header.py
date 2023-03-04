"""The top of the window: the name, the drive and the theme."""
from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QHBoxLayout, QWidget

from . import texts
from .widgets import button, label

class Header(QWidget):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.setObjectName("header")
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground)
        self.setFixedHeight(56)
        row = QHBoxLayout(self)
        row.setContentsMargins(20, 0, 14, 0)
        row.setSpacing(26)
        row.addWidget(label("wordmark", texts.APP, wrap=False))
        row.addStretch()
        self.drive = label("muted", wrap=False)
        self.theme = button("", quiet=True)
        self.theme.setToolTip("Light or dark")
        row.addWidget(self.drive)
        row.addWidget(self.theme)
