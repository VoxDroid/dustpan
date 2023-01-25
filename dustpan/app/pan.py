"""The pan at the bottom: what is picked, as layers lying side by side."""
from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QCheckBox, QHBoxLayout, QWidget

from .. import sizes
from . import texts
from .widgets import Elided, button, label


class Pan(QWidget):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.setObjectName("pan")
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground)
        self.setFixedHeight(56)
        self.total_label = label("big", wrap=False)
        self.pick_safe = button(texts.PICK_SAFE)
        self.pick_safe.setToolTip("Put everything under Safe to clean in the pan, or take it out again (Ctrl+A)")
        self.review = button(texts.REVIEW, main=True)
        self.review.setToolTip("See what goes where before anything happens (Ctrl+Enter)")

        self.status = Elided("muted")
        self.small = QCheckBox()
        row = QHBoxLayout(self)
        row.setContentsMargins(22, 0, 20, 0)
        row.setSpacing(12)
        row.addWidget(self.status, 1)
        row.addWidget(self.small)
        row.addWidget(self.pick_safe)
        row.addSpacing(8)
        row.addWidget(self.total_label)
        row.addWidget(self.review)

    def show_picked(self, items, has_things, can_review):
        size = sum(item.size for item in items)
        if items:
            self.total_label.setText(f"{texts.number(len(items), 'thing')}, {sizes.show(size)}")
        else:
            self.total_label.setText("Nothing picked" if has_things else "The pan is empty")
        self.pick_safe.setVisible(has_things)
        self.review.setVisible(has_things)
        self.review.setEnabled(bool(items) and can_review)
