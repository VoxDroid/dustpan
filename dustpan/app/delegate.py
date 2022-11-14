"""Paints the two-line rows of the list."""
from PyQt6.QtCore import QEvent, QRect, QSize, Qt
from PyQt6.QtGui import QPainter, QPainterPath, QPen
from PyQt6.QtWidgets import QStyle, QStyledItemDelegate

from .. import sizes
from . import theme
from .model import ITEM, SIZE, THING, WHY, CacheLine, Heading

ROW, HEADING = 48, 34
BOX = 16


def box_rect(cell):
    return QRect(cell.left() + 10, cell.center().y() - BOX // 2 + 1, BOX, BOX)


def draw_box(painter, rect, checked):
    painter.setRenderHint(QPainter.RenderHint.Antialiasing)
    painter.setPen(QPen(theme.color(theme.ACCENT if checked else "#9aa09a"), 1.4))
    painter.setBrush(theme.color(theme.ACCENT if checked else theme.SHEET))
    painter.drawRoundedRect(rect.adjusted(0, 0, -1, -1), 3, 3)
    if checked:
        tick = QPainterPath()
        tick.moveTo(rect.left() + 3.5, rect.top() + 8)
        tick.lineTo(rect.left() + 6.5, rect.top() + 11)
        tick.lineTo(rect.left() + 12, rect.top() + 4.5)
        painter.setPen(QPen(theme.color(theme.SHEET), 2))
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
        painter.fillRect(cell, theme.color(theme.WINDOW))
        painter.setFont(theme.font(13, bold=True))
        painter.setPen(theme.color(theme.INK))
        left = cell.adjusted(10, 2, -10, 0)
        elided(painter, left, line.title)
        width = painter.fontMetrics().horizontalAdvance(line.title)
        painter.setFont(theme.font(12))
        painter.setPen(theme.color(theme.MUTED))
        size = sizes.show(line.size)
        elided(painter, left, size, align=Qt.AlignmentFlag.AlignRight)
        elided(painter, left.adjusted(width + 12, 0, -painter.fontMetrics().horizontalAdvance(size) - 12, 0), line.note)
        painter.setPen(theme.color(theme.LINE))
        painter.drawLine(cell.bottomLeft(), cell.bottomRight())

    def _row(self, painter, option, index, line, cell, column):
        selected = option.state & QStyle.StateFlag.State_Selected
        cache = isinstance(line, CacheLine)
        picked = not cache and index.sibling(index.row(), THING).data(Qt.ItemDataRole.CheckStateRole) == Qt.CheckState.Checked
        fill = theme.CHOSEN if selected else theme.PICKED if picked else theme.SHEET
        painter.fillRect(cell, theme.color(fill))
        upper = QRect(cell.left() + 8, cell.top() + 6, cell.width() - 16, 19)
        lower = QRect(upper.left(), upper.bottom() + 1, upper.width(), 17)
        text = index.data(Qt.ItemDataRole.DisplayRole)
        if column == THING:
            if not cache:
                draw_box(painter, box_rect(cell), index.data(Qt.ItemDataRole.CheckStateRole) == Qt.CheckState.Checked)
            upper.setLeft(cell.left() + 36)
            lower.setLeft(cell.left() + 36)
            painter.setFont(theme.font(13, bold=True))
            painter.setPen(theme.color(theme.INK))
            elided(painter, upper, text)
            painter.setFont(theme.font(12))
            painter.setPen(theme.color(theme.MUTED))
            elided(painter, lower, "Its own tool empties it" if cache else line.where, Qt.TextElideMode.ElideMiddle)
        elif column == WHY:
            painter.setFont(theme.font(13))
            painter.setPen(theme.color(theme.INK))
            elided(painter, upper, "Command" if cache else line.kind_name)
            painter.setFont(theme.font(12))
            painter.setPen(theme.color(theme.MUTED))
            elided(painter, lower, text)
        else:
            painter.setFont(theme.font(14 if column == SIZE else 12, bold=column == SIZE and not cache))
            painter.setPen(theme.color(theme.INK if column == SIZE and not cache else theme.MUTED))
            elided(painter, cell.adjusted(8, 0, -12 if column == SIZE else -4, 0), text,
                   align=Qt.AlignmentFlag.AlignRight if column == SIZE else Qt.AlignmentFlag.AlignLeft)
        painter.setPen(theme.color(theme.LINE))
        painter.drawLine(cell.bottomLeft(), cell.bottomRight())
        if selected and option.widget is not None and option.widget.hasFocus():
            painter.setPen(theme.color(theme.ACCENT))
            painter.drawLine(cell.topLeft(), cell.topRight())
            painter.drawLine(cell.bottomLeft(), cell.bottomRight())
            if column == THING:
                painter.fillRect(cell.left(), cell.top(), 3, cell.height(), theme.color(theme.ACCENT))

    def editorEvent(self, event, model, option, index):
        """A click on the box picks; a click elsewhere only chooses the row."""
        if (index.column() == THING and event.type() == QEvent.Type.MouseButtonRelease and event.button() == Qt.MouseButton.LeftButton
                and box_rect(option.rect).adjusted(-8, -10, 8, 10).contains(event.position().toPoint())):
            checked = index.data(Qt.ItemDataRole.CheckStateRole) == Qt.CheckState.Checked
            return model.setData(index, Qt.CheckState.Unchecked if checked else Qt.CheckState.Checked, Qt.ItemDataRole.CheckStateRole)
        return False
