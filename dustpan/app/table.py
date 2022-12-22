"""The table itself: its columns and what the keys do in it."""
from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtWidgets import QAbstractItemView, QHeaderView, QTableView

from .delegate import HEADING, ROW, RowDelegate, box_rect
from .listing import Heading
from .model import CHANGED, ITEM, SIZE, THING, WHY


class ListView(QTableView):
    toggled = pyqtSignal(str)       # the pick key of a line
    opened = pyqtSignal()           # Enter or double click: show the details
    pick_safe = pyqtSignal()

    def __init__(self, model, picked, parent=None):
        super().__init__(parent)
        self.setModel(model)
        self.setItemDelegate(RowDelegate(picked, self))
        self.setAccessibleName("Things that can be cleaned")
        self.setSelectionBehavior(QAbstractItemView.SelectionBehavior.SelectRows)
        self.setSelectionMode(QAbstractItemView.SelectionMode.SingleSelection)
        self.setVerticalScrollMode(QAbstractItemView.ScrollMode.ScrollPerPixel)
        self.setEditTriggers(QAbstractItemView.EditTrigger.NoEditTriggers)
        self.setShowGrid(False)
        self.setTabKeyNavigation(False)
        self.setCornerButtonEnabled(False)
        self.verticalHeader().hide()
        self.verticalHeader().setMinimumSectionSize(HEADING)
        self.verticalHeader().setDefaultSectionSize(ROW)
        header = self.horizontalHeader()
        header.hide()
        header.setSectionResizeMode(THING, QHeaderView.ResizeMode.Stretch)
        for column in (WHY, CHANGED, SIZE):
            self.setColumnHidden(column, True)
        self.doubleClicked.connect(lambda index: self.opened.emit())
        model.layoutChanged.connect(self._headings)
        self._spanned = []

    def _headings(self, *_):
        for row in self._spanned:
            if row < self.model().rowCount():
                self.setSpan(row, 0, 1, 1)
                self.setRowHeight(row, ROW)
        self._spanned = [row for row, line in enumerate(self.model().lines) if isinstance(line, Heading)]
        for row in self._spanned:
            self.setSpan(row, 0, 1, self.model().columnCount())
            self.setRowHeight(row, HEADING)

    def current_line(self):
        index = self.currentIndex()
        return index.data(ITEM) if index.isValid() else None

    def choose(self, key, center=False):
        row = self.model().row_of(key)
        if row >= 0:
            index = self.model().index(row, THING)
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
        if line is None or isinstance(line, Heading) or not line.pick:
            return
        self.toggled.emit(line.pick)

    def keyPressEvent(self, event):
        key, ctrl = event.key(), event.modifiers() & Qt.KeyboardModifier.ControlModifier
        if key == Qt.Key.Key_Space:
            self.toggle_current()
        elif key in (Qt.Key.Key_Return, Qt.Key.Key_Enter) and not ctrl:
            self.opened.emit()
        elif key == Qt.Key.Key_A and ctrl:
            self.pick_safe.emit()
        else:
            super().keyPressEvent(event)

    def mouseReleaseEvent(self, event):
        index = self.indexAt(event.position().toPoint())
        line = index.data(ITEM) if index.isValid() else None
        if (event.button() == Qt.MouseButton.LeftButton and line is not None and not isinstance(line, Heading)
                and line.pick and box_rect(self.visualRect(index)).adjusted(-8, -10, 8, 10).contains(event.position().toPoint())):
            self.toggled.emit(line.pick)
        super().mouseReleaseEvent(event)
