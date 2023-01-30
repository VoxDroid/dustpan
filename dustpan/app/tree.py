"""The evidence as a small drawing: what lies around the thing and in it, the telling names marked."""
from PyQt6.QtCore import QRect, QSize, Qt
from PyQt6.QtGui import QFont, QFontMetrics, QPainter
from PyQt6.QtWidgets import QSizePolicy, QWidget

from . import theme

STEP, INDENT = 23, 17


class EvidenceTree(QWidget):
    def __init__(self, theme_, parent=None):
        super().__init__(parent)
        self.theme, self.lines = theme_, []
        self.setSizePolicy(QSizePolicy.Policy.Preferred, QSizePolicy.Policy.Fixed)
        theme_.changed.connect(self.update)

    def show_lines(self, lines):
        self.lines = list(lines)
        self.setToolTip("")
        self.setFixedHeight(self._layout(None, self.width()))
        self.update()

    def sizeHint(self):
        return QSize(200, self._layout(None, max(self.width(), 200)))

    def minimumSizeHint(self):
        return QSize(120, self._layout(None, max(self.width(), 120)))

    def resizeEvent(self, event):
        self.setFixedHeight(self._layout(None, self.width()))

    def paintEvent(self, event):
        painter = QPainter(self)
        self._layout(painter, self.width())

    def _layout(self, painter, width):
        """Place every line; draw it when there is a painter. Returns the height used."""
        c = self.theme.colors
        plain, strong, small = theme.font(14, 87), theme.font(14, 87, QFont.Weight.Bold), theme.font(13, 87)
        y = 0
        for line in self.lines:
            x = line.depth * INDENT
            metrics = QFontMetrics(strong if line.marked else plain)
            name = metrics.elidedText(line.name, Qt.TextElideMode.ElideMiddle, max(width - x, 30))
            used = x + metrics.horizontalAdvance(name)
            if painter:
                painter.setFont(strong if line.marked else plain)
                painter.setPen(theme.color(c.ink if line.marked or line.depth < 2 else c.mid))
                painter.drawText(QRect(x, y, width - x, STEP), int(Qt.AlignmentFlag.AlignVCenter), name)
                if line.note:
                    painter.setFont(small)
                    painter.setPen(theme.color(c.mid))
                    painter.drawText(QRect(used + 10, y + 1, width - used - 10, STEP), int(Qt.AlignmentFlag.AlignVCenter),
                                     line.note)
            y += STEP
        return y
