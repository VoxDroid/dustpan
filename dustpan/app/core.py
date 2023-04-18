"""The core sample: every line a layer, as thick as it is big, led by a ribbon to its row."""
from bisect import bisect_right
from dataclasses import dataclass
from math import sin
from zlib import crc32

from PyQt6.QtCore import QPoint, QPointF, QRectF, Qt, pyqtSignal
from PyQt6.QtGui import QPainter, QPainterPath, QPen, QPixmap
from PyQt6.QtWidgets import QToolTip, QWidget

from .. import sizes
from . import patterns, theme
from .listing import Heading
from .model import LINE

TOP, FOOT, GAP = 16, 16, 7
LEFT = 50           # room for the scale
THIN = 1.6          # layers thinner than this are drawn together


@dataclass(frozen=True)
class Layer:
    line: object
    top: float
    bottom: float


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

    def __init__(self, view, theme_, picked, parent=None):
        super().__init__(parent)
        self.view, self.theme, self.picked = view, theme_, picked
        self.setAccessibleName("Core sample: the list by size")
        self.setAccessibleDescription("Each layer is one line of the list, as thick as it is big. Click to go there.")
        self.setMouseTracking(True)
        self._layers, self._by_key, self._tops, self.hover = None, {}, [], ""
        self._picture = None        # the column and its scale: only the ribbons move while scrolling
        view.model().layoutChanged.connect(self.forget)
        view.verticalScrollBar().valueChanged.connect(self.update)
        view.verticalScrollBar().rangeChanged.connect(self.update)
        view.selectionModel().currentChanged.connect(lambda *_: self.update())
        theme_.changed.connect(self.forget)

    def forget(self, *_):
        self._layers = self._picture = None
        self.update()

    def resizeEvent(self, event):
        self.forget()

    @property
    def width_of_column(self):
        return max(52, min(112, int(self.width() * .34)))

    def layers(self):
        if self._layers is None:
            groups = [[]]
            for line in self.view.model().lines:
                if isinstance(line, Heading):
                    if groups[-1]:
                        groups.append([])
                elif line.layer:
                    groups[-1].append(line)
            groups = [group for group in groups if group]
            total = sum(line.size for group in groups for line in group)
            height = self.height() - TOP - FOOT - GAP * (len(groups) - 1 if groups else 0)
            out, at = [], float(TOP)
            for group in groups:
                for line in group:
                    thick = height * line.size / total if total else 0
                    out.append(Layer(line, at, at + thick))
                    at += thick
                at += GAP
            self._layers = out
            self._by_key = {layer.line.key: layer for layer in out}
            self._tops = [layer.top for layer in out]
        return self._layers

    def layer_at(self, y):
        layers = self.layers()
        if not layers:
            return None
        here = layers[max(bisect_right(self._tops, y) - 1, 0)]
        return here if here.top - 3 <= y <= here.bottom + 3 else None

    def shown_rows(self):
        """[(line, top, bottom)] of the rows of the list, in this widget's coordinates."""
        viewport, model = self.view.viewport(), self.view.model()
        offset = viewport.mapTo(self.parentWidget(), QPoint(0, 0)).y() - self.y()
        first = self.view.indexAt(QPoint(8, 1))
        row, out = first.row() if first.isValid() else 0, []
        while row < model.rowCount():
            rect = self.view.visualRect(model.index(row))
            if rect.top() >= viewport.height():
                break
            out.append((model.index(row).data(LINE), rect.top() + offset, rect.bottom() + 1 + offset))
            row += 1
        return out

    # painting

    def paintEvent(self, event):
        layers = self.layers()
        if not layers:
            return
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        c, scale = self.theme.colors, self.devicePixelRatioF()
        left, wide = LEFT, self.width_of_column
        right = left + wide
        current = self.view.current_line()
        current = current.key if current is not None else ""
        picked = self.picked()
        for line, top, bottom in self.shown_rows():
            layer = self._by_key.get(getattr(line, "key", ""))
            if layer:
                self._ribbon(painter, c, layer, right, top, bottom, line.key in (current, self.hover))
        painter.drawPixmap(0, 0, self._drawn(c, scale, left, wide))
        for layer in layers:
            if layer.line.pick in picked and layer.line.pick:
                painter.fillRect(QRectF(right + 1, layer.top + .5, 6, max(2.0, layer.bottom - layer.top - 1)),
                                 theme.color(c.tape))
        chosen = self._by_key.get(current)
        if chosen:
            painter.fillRect(QRectF(left - 7, chosen.top, 4, max(chosen.bottom - chosen.top, 3)), theme.color(c.ink))

    def _drawn(self, c, scale, left, wide):
        if self._picture is None or self._picture.devicePixelRatio() != scale:
            self._picture = QPixmap(round(self.width() * scale), round(self.height() * scale))
            self._picture.setDevicePixelRatio(scale)
            self._picture.fill(Qt.GlobalColor.transparent)
            painter = QPainter(self._picture)
            painter.setRenderHint(QPainter.RenderHint.Antialiasing)
            self._column(painter, c, scale, left, wide)
            self._scale(painter, c, left)
            painter.end()
        return self._picture

    def _ribbon(self, painter, c, layer, x0, top, bottom, strong):
        x1 = self.width()
        y0, y1 = layer.top, max(layer.bottom, layer.top + 1)
        mid = (x0 + x1) / 2
        shape = QPainterPath(QPointF(x0, y0))
        shape.cubicTo(QPointF(mid, y0), QPointF(mid - 14, top), QPointF(x1, top))
        shape.lineTo(x1, bottom)
        shape.cubicTo(QPointF(mid - 14, bottom), QPointF(mid, y1), QPointF(x0, y1))
        shape.closeSubpath()
        fill = c.pigments[layer.line.kind]
        alpha = (150 if strong else 80) if c.dark else (190 if strong else 100)
        painter.fillPath(shape, theme.color(fill, alpha))
        painter.setPen(QPen(theme.color(c.ink, 150) if strong else theme.color(c.line), 1 if strong else .7))
        painter.drawPath(shape)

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
        runs = []               # [layer] or (top, bottom) of thin ones taken together
        for layer in layers:
            if layer.bottom - layer.top >= THIN:
                runs.append(layer)
            elif runs and isinstance(runs[-1], tuple) and layer.top - runs[-1][1] < 1:
                runs[-1] = (runs[-1][0], layer.bottom)
            else:
                runs.append((layer.top, layer.bottom))
        ink = theme.color(c.ink)
        for run in runs:
            if isinstance(run, tuple):
                box = QRectF(left, run[0], wide, max(run[1] - run[0], 1))
                shape = QPainterPath()
                shape.addRect(box)
                patterns.paint(painter, shape, "temp", c, scale)
                continue
            height = run.bottom - run.top
            seed = crc32(run.line.key.encode())
            upper = self._contact(seed, run.top, left, wide, min(height, 24))
            lower = self._contact(crc32(b"below" + run.line.key.encode()), run.bottom, left, wide, min(height, 24))
            shape = QPainterPath(upper[0])
            for point in upper[1:]:
                shape.lineTo(point)
            for point in reversed(lower):
                shape.lineTo(point)
            shape.closeSubpath()
            patterns.paint(painter, shape, run.line.kind, c, scale)
            pen = QPen(ink, 1.0 if height > 4 else .6)
            if run.line.kind == "free":
                pen.setStyle(Qt.PenStyle.DashLine)
            painter.setPen(pen)
            painter.drawPath(shape)
        painter.setPen(QPen(ink, 1.6))
        # One frame for each section.
        start = layers[0]
        for before, after in zip(layers, layers[1:] + [None]):
            if after is None or after.top - before.bottom > GAP - 1:
                painter.drawRect(QRectF(left, start.top, wide, max(before.bottom - start.top, 1)))
                start = after

    def _scale(self, painter, c, left):
        """Marks in GB, counted from the top through all sections."""
        layers = self.layers()
        total = sum(layer.line.size for layer in layers)
        step = nice_step(total / 2**30)
        painter.setFont(theme.font(12, 75))
        painter.setPen(theme.color(c.mid))
        at, done, mark = 0, 0, 0.0
        while at < len(layers) and step > 0:
            layer = layers[at]
            size = layer.line.size
            while mark * 2**30 <= done + size and mark * 2**30 <= total:
                part = (mark * 2**30 - done) / size if size else 0
                y = layer.top + (layer.bottom - layer.top) * part
                painter.fillRect(QRectF(left - 12, y, 5, 1), theme.color(c.mid))
                text = "0 GB" if not mark else f"{mark:g}"
                painter.drawText(QRectF(0, y - 8, left - 15, 16),
                                 int(Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter), text)
                mark = round(mark + step, 6)
            done += size
            at += 1

    # the pointer

    def mousePressEvent(self, event):
        layer = self.layer_at(event.position().y())
        if layer and event.button() == Qt.MouseButton.LeftButton:
            self.wanted.emit(layer.line.key)

    def mouseMoveEvent(self, event):
        layer = self.layer_at(event.position().y())
        hover = layer.line.key if layer else ""
        if hover != self.hover:
            self.hover = hover
            self.update()
        if layer:
            QToolTip.showText(event.globalPosition().toPoint(),
                              f"{layer.line.title}\n{sizes.show(layer.line.size)}", self)

    def leaveEvent(self, event):
        self.hover = ""
        self.update()
