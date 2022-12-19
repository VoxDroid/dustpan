"""Paints the two-line rows of the list."""
from PyQt6.QtCore import QEvent, QRect, QSize, Qt
from PyQt6.QtGui import QFont, QPainter, QPainterPath, QPen
from PyQt6.QtWidgets import QStyle, QStyledItemDelegate

from .. import sizes
from . import theme
from .listing import Heading
from .model import ITEM, THING, WHY

ROW, HEADING = 48, 34
BOX = 16


def box_rect(cell):
    return QRect(cell.left() + 10, cell.center().y() - BOX // 2 + 1, BOX, BOX)


def draw_box(painter, rect, checked):
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    painter.setPen(QPen(theme.color(theme.LIGHT.tape if checked else "#9aa09a"), 1.4))
    painter.setBrush(theme.color(theme.LIGHT.tape if checked else theme.LIGHT.sheet))
    painter.drawRoundedRect(rect.adjusted(0, 0, -1, -1), 3, 3)
    if checked:
        tick = QPainterPath()
        tick.moveTo(rect.left() + 3.5, rect.top() + 8)
        tick.lineTo(rect.left() + 6.5, rect.top() + 11)
        tick.lineTo(rect.left() + 12, rect.top() + 4.5)
        painter.setPen(QPen(theme.color(theme.LIGHT.sheet), 2))
        painter.setBrush(Qt.BrushStyle.NoBrush)
        painter.drawPath(tick)
    painter.setRenderHint(QPainter.RenderHint.Antialiasing, False)


def elided(painter, rect, text, mode=Qt.TextElideMode.ElideRight, align=Qt.AlignmentFlag.AlignLeft):
    painter.drawText(rect, int(align | Qt.AlignmentFlag.AlignVCenter), painter.fontMetrics().elidedText(text, mode, rect.width()))


class RowDelegate(QStyledItemDelegate):
    def sizeHint(self, option, index):
        return QSize(100, HEADING if isinstance(index.data(ITEM), Heading) else ROW)

    def paint(self, painter, option, index):
        painter.save()
        line, cell, column = index.data(ITEM), option.rect, index.column()
        if isinstance(line, Heading):
            self._heading(painter, cell, line)
        else:
            self._row(painter, option, index, line, cell, column)
        painter.restore()

    def _heading(self, painter, cell, line):
        # The view spans this cell over the whole row.
        painter.fillRect(cell, theme.color(theme.LIGHT.paper))
        painter.setFont(theme.font(13, weight=QFont.Weight.DemiBold))
        painter.setPen(theme.color(theme.LIGHT.ink))
        left = cell.adjusted(10, 2, -10, 0)
        elided(painter, left, line.title)
        width = painter.fontMetrics().horizontalAdvance(line.title)
        painter.setFont(theme.font(12))
        painter.setPen(theme.color(theme.LIGHT.mid))
        size = sizes.show(line.size)
        elided(painter, left, size, align=Qt.AlignmentFlag.AlignRight)
        elided(painter, left.adjusted(width + 12, 0, -painter.fontMetrics().horizontalAdvance(size) - 12, 0), line.note)
        painter.setPen(theme.color(theme.LIGHT.line))
        painter.drawLine(cell.bottomLeft(), cell.bottomRight())

    def _row(self, painter, option, index, line, cell, column):
        selected = option.state & QStyle.StateFlag.State_Selected
        cache = bool(line.cache)
        picked = not cache and index.sibling(index.row(), THING).data(Qt.ItemDataRole.CheckStateRole) == Qt.CheckState.Checked
        fill = theme.LIGHT.line if selected else theme.LIGHT.wash if picked else theme.LIGHT.sheet
        painter.fillRect(cell, theme.color(fill))
        upper = QRect(cell.left() + 8, cell.top() + 6, cell.width() - 16, 19)
        lower = QRect(upper.left(), upper.bottom() + 1, upper.width(), 17)
        text = index.data(Qt.ItemDataRole.DisplayRole)
        if column == THING:
            if not cache:
                draw_box(painter, box_rect(cell), index.data(Qt.ItemDataRole.CheckStateRole) == Qt.CheckState.Checked)
            if line.age:
                painter.setFont(theme.font(12))
                painter.setPen(theme.color(theme.LIGHT.mid))
                elided(painter, QRect(cell.right() - 90, cell.top(), 82, cell.height()), line.age,
                       align=Qt.AlignmentFlag.AlignRight)
                upper.setRight(cell.right() - 100)
                lower.setRight(cell.right() - 100)
            upper.setLeft(cell.left() + 36)
            lower.setLeft(cell.left() + 36)
            painter.setFont(theme.font(13, weight=QFont.Weight.DemiBold))
            painter.setPen(theme.color(theme.LIGHT.ink))
            elided(painter, upper, text)
            painter.setFont(theme.font(12))
            painter.setPen(theme.color(theme.LIGHT.mid))
            elided(painter, lower, line.sub, Qt.TextElideMode.ElideMiddle)
        elif column == WHY:
            painter.setFont(theme.font(13))
            painter.setPen(theme.color(theme.LIGHT.ink))
            elided(painter, upper, "Command" if cache else line.item.kind_name)
            painter.setFont(theme.font(12))
            painter.setPen(theme.color(theme.LIGHT.mid))
            elided(painter, lower, text)
        else:
            painter.setFont(theme.font(14, weight=QFont.Weight.Normal if cache else QFont.Weight.DemiBold))
            painter.setPen(theme.color(theme.LIGHT.mid if cache else theme.LIGHT.ink))
            elided(painter, cell.adjusted(8, 0, -12, 0), text, align=Qt.AlignmentFlag.AlignRight)
        painter.setPen(theme.color(theme.LIGHT.line))
        painter.drawLine(cell.bottomLeft(), cell.bottomRight())
        if selected and option.widget is not None and option.widget.hasFocus():
            painter.setPen(theme.color(theme.LIGHT.tape))
            painter.drawLine(cell.topLeft(), cell.topRight())
            painter.drawLine(cell.bottomLeft(), cell.bottomRight())
            if column == THING:
                painter.fillRect(cell.left(), cell.top(), 3, cell.height(), theme.color(theme.LIGHT.tape))

    def editorEvent(self, event, model, option, index):
        """A click on the box picks; a click elsewhere only chooses the row."""
        if (index.column() == THING and event.type() == QEvent.Type.MouseButtonRelease and event.button() == Qt.MouseButton.LeftButton
                and box_rect(option.rect).adjusted(-8, -10, 8, 10).contains(event.position().toPoint())):
            checked = index.data(Qt.ItemDataRole.CheckStateRole) == Qt.CheckState.Checked
            return model.setData(index, Qt.CheckState.Unchecked if checked else Qt.CheckState.Checked, Qt.ItemDataRole.CheckStateRole)
        return False
