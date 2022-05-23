"""The page shown when there is no list: a heading, and some plain words."""
from PyQt5.QtCore import Qt
from PyQt5.QtWidgets import QHBoxLayout, QLabel, QVBoxLayout, QWidget


class Notice(QWidget):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.head, self.body = QLabel(), QLabel()
        self.head.setObjectName("heading")
        self.body.setObjectName("muted")
        column = QVBoxLayout()
        column.setSpacing(10)
        column.addStretch(2)
        for label in (self.head, self.body):
            label.setWordWrap(True)
            label.setFixedWidth(440)
            label.setTextInteractionFlags(Qt.TextSelectableByMouse)
            column.addWidget(label)
        column.addStretch(3)
        row = QHBoxLayout(self)
        row.addStretch()
        row.addLayout(column)
        row.addStretch()

    def show_text(self, head, body):
        self.head.setText(head)
        self.body.setText(body)
