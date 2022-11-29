"""The program's icon, painted: a core with its layers and a strip of marking tape."""
from PyQt6.QtCore import QRectF, Qt
from PyQt6.QtGui import QIcon, QPainter, QPixmap

from . import theme


def app_icon():
    icon = QIcon()
    for size in (16, 24, 32, 48, 256):
        pixmap = QPixmap(size, size)
        pixmap.fill(Qt.GlobalColor.transparent)
        painter = QPainter(pixmap)
        unit, at = size / 16, 1.0
        painter.fillRect(QRectF(3 * unit, 0, 10 * unit, 16 * unit), theme.color(theme.LIGHT.ink))
        for height, name in ((6, "rust"), (3, "venv"), (3, "npm"), (2, "cache")):
            painter.fillRect(QRectF(4 * unit, at * unit, 8 * unit, (height - .5) * unit),
                             theme.color(theme.LIGHT.pigments[name]))
            at += height
        painter.fillRect(QRectF(12 * unit, unit, 3 * unit, 6 * unit), theme.color(theme.LIGHT.tape))
        painter.end()
        icon.addPixmap(pixmap)
    return icon
