"""The column at the left: every thing in the list as a layer, as thick as it is big."""
from bisect import bisect_right

from PyQt6.QtCore import QRectF, Qt, pyqtSignal
from PyQt6.QtGui import QPainter, QPen, QPixmap
from PyQt6.QtWidgets import QToolTip, QWidget

from .. import sizes
from . import theme
from .model import CacheLine, Heading

TOP, FOOT, GAP = 4, 22, 3


class Core(QWidget):
    wanted = pyqtSignal(str)        # the key of the layer that was clicked

    def __init__(self, theme_, parent=None):
        super().__init__(parent)
        self.theme = theme_
        self.setFixedWidth(52)
        self.setAccessibleName("Overview of the list by size")
        self.setAccessibleDescription("Each layer is one thing, as thick as it is big. Click to scroll there.")
        self.setMouseTracking(True)
        self.items, self.shown, self.picked = [], set(), set()
        # Thousands of layers are worked out and drawn once; scrolling only moves the frame.
        self._layers = self._picture = None

    def set_lines(self, lines):
        self.items = [line for line in lines if not isinstance(line, (Heading, CacheLine))]
        self._forget()

    def set_picked(self, keys):
        if keys != self.picked:
            self.picked = set(keys)
            self._picture = None
            self.update()

    def set_shown(self, keys):
        """Which things the list shows right now."""
        if keys != self.shown:
            self.shown = keys
            self.update()

    def _forget(self):
        self._layers = self._picture = None
        self.update()

    def resizeEvent(self, event):
        self._forget()

    def layers(self):
        """[(item, top, bottom)], true to size, safe ones apart from those to look at first."""
        if self._layers is None:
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
            self._layers = out
            self._tops = [top for _, top, _ in out]
            self._index = {item.key: number for number, (item, _, _) in enumerate(out)}
        return self._layers

    def at(self, y):
        """The item at this height; a layer too thin to hit is found by its neighbourhood."""
        layers = self.layers()
        if not layers:
            return None
        return layers[max(bisect_right(self._tops, y) - 1, 0)][0]

    def _column(self):
        if self._picture is None:
            scale = self.devicePixelRatioF()
            self._picture = QPixmap(round(self.width() * scale), round(self.height() * scale))
            self._picture.setDevicePixelRatio(scale)
            self._picture.fill(Qt.GlobalColor.transparent)
            painter = QPainter(self._picture)
            left, width = 10, self.width() - 20
            drawn = 0.0
            for item, top, bottom in self.layers():
                # Of layers thinner than a pixel one stands for those that share it.
                if bottom - top < 1 and bottom < drawn + 1:
                    continue
                drawn = bottom
                painter.fillRect(QRectF(left, top, width, max(bottom - top, 1)), theme.color(theme.LAYERS[item.kind]))
                if bottom - top > 3:
                    painter.fillRect(QRectF(left, bottom - 1, width, 1), theme.color(self.theme.colors.sheet))
                if item.key in self.picked:
                    painter.fillRect(QRectF(left + width + 5, top, 4, max(bottom - top - 1, 2)),
                                     theme.color(self.theme.colors.tape))
            if self.items:
                painter.setFont(theme.font(11))
                painter.setPen(theme.color(self.theme.colors.mid))
                painter.drawText(0, self.height() - FOOT + 6, self.width(), 14, Qt.AlignmentFlag.AlignHCenter,
                                 sizes.show(sum(item.size for item in self.items)))
            painter.end()
        return self._picture

    def paintEvent(self, event):
        painter = QPainter(self)
        painter.drawPixmap(0, 0, self._column())
        layers = self.layers()
        shown = [self._index[key] for key in self.shown if key in self._index]
        if shown:
            top, bottom = layers[min(shown)][1], layers[max(shown)][2]
            painter.setRenderHint(QPainter.RenderHint.Antialiasing)
            painter.setPen(QPen(theme.color(self.theme.colors.ink), 2))
            painter.drawRoundedRect(QRectF(6, top - 2, self.width() - 12, max(bottom - top, 6) + 4), 3, 3)

    def mousePressEvent(self, event):
        item = self.at(event.position().y())
        if item and event.button() == Qt.MouseButton.LeftButton:
            self.wanted.emit(item.key)

    def mouseMoveEvent(self, event):
        item = self.at(event.position().y())
        if item:
            QToolTip.showText(event.globalPosition().toPoint(), f"{item.title}\n{item.kind_name}, {sizes.show(item.size)}", self)
