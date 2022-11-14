"""The program's icon, painted: four layers of a core."""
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
        for height, name in ((6, "rust"), (3, "venv"), (3, "npm"), (2, "cache")):
            painter.fillRect(QRectF(4 * unit, at * unit, 8 * unit, height * unit), theme.color(theme.LAYERS[name]))
            at += height
        painter.end()
        icon.addPixmap(pixmap)
    return icon
