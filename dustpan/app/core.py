"""The column at the left: every thing in the list as a layer, as thick as it is big."""
from PyQt5.QtCore import QRectF, Qt, pyqtSignal
from PyQt5.QtGui import QPainter, QPen
from PyQt5.QtWidgets import QWidget

from .. import sizes
from . import theme
from .model import CacheLine, Heading

TOP, FOOT, GAP = 4, 22, 3


class Core(QWidget):
    wanted = pyqtSignal(str)        # the key of the layer that was clicked

    def __init__(self, parent=None):
        super().__init__(parent)
        self.setFixedWidth(52)
        self.items, self.shown = [], set()

    def set_lines(self, lines):
        self.items = [line for line in lines if not isinstance(line, (Heading, CacheLine))]
        self.update()

    def set_shown(self, keys):
        """Which things the list shows right now."""
        if keys != self.shown:
            self.shown = keys
            self.update()

    def layers(self):
        """[(item, top, bottom)], true to size, safe ones apart from those to look at first."""
        total = sum(item.size for item in self.items)
        split = len({item.safe for item in self.items}) - 1
        height = self.height() - TOP - FOOT - GAP * max(split, 0)
        out, at, safe = [], float(TOP), None
        for item in self.items:
            if safe is not None and item.safe != safe:
                at += GAP
            safe = item.safe
            thick = height * item.size / total if total else 0
            out.append((item, at, at + thick))
            at += thick
        return out

    def at(self, y):
        """The item at this height; a layer too thin to hit is found by its neighbourhood."""
        found = None
        for item, top, _ in self.layers():
            if found is not None and top > y:
                break
            found = item
        return found

    def paintEvent(self, event):
        painter = QPainter(self)
        left, width = 10, self.width() - 20
        layers = self.layers()
        for item, top, bottom in layers:
            painter.fillRect(QRectF(left, top, width, max(bottom - top, 1)), theme.color(theme.LAYERS[item.kind]))
            if bottom - top > 3:
                painter.fillRect(QRectF(left, bottom - 1, width, 1), theme.color(theme.SHEET))
        if self.items:
            painter.setFont(theme.font(11))
            painter.setPen(theme.color(theme.MUTED))
            painter.drawText(0, self.height() - FOOT + 6, self.width(), 14, Qt.AlignHCenter,
                             sizes.show(sum(item.size for item in self.items)))
        shown = [(top, bottom) for item, top, bottom in layers if item.key in self.shown]
        if shown:
            top, bottom = shown[0][0], shown[-1][1]
            painter.setRenderHint(QPainter.Antialiasing)
            painter.setPen(QPen(theme.color(theme.INK), 2))
            painter.drawRoundedRect(QRectF(6, top - 2, self.width() - 12, max(bottom - top, 6) + 4), 3, 3)

    def mousePressEvent(self, event):
        item = self.at(event.pos().y())
        if item and event.button() == Qt.LeftButton:
            self.wanted.emit(item.key)
