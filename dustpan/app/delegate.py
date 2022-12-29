"""Paints the two-line rows of the list."""
from PyQt6.QtCore import QRect, QRectF, QSize, Qt
from PyQt6.QtGui import QFont, QPainter, QPainterPath, QPen
from PyQt6.QtWidgets import QStyle, QStyledItemDelegate

from .. import sizes
from . import theme
from .listing import Heading
from .model import LINE

ROW, HEADING = 54, 44
BOX = 16
TEXT_LEFT = 42
STEP = 17               # the height of the second line


def box_rect(cell):
    return QRect(cell.left() + 14, cell.center().y() - BOX // 2 + 1, BOX, BOX)


def elided(painter, rect, text, mode=Qt.TextElideMode.ElideRight, align=Qt.AlignmentFlag.AlignLeft):
    painter.drawText(rect, int(align | Qt.AlignmentFlag.AlignVCenter), painter.fontMetrics().elidedText(text, mode, rect.width()))


class RowDelegate(QStyledItemDelegate):
    def __init__(self, picked, parent=None):
        super().__init__(parent)
        self.picked = picked

    def sizeHint(self, option, index):
        return QSize(100, HEADING if isinstance(index.data(LINE), Heading) else ROW)

    def paint(self, painter, option, index):
        painter.save()
        line, cell = index.data(LINE), option.rect
        if isinstance(line, Heading):
            self._heading(painter, cell, line)
        else:
            self._row(painter, option, line, cell)
        painter.restore()

    def _heading(self, painter, cell, line):
        # The view spans this cell over the whole row.
        painter.fillRect(cell, theme.color(theme.LIGHT.paper))
        painter.setFont(theme.font(16, weight=QFont.Weight.DemiBold))
        painter.setPen(theme.color(theme.LIGHT.ink))
        left = cell.adjusted(TEXT_LEFT, 12, -16, 0)
        elided(painter, left, line.title)
        width = painter.fontMetrics().horizontalAdvance(line.title)
        size = sizes.show(line.size)
        painter.setFont(theme.font(16))
        elided(painter, left, size, align=Qt.AlignmentFlag.AlignRight)
        room = painter.fontMetrics().horizontalAdvance(size) + 14
        painter.setFont(theme.font(13))
        painter.setPen(theme.color(theme.LIGHT.mid))
        elided(painter, left.adjusted(width + 14, 1, -room, 0), line.note)
        painter.setPen(theme.color(theme.LIGHT.line))
        painter.drawLine(cell.bottomLeft(), cell.bottomRight())

    def _row(self, painter, option, line, cell):
        selected = option.state & QStyle.StateFlag.State_Selected
        cache = bool(line.cache)
        picked = bool(line.pick) and line.pick in self.picked()
        fill = theme.LIGHT.line if selected else theme.LIGHT.wash if picked else theme.LIGHT.sheet
        painter.fillRect(cell, theme.color(fill))
        upper = QRect(cell.left() + TEXT_LEFT, cell.top() + 8, cell.width() - TEXT_LEFT, 21)
        lower = QRect(upper.left(), cell.top() + 30, upper.width(), STEP)
        if line.pick:
            self._box(painter, theme.LIGHT, box_rect(cell), picked)
        painter.setFont(theme.font(20))
        painter.setPen(theme.color(theme.LIGHT.mid if cache else theme.LIGHT.ink))
        elided(painter, QRect(cell.right() - 104, cell.top(), 92, cell.height()), sizes.show(line.size),
               align=Qt.AlignmentFlag.AlignRight)
        upper.setRight(cell.right() - 116)
        lower.setRight(cell.right() - 116)
        if line.age:
            painter.setFont(theme.font(13))
            painter.setPen(theme.color(theme.LIGHT.mid))
            elided(painter, QRect(cell.right() - 208, cell.top(), 92, cell.height()), line.age,
                   align=Qt.AlignmentFlag.AlignRight)
            upper.setRight(cell.right() - 220)
            lower.setRight(cell.right() - 220)
        painter.setFont(theme.font(16, weight=QFont.Weight.DemiBold))
        painter.setPen(theme.color(theme.LIGHT.ink))
        elided(painter, upper, line.title)
        painter.setFont(theme.font(13))
        painter.setPen(theme.color(theme.LIGHT.mid))
        elided(painter, lower, line.sub, Qt.TextElideMode.ElideMiddle)
        painter.setPen(theme.color(theme.LIGHT.line))
        painter.drawLine(cell.bottomLeft(), cell.bottomRight())
        if selected and option.widget is not None and option.widget.hasFocus():
            painter.setPen(theme.color(theme.LIGHT.tape))
            painter.drawLine(cell.topLeft(), cell.topRight())
            painter.drawLine(cell.bottomLeft(), cell.bottomRight())
            painter.fillRect(cell.left(), cell.top(), 3, cell.height(), theme.color(theme.LIGHT.tape))

    def _box(self, painter, c, box, picked):
        painter.fillRect(box, theme.color(c.tape if picked else c.sheet))
        painter.setPen(QPen(theme.color(c.tape if picked else c.edge), 1))
        painter.drawRect(box.adjusted(0, 0, -1, -1))
        if picked:
            tick = QPainterPath()
            r = QRectF(box)
            tick.moveTo(r.left() + 3.5, r.top() + 8)
            tick.lineTo(r.left() + 6.5, r.top() + 11)
            tick.lineTo(r.left() + 12.5, r.top() + 4.5)
            painter.setRenderHint(QPainter.RenderHint.Antialiasing)
            painter.setPen(QPen(theme.color(theme.TAPE_INK), 2))
            painter.drawPath(tick)
            painter.setRenderHint(QPainter.RenderHint.Antialiasing, False)
