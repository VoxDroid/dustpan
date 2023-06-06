"""The list: smooth, thousands of rows, everything by keyboard."""
from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtGui import QKeySequence
from PyQt6.QtWidgets import QAbstractItemView, QApplication, QListView

from .delegate import RowDelegate, box_rect
from .listing import Heading
from .model import LINE


class StrataList(QListView):
    toggled = pyqtSignal(str)       # the pick key of a line
    opened = pyqtSignal(object)     # Enter or double click on a line
    pick_safe = pyqtSignal()
    up = pyqtSignal()               # Backspace

    def __init__(self, model, theme, picked, name, parent=None):
        super().__init__(parent)
        self.setModel(model)
        self.setItemDelegate(RowDelegate(theme, picked, self))
        self.setAccessibleName(name)
        self.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.setVerticalScrollMode(QAbstractItemView.ScrollMode.ScrollPerPixel)
        self.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.setMouseTracking(True)
        self.setResizeMode(QListView.ResizeMode.Adjust)     # a failed line's height depends on the width
        self.verticalScrollBar().setSingleStep(18)
        self.doubleClicked.connect(lambda index: self.opened.emit(index.data(LINE)))

    def current_line(self):
        index = self.currentIndex()
        return index.data(LINE) if index.isValid() else None

    def choose(self, key, center=False):
        row = self.model().row_of(key)
        if row >= 0:
            index = self.model().index(row)
            self.setCurrentIndex(index)
            self.scrollTo(index, QAbstractItemView.ScrollHint.PositionAtCenter if center
                          else QAbstractItemView.ScrollHint.EnsureVisible)
        return row >= 0

    def choose_first(self):
        for line in self.model().lines:
            if not isinstance(line, Heading):
                self.choose(line.key)
                self.scrollToTop()
                return

    def toggle_current(self):
        line = self.current_line()
        if line is not None and not isinstance(line, Heading) and line.pick:
            self.toggled.emit(line.pick)

    def copy_failed(self):
        """The path and the whole reason of a line that did not go."""
        line = self.current_line()
        if getattr(line, "failed", False):
            QApplication.clipboard().setText(f"{line.key}\n{line.sub}")

    def keyPressEvent(self, event):
        key = event.key()
        ctrl = event.modifiers() & Qt.KeyboardModifier.ControlModifier
        if event.matches(QKeySequence.StandardKey.Copy) and getattr(self.current_line(), "failed", False):
            self.copy_failed()
        elif key == Qt.Key.Key_Space:
            self.toggle_current()
        elif key in (Qt.Key.Key_Return, Qt.Key.Key_Enter) and not ctrl:
            if self.current_line() is not None:
                self.opened.emit(self.current_line())
        elif key == Qt.Key.Key_A and ctrl:
            self.pick_safe.emit()
        elif key == Qt.Key.Key_Backspace:
            self.up.emit()
        elif key in (Qt.Key.Key_Home, Qt.Key.Key_End):
            lines = [line for line in self.model().lines if not isinstance(line, Heading)]
            if lines:
                self.choose(lines[0 if key == Qt.Key.Key_Home else -1].key)
                if key == Qt.Key.Key_Home:
                    self.scrollToTop()
        else:
            super().keyPressEvent(event)

    def mouseReleaseEvent(self, event):
        index = self.indexAt(event.position().toPoint())
        line = index.data(LINE) if index.isValid() else None
        if (event.button() == Qt.MouseButton.LeftButton and line is not None and not isinstance(line, Heading)
                and line.pick and box_rect(self.visualRect(index)).adjusted(-14, -18, 10, 18).contains(event.position().toPoint())):
            self.toggled.emit(line.pick)
        super().mouseReleaseEvent(event)

    def mouseDoubleClickEvent(self, event):
        index = self.indexAt(event.position().toPoint())
        if index.isValid() and event.position().x() > 40:      # not a second click on the box
            super().mouseDoubleClickEvent(event)
