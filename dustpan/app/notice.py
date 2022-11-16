"""The page shown when there is no list: a heading, some plain words and at most one button."""
from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtWidgets import QHBoxLayout, QVBoxLayout, QWidget

from .widgets import label, primary


class Notice(QWidget):
    acted = pyqtSignal()

    def __init__(self, parent=None):
        super().__init__(parent)
        self.head, self.body = label("headline"), label("muted")
        self.button = primary("")
        self.button.clicked.connect(self.acted)
        column = QVBoxLayout()
        column.setSpacing(10)
        column.addStretch(2)
        for widget in (self.head, self.body):
            widget.setFixedWidth(440)
            column.addWidget(widget)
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
