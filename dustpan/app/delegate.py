"""Paints the two-line rows of the list."""
from PyQt5.QtCore import QEvent, QRect, Qt
from PyQt5.QtWidgets import QApplication, QStyle, QStyledItemDelegate, QStyleOptionViewItem

from . import theme
from .model import ITEM, THING, Heading

ROW = 48
BOX = 16


def box_rect(cell):
    return QRect(cell.left() + 10, cell.center().y() - BOX // 2 + 1, BOX, BOX)


def draw_box(painter, rect, checked):
    option = QStyleOptionViewItem()
    option.rect = rect
    option.state = QStyle.State_Enabled | (QStyle.State_On if checked else QStyle.State_Off)
    QApplication.style().drawPrimitive(QStyle.PE_IndicatorViewItemCheck, option, painter)


def elided(painter, rect, text, mode=Qt.ElideRight, align=Qt.AlignLeft):
    painter.drawText(rect, int(align | Qt.AlignVCenter), painter.fontMetrics().elidedText(text, mode, rect.width()))


class RowDelegate(QStyledItemDelegate):
    """The first cell of a row on two lines, the rest as the table draws them."""

    def paint(self, painter, option, index):
        line, cell = index.data(ITEM), option.rect
        if isinstance(line, Heading) or index.column() != THING:
            super().paint(painter, option, index)
            return
        painter.save()
        fill = theme.CHOSEN if option.state & QStyle.State_Selected else theme.SHEET
        painter.fillRect(cell, theme.color(fill))
        draw_box(painter, box_rect(cell), index.data(Qt.CheckStateRole) == Qt.Checked)
        upper = QRect(cell.left() + 36, cell.top() + 6, cell.width() - 44, 19)
        lower = QRect(upper.left(), upper.bottom() + 1, upper.width(), 17)
        painter.setFont(theme.font(13, bold=True))
        painter.setPen(theme.color(theme.INK))
        elided(painter, upper, index.data(Qt.DisplayRole))
        painter.setFont(theme.font(12))
        painter.setPen(theme.color(theme.MUTED))
        elided(painter, lower, line.where, Qt.ElideMiddle)
        painter.setPen(theme.color(theme.LINE))
        painter.drawLine(cell.bottomLeft(), cell.bottomRight())
        painter.restore()

    def editorEvent(self, event, model, option, index):
        """A click on the box picks; a click elsewhere only chooses the row."""
        if (index.column() == THING and event.type() == QEvent.MouseButtonRelease and event.button() == Qt.LeftButton
                and box_rect(option.rect).adjusted(-8, -10, 8, 10).contains(event.pos())):
            checked = index.data(Qt.CheckStateRole) == Qt.Checked
            return model.setData(index, Qt.Unchecked if checked else Qt.Checked, Qt.CheckStateRole)
        return False
