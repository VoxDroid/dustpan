"""The top of the window: the name, the two views, the drive and the theme."""
from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtWidgets import QButtonGroup, QHBoxLayout, QWidget

from . import texts
from .widgets import button, label

CAN, DRIVE = "can", "drive"


class Header(QWidget):
    chosen = pyqtSignal(str)            # CAN or DRIVE

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setObjectName("header")
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground)
        self.setFixedHeight(56)
        row = QHBoxLayout(self)
        row.setContentsMargins(20, 0, 14, 0)
        row.setSpacing(26)
        row.addWidget(label("wordmark", texts.APP, wrap=False))
        self.tabs = {CAN: button(texts.TAB_CAN, tab=True), DRIVE: button(texts.TAB_DRIVE, tab=True)}
        self.group = QButtonGroup(self)
        for number, (name, tab) in enumerate(self.tabs.items()):
            tab.setCheckable(True)
            tab.setToolTip(f"Ctrl+{number + 1}")
            tab.clicked.connect(lambda _, n=name: self.chosen.emit(n))
            self.group.addButton(tab)
            row.addWidget(tab)
        self.tabs[CAN].setChecked(True)
        row.addStretch()
        self.drive = label("muted", wrap=False)
        self.theme = button("", quiet=True)
        self.theme.setToolTip("Follow Windows, always light or always dark")
        row.addWidget(self.drive)
        row.addWidget(self.theme)
