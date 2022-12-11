"""The column at the left: every thing in the list as a layer, as thick as it is big."""
from bisect import bisect_right
from math import sin
from zlib import crc32

from PyQt6.QtCore import QPointF, QRectF, Qt, pyqtSignal
from PyQt6.QtGui import QPainter, QPainterPath, QPen, QPixmap
from PyQt6.QtWidgets import QToolTip, QWidget

from .. import sizes
from . import patterns, theme
from .model import CacheLine, Heading

TOP, FOOT, GAP = 16, 16, 7
LEFT = 50           # room for the scale
THIN = 1.6          # layers thinner than this are drawn together


def nice_step(total_gb, most=8):
    """1, 2 or 5 times a power of ten, so that the scale has a handful of marks."""
    step = 1.0
    while total_gb / step > most:
        step *= 10
    for part in (.1, .2, .5):
        if total_gb / (step * part) <= most:
            return step * part
    return step


class Core(QWidget):
    wanted = pyqtSignal(str)        # the key of the layer that was clicked

    def __init__(self, theme_, parent=None):
        super().__init__(parent)
        self.theme = theme_
        self.setFixedWidth(130)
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

    def _drawn(self):
        if self._picture is None:
            scale = self.devicePixelRatioF()
            self._picture = QPixmap(round(self.width() * scale), round(self.height() * scale))
            self._picture.setDevicePixelRatio(scale)
            self._picture.fill(Qt.GlobalColor.transparent)
            painter = QPainter(self._picture)
            painter.setRenderHint(QPainter.RenderHint.Antialiasing)
            if self.items:
                c, left, wide = self.theme.colors, LEFT, 64
                self._column(painter, c, scale, left, wide)
                self._scale(painter, c, left)
                for item, top, bottom in self.layers():
                    if item.key in self.picked:
                        painter.fillRect(QRectF(left + wide + 1, top + .5, 6, max(2.0, bottom - top - 1)),
                                         theme.color(c.tape))
            painter.end()
        return self._picture

    def _contact(self, seed, y, left, wide, room):
        """The uneven line where two layers meet."""
        amplitude = min(1.3, room / 6)
        points = []
        for step in range(17):
            x = left + wide * step / 16
            wave = sin(x * .07 + seed % 97) * .75 + sin(x * .19 + seed % 31) * .45
            points.append(QPointF(x, y + (wave * amplitude if 0 < step < 16 else 0)))
        return points

    def _column(self, painter, c, scale, left, wide):
        layers = self.layers()
        runs = []               # [layer] or [top, bottom] of thin ones taken together
        for item, top, bottom in layers:
            if bottom - top >= THIN:
                runs.append((item, top, bottom))
            elif runs and runs[-1][0] is None and top - runs[-1][2] < 1:
                runs[-1] = (None, runs[-1][1], bottom)
            else:
                runs.append((None, top, bottom))
        ink = theme.color(c.ink)
        for item, top, bottom in runs:
            if item is None:
                shape = QPainterPath()
                shape.addRect(QRectF(left, top, wide, max(bottom - top, 1)))
                patterns.paint(painter, shape, "temp", c, scale)
                continue
            height = bottom - top
            seed = crc32(item.key.encode())
            upper = self._contact(seed, top, left, wide, min(height, 24))
            lower = self._contact(crc32(b"below" + item.key.encode()), bottom, left, wide, min(height, 24))
            shape = QPainterPath(upper[0])
            for point in upper[1:]:
                shape.lineTo(point)
            for point in reversed(lower):
                shape.lineTo(point)
            shape.closeSubpath()
            patterns.paint(painter, shape, item.kind, c, scale)
            painter.setPen(QPen(ink, 1.0 if height > 4 else .6))
            painter.drawPath(shape)
        painter.setPen(QPen(ink, 1.6))
        # One frame for each section.
        start = layers[0][1]
        for (_, _, bottom), after in zip(layers, layers[1:] + [None]):
            if after is None or after[1] - bottom > GAP - 1:
                painter.drawRect(QRectF(left, start, wide, max(bottom - start, 1)))
                start = after[1] if after else 0

    def _scale(self, painter, c, left):
        """Marks in GB, counted from the top through all sections."""
        layers = self.layers()
        total = sum(item.size for item, _, _ in layers)
        step = nice_step(total / 2**30)
        painter.setFont(theme.font(12, 75))
        painter.setPen(theme.color(c.mid))
        at, done, mark = 0, 0, 0.0
        while at < len(layers) and step > 0:
            item, top, bottom = layers[at]
            size = item.size
            while mark * 2**30 <= done + size and mark * 2**30 <= total:
                part = (mark * 2**30 - done) / size if size else 0
                y = top + (bottom - top) * part
                painter.fillRect(QRectF(left - 12, y, 5, 1), theme.color(c.mid))
                text = "0 GB" if not mark else f"{mark:g}"
                painter.drawText(QRectF(0, y - 8, left - 15, 16),
                                 int(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter), text)
                mark = round(mark + step, 6)
            done += size
            at += 1

    def paintEvent(self, event):
        painter = QPainter(self)
        painter.drawPixmap(0, 0, self._drawn())
        layers = self.layers()
        shown = [self._index[key] for key in self.shown if key in self._index]
        if shown:
            top, bottom = layers[min(shown)][1], layers[max(shown)][2]
            painter.setRenderHint(QPainter.RenderHint.Antialiasing)
            painter.setPen(QPen(theme.color(self.theme.colors.ink), 2))
            painter.drawRoundedRect(QRectF(LEFT - 5, top - 2, 74, max(bottom - top, 6) + 4), 3, 3)

    def mousePressEvent(self, event):
        item = self.at(event.position().y())
        if item and event.button() == Qt.MouseButton.LeftButton:
            self.wanted.emit(item.key)

    def mouseMoveEvent(self, event):
        item = self.at(event.position().y())
        if item:
            QToolTip.showText(event.globalPosition().toPoint(), f"{item.title}\n{item.kind_name}, {sizes.show(item.size)}", self)
