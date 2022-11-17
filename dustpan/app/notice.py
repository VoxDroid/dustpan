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
        column.setSpacing(14)
        column.addStretch(2)
        for widget in (self.head, self.body):
            widget.setFixedWidth(440)
            column.addWidget(widget)
        column.addSpacing(8)
        column.addWidget(self.button, 0, Qt.AlignmentFlag.AlignLeft)
        column.addStretch(3)
        row = QHBoxLayout(self)
        row.setContentsMargins(20, 0, 20, 0)
        row.addStretch(2)
        row.addLayout(column)
        row.addStretch(3)

    def show_text(self, head, body, button="", main=True):
        self.head.setText(head)
        self.body.setText(body)
        self.button.setText(button)
        self.button.setVisible(bool(button))
        self.button.setProperty("primary", main)
        self.button.style().unpolish(self.button)
        self.button.style().polish(self.button)
