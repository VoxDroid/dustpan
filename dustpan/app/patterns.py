"""Rock patterns, drawn in ink on pigment, one for each kind of thing."""
from functools import lru_cache

from PyQt6.QtCore import QPointF, QRectF, Qt
from PyQt6.QtGui import QBrush, QColor, QPainter, QPen, QPixmap, QTransform

from . import theme


def _chevrons(p):
    for y in range(-6, 24, 6):
        p.drawPolyline(QPointF(-1, y + 4), QPointF(6, y), QPointF(13, y + 4))


def _bricks(p):
    for a, b in (((0, .5), (18, .5)), ((0, 7.5), (18, 7.5)), ((4.5, 0), (4.5, 7)), ((13.5, 7), (13.5, 14))):
        p.drawLine(QPointF(*a), QPointF(*b))


def _dashes(p):
    for x, y in ((1, 2), (11, 6), (3, 10)):
        p.drawLine(QPointF(x, y + .5), QPointF(x + 7, y + .5))


def _pebbles(p):
    for x, y, r in ((4, 4, 2.4), (13, 9, 3), (5, 14, 1.7)):
        p.drawEllipse(QPointF(x, y), r, r)


def _sand(p):
    for x, y in ((1, 1), (6, 4), (11, 2), (3, 8), (9, 9), (14, 6), (1, 13), (7, 14), (12, 12)):
        p.fillRect(QRectF(x, y, 1.3, 1.3), p.pen().color())


def _crosses(p):
    for x, y in ((4, 4), (13, 12)):
        p.drawLine(QPointF(x - 2.5, y), QPointF(x + 2.5, y))
        p.drawLine(QPointF(x, y - 2.5), QPointF(x, y + 2.5))


def _slant(p):
    for i in range(-15, 30, 5):
        p.drawLine(QPointF(i, 16), QPointF(i + 16, 0))


def _upright(p):
    for i in range(0, 16, 4):
        p.drawLine(QPointF(i + .5, 0), QPointF(i + .5, 16))


def _level(p):
    for i in range(0, 12, 3):
        p.drawLine(QPointF(0, i + .5), QPointF(12, i + .5))


def _dots(p):
    for y in range(1, 12, 4):
        for x in range(1 if y % 8 == 1 else 3, 12, 4):
            p.fillRect(QRectF(x, y, 1.1, 1.1), p.pen().color())


def _teeth(p):
    for x, y in ((3, 4), (11, 10)):
        p.drawPolygon(QPointF(x, y + 3), QPointF(x + 3, y - 2), QPointF(x + 6, y + 3))


def _boxes(p):
    for x, y in ((2, 2), (10, 9)):
        p.drawRect(QRectF(x + .5, y + .5, 5, 4))


def _waves(p):
    for y in (3, 9):
        p.drawPolyline(*[QPointF(x, y + (1.5 if x % 8 == 4 else 0)) for x in range(0, 17, 4)])


def _gaps(p):
    for x, y in ((2, 3), (11, 12)):
        p.drawLine(QPointF(x, y), QPointF(x + 3, y + 3))


def _frames(p):
    """Sprocket holes, as along a strip of film."""
    p.drawLine(QPointF(0, .5), QPointF(14, .5))
    p.drawRect(QRectF(2.5, 3.5, 4, 3))
    p.drawRect(QRectF(9.5, 3.5, 4, 3))


TILES = {
    "rust": (_chevrons, 12, 6), "npm": (_bricks, 18, 14), "venv": (_dashes, 18, 12), "cache": (_pebbles, 18, 18),
    "temp": (_sand, 16, 16), "game": (_crosses, 18, 16), "cmake": (_slant, 15, 16), "dotnet": (_upright, 16, 16),
    "next": (_level, 12, 12), "pyc": (_dots, 12, 12), "dump": (_teeth, 18, 14), "setup": (_boxes, 16, 14),
    "video": (_frames, 14, 10), "picture": (_crosses, 18, 16), "audio": (_waves, 16, 12),
    "document": (_dashes, 18, 12), "vm": (_upright, 16, 16), "program": (_bricks, 18, 14), "system": (_slant, 15, 16),
    "appdata": (_pebbles, 18, 18), "code": (_dots, 12, 12), "other": (_gaps, 18, 18), "unseen": (_level, 12, 12),
}


@lru_cache(maxsize=256)
def _tile(kind, ink, scale):
    draw, width, height = TILES[kind]
    pixmap = QPixmap(round(width * scale), round(height * scale))
    pixmap.fill(Qt.GlobalColor.transparent)
    painter = QPainter(pixmap)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    painter.scale(pixmap.width() / width, pixmap.height() / height)
    painter.setPen(QPen(QColor.fromString(ink), .9))
    draw(painter)
    painter.end()
    return pixmap


def paint(painter, shape, kind, colors, scale):
    """Fill a path with the pigment of its kind and then with its pattern."""
    painter.fillPath(shape, theme.color(colors.pigments[kind]))
    if kind in TILES:
        brush = QBrush(_tile(kind, colors.hatch, scale))
        brush.setTransform(QTransform.fromScale(1 / scale, 1 / scale))
        painter.fillPath(shape, brush)
