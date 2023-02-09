"""The drive as a core that has not been looked into: how much is used, how much is free."""
from PyQt6.QtCore import QRectF, Qt
from PyQt6.QtGui import QPainter, QPainterPath, QPen
from PyQt6.QtWidgets import QWidget

from .. import sizes
from . import patterns, theme


class DriveSample(QWidget):
    def __init__(self, theme_, parent=None):
        super().__init__(parent)
        self.theme, self.root, self.total, self.free = theme_, "", 0, 0
        self.setFixedWidth(196)
        theme_.changed.connect(self.update)

    def show_drive(self, root, total, free):
        self.root, self.total, self.free = root[:2], total, free
        self.setAccessibleName(f"Drive {self.root}: {sizes.show(total - free)} used, {sizes.show(free)} free")
        self.update()

    def paintEvent(self, event):
        if not self.total:
            return
        painter = QPainter(self)
        painter.setRenderHint(QPainter.RenderHint.Antialiasing)
        c, height = self.theme.colors, min(self.height() - 64, 420)
        top = (self.height() - height) // 2
        used = height * (self.total - self.free) / self.total
        left, wide = 1, 72
        for kind, y, tall in (("free", top, height - used), ("other", top + height - used, used)):
            shape = QPainterPath()
            shape.addRect(QRectF(left, y, wide, tall))
            patterns.paint(painter, shape, kind, c, self.devicePixelRatioF())
            pen = QPen(theme.color(c.ink), 1.4)
            if kind == "free":
                pen.setStyle(Qt.PenStyle.DashLine)
            painter.setPen(pen)
            painter.drawPath(shape)
            painter.setPen(theme.color(c.mid))
            painter.drawLine(left + wide + 6, int(y + tall / 2), left + wide + 18, int(y + tall / 2))
            size = self.free if kind == "free" else self.total - self.free
            painter.setPen(theme.color(c.ink))
            painter.setFont(theme.font(20, 75))
            painter.drawText(left + wide + 24, int(y + tall / 2) + 1, sizes.show(size))
            painter.setPen(theme.color(c.mid))
            painter.setFont(theme.font(13, 87))
            painter.drawText(left + wide + 24, int(y + tall / 2) + 18, "free" if kind == "free" else "used")
        painter.setFont(theme.font(13, 87))
        painter.drawText(left, top - 10, f"Drive {self.root}, {sizes.show(self.total)}")
