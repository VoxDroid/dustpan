"""The pan at the bottom: what is picked, as layers lying side by side."""
from PyQt6.QtCore import QRectF, Qt
from PyQt6.QtGui import QPainter, QPainterPath, QPen
from PyQt6.QtWidgets import QHBoxLayout, QVBoxLayout, QWidget

from .. import sizes
from . import patterns, texts, theme
from .widgets import Elided, button, label


class Strip(QWidget):
    """The picked things lying in the pan, each as wide as it is big compared with all that was found."""

    def __init__(self, theme_, parent=None):
        super().__init__(parent)
        self.theme, self.items, self.total = theme_, [], 0
        self.setFixedHeight(14)
        self.setMinimumWidth(40)
        self.setAccessibleName("Share of what was found that is in the pan")
        theme_.changed.connect(self.update)

    def show_items(self, items, total):
        self.items, self.total = list(items), total
        self.setAccessibleDescription(f"{round(100 * sum(i.size for i in items) / total) if total else 0} percent")
        self.update()

    def paintEvent(self, event):
        painter = QPainter(self)
        c, at = self.theme.colors, 1.0
        room = self.width() - 2
        for item in self.items:
            wide = room * item.size / self.total if self.total else 0
            box = QRectF(at, 1, max(wide, 0), self.height() - 2)
            shape = QPainterPath()
            shape.addRect(box)
            patterns.paint(painter, shape, item.kind, self.theme.colors, self.devicePixelRatioF())
            if wide > 3:
                painter.fillRect(QRectF(at + wide - 1, 1, 1, box.height()), theme.color(c.pan))
            at += wide
        painter.setPen(QPen(theme.color(c.pan_mid), 1))
        painter.drawRect(QRectF(.5, .5, self.width() - 1, self.height() - 1))


class Pan(QWidget):
    def __init__(self, theme_, parent=None):
        super().__init__(parent)
        self.setObjectName("pan")
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground)
        self.setFixedHeight(76)
        self.setAccessibleName("The pan")
        self.total_label = label("big", wrap=False)
        self.names = Elided("panMuted", Qt.TextElideMode.ElideRight)
        self.strip = Strip(theme_)
        self.pick_safe = button(texts.PICK_SAFE)
        self.pick_safe.setToolTip("Put everything under Safe to clean in the pan, or take it out again (Ctrl+A)")
        self.empty = button(texts.PAN_CLEAR)
        self.review = button(texts.REVIEW, main=True)
        self.review.setToolTip("See what goes where before anything happens (Ctrl+Enter)")

        words = QVBoxLayout()
        words.setSpacing(5)
        head = QHBoxLayout()
        head.setSpacing(12)
        head.addWidget(self.total_label)
        head.addWidget(self.names, 1)
        words.addStretch()
        words.addLayout(head)
        words.addWidget(self.strip)
        words.addStretch()
        row = QHBoxLayout(self)
        row.setContentsMargins(22, 0, 20, 0)
        row.setSpacing(10)
        row.addLayout(words, 1)
        row.addSpacing(14)
        row.addWidget(self.pick_safe)
        row.addWidget(self.empty)
        row.addWidget(self.review)

    def show_picked(self, items, total, has_things, can_review):
        size = sum(item.size for item in items)
        if items:
            self.total_label.setText(f"{texts.number(len(items), 'thing')}, {sizes.show(size)}")
            titles = [item.title for item in items]
            # Two things of one project are told apart by their kind.
            names = [f"{item.title} ({item.kind_name})" if titles.count(item.title) > 1 else item.title for item in items]
            self.names.setText("in the pan:  " + ", ".join(names))
        else:
            self.total_label.setText("Nothing picked" if has_things else "The pan is empty")
            self.names.setText("Space puts the current line in the pan" if has_things else "")
        self.strip.show_items(items, total)
        self.strip.setVisible(has_things)
        self.pick_safe.setVisible(has_things and not items)
        self.empty.setVisible(bool(items))
        self.review.setVisible(has_things)
        self.review.setEnabled(bool(items) and can_review)
