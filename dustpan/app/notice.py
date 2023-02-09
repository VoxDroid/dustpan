"""What stands where the list would be when there is none: a headline, plain words, at most one button."""
from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtWidgets import QHBoxLayout, QVBoxLayout, QWidget

from .sample import DriveSample
from .widgets import button, label, restyle


class Notice(QWidget):
    acted = pyqtSignal()

    def __init__(self, theme, parent=None):
        super().__init__(parent)
        self.sample = DriveSample(theme)
        self.head, self.body = label("headline"), label("muted")
        self.button = button("", main=True)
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
        row.addWidget(self.sample)
        row.addSpacing(48)
        row.addLayout(column)
        row.addStretch(3)

    def show_text(self, head, body, action="", main=True):
        self.head.setText(head)
        self.body.setText(body)
        self.button.setText(action)
        self.button.setVisible(bool(action))
        restyle(self.button, main=main)
