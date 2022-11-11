"""The page shown when there is no list: a heading, some plain words and at most one button."""
from PyQt5.QtCore import Qt, pyqtSignal
from PyQt5.QtWidgets import QHBoxLayout, QLabel, QVBoxLayout, QWidget

from .widgets import primary


class Notice(QWidget):
    acted = pyqtSignal()

    def __init__(self, parent=None):
        super().__init__(parent)
        self.head, self.body = QLabel(), QLabel()
        self.head.setObjectName("heading")
        self.body.setObjectName("muted")
        self.button = primary("")
        self.button.clicked.connect(self.acted)
        column = QVBoxLayout()
        column.setSpacing(10)
        column.addStretch(2)
        for label in (self.head, self.body):
            label.setWordWrap(True)
            label.setFixedWidth(440)
            label.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
            column.addWidget(label)
        column.addSpacing(6)
        column.addWidget(self.button, 0, Qt.AlignmentFlag.AlignLeft)
        column.addStretch(3)
        row = QHBoxLayout(self)
        row.addStretch()
        row.addLayout(column)
        row.addStretch()

    def show_text(self, head, body, button="", main=True):
        self.head.setText(head)
        self.body.setText(body)
        self.button.setText(button)
        self.button.setVisible(bool(button))
        self.button.setProperty("primary", main)
        self.button.style().unpolish(self.button)
        self.button.style().polish(self.button)
