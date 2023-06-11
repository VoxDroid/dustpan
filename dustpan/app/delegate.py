"""Paints one row: the pick box, the name, what and where, age and size."""
from PyQt6.QtCore import QRect, QRectF, QSize, Qt
from PyQt6.QtGui import QFont, QPainter, QPainterPath, QPen, QTextLayout, QTextOption
from PyQt6.QtWidgets import QStyle, QStyledItemDelegate

from .. import sizes
from . import theme
from .listing import Heading
from .model import LINE

ROW, HEADING = 54, 44
BOX = 16
TEXT_LEFT = 42
MOST, STEP = 3, 17      # lines of a reason, and their height
LEFT, RIGHT = Qt.AlignmentFlag.AlignLeft, Qt.AlignmentFlag.AlignRight


def box_rect(row):
    return QRect(row.left() + 14, row.center().y() - BOX // 2 + 1, BOX, BOX)


def draw_text(painter, rect, text, align=LEFT, mode=Qt.TextElideMode.ElideRight):
    painter.drawText(rect, int(align | Qt.AlignmentFlag.AlignVCenter),
                     painter.fontMetrics().elidedText(text, mode, rect.width()))


def wrapped(text, font, width):
    """`text` in at most three lines that fit `width`; the painter cuts what is left over."""
    text = text.replace("\\", "\\\u200b")          # a long path may break after a backslash
    layout = QTextLayout(text, font)
    option = QTextOption()
    option.setWrapMode(QTextOption.WrapMode.WrapAtWordBoundaryOrAnywhere)
    layout.setTextOption(option)
    layout.beginLayout()
    starts = []
    while len(starts) < MOST:
        line = layout.createLine()
        if not line.isValid():
            break
        line.setLineWidth(width)
        starts.append(line.textStart())
    layout.endLayout()
    units = text.encode("utf-16-le")            # Qt counts in these
    return [units[2 * a:2 * b if b else None].decode("utf-16-le", "replace")
            for a, b in zip(starts, starts[1:] + [None])]


def reason_lines(view, text):
    """A failed line's reason, broken to fit beside its size as if the scroll bar were there.

    Rows get their height before it appears; the breaks must be the same after.
    """
    row_width = view.width() - 2 * view.frameWidth() - view.verticalScrollBar().sizeHint().width()
    return wrapped(text, theme.font(13, 87), row_width - 12 - 104 - TEXT_LEFT)


class RowDelegate(QStyledItemDelegate):
    def __init__(self, theme_, picked, parent=None):
        super().__init__(parent)
        self.theme, self.picked = theme_, picked

    def sizeHint(self, option, index):
        line = index.data(LINE)
        if isinstance(line, Heading):
            return QSize(100, HEADING)
        if not line.failed:
            return QSize(100, ROW)
        more = len(reason_lines(self.parent(), line.sub)) - 1
        return QSize(100, ROW + more * STEP)

    def paint(self, painter, option, index):
        painter.save()
        painter.setRenderHint(QPainter.RenderHint.Antialiasing, False)
        line, c, row = index.data(LINE), self.theme.colors, option.rect
        if isinstance(line, Heading):
            self._heading(painter, c, row, line)
        else:
            current = option.widget.currentIndex() == index
            over = bool(option.state & QStyle.StateFlag.State_MouseOver)
            self._row(painter, c, row, line, current, over, option.widget.hasFocus())
        painter.restore()

    def _heading(self, painter, c, row, line):
        base = row.adjusted(TEXT_LEFT, 12, -16, 0)
        painter.setFont(theme.font(17, 87, QFont.Weight.DemiBold))
        painter.setPen(theme.color(c.ink))
        draw_text(painter, base, line.title)
        used = painter.fontMetrics().horizontalAdvance(line.title) + 14
        size = sizes.show(line.size)
        painter.setFont(theme.font(17, 75))
        draw_text(painter, base, size, RIGHT)
        room = painter.fontMetrics().horizontalAdvance(size) + 14
        painter.setFont(theme.font(13, 87))
        painter.setPen(theme.color(c.mid))
        draw_text(painter, base.adjusted(used, 1, -room, 0), line.note)
        painter.fillRect(row.left(), row.bottom() - 1, row.width(), 2, theme.color(c.ink))

    def _row(self, painter, c, row, line, current, over, focused):
        if current or over:
            painter.fillRect(row, theme.color(c.sheet if current else c.wash))
        painter.fillRect(row.left(), row.bottom(), row.width(), 1, theme.color(c.line))
        picked = bool(line.pick) and line.pick in self.picked()
        if picked:
            painter.fillRect(row.left(), row.top() + 8, 5, row.height() - 17, theme.color(c.tape))
        if line.pick:
            self._box(painter, c, box_rect(row), picked)

        right = row.right() - 12
        painter.setFont(theme.font(22, 75))
        painter.setPen(theme.color(c.mid if line.cache or line.kind == "free" else c.ink))
        draw_text(painter, QRect(right - 92, row.top(), 92, row.height()), sizes.show(line.size), RIGHT)
        wide_enough = row.width() >= 440
        end = right - 104
        if line.age and wide_enough:
            painter.setFont(theme.font(13, 87))
            painter.setPen(theme.color(c.mid))
            draw_text(painter, QRect(end - 92, row.top(), 92, row.height()), line.age, RIGHT)
            end -= 104
        left = row.left() + TEXT_LEFT
        width = end - left
        painter.setFont(theme.font(17, 87, QFont.Weight.DemiBold))
        painter.setPen(theme.color(c.ink))
        single = not line.sub
        draw_text(painter, QRect(left, row.top() + (0 if single else 8), width, row.height() if single else 21),
                  line.title, mode=Qt.TextElideMode.ElideMiddle)
        painter.setFont(theme.font(13, 87))
        painter.setPen(theme.color(c.warn if line.failed else c.mid))
        if line.failed:
            for number, part in enumerate(reason_lines(self.parent(), line.sub)):
                draw_text(painter, QRect(left, row.top() + 30 + number * STEP, width, STEP), part)
        else:
            draw_text(painter, QRect(left, row.top() + 30, width, STEP), line.sub, mode=Qt.TextElideMode.ElideMiddle)
        if current and focused:
            painter.setPen(QPen(theme.color(c.ink), 2))
            painter.drawRect(row.adjusted(1, 1, -1, -2))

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
