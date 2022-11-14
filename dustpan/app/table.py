"""The table itself: its columns and what the keys do in it."""
from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtWidgets import QAbstractItemView, QHeaderView, QTableView

from .delegate import HEADING, ROW, RowDelegate
from .model import CHANGED, ITEM, SIZE, THING, WHY, CacheLine, Heading


class ListView(QTableView):
    opened = pyqtSignal()           # Enter or double click: show the details
    pick_safe = pyqtSignal()

    def __init__(self, model, parent=None):
        super().__init__(parent)
        self.setModel(model)
        self.setItemDelegate(RowDelegate(self))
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
        header.setHighlightSections(False)
        header.setSectionResizeMode(THING, QHeaderView.ResizeMode.Stretch)
        for column, width in ((WHY, 248), (CHANGED, 92), (SIZE, 84)):
            header.setSectionResizeMode(column, QHeaderView.ResizeMode.Fixed)
            self.setColumnWidth(column, width)
        header.setSortIndicator(SIZE, Qt.SortOrder.DescendingOrder)
        header.setSortIndicatorShown(True)
        header.setSectionsClickable(True)
        header.sortIndicatorChanged.connect(model.sort)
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

    def resizeEvent(self, event):
        super().resizeEvent(event)
        # On a narrow window the reason gives way before the name does.
        self.setColumnWidth(WHY, max(180, min(264, self.viewport().width() - 176 - 260)))

    def current_line(self):
        index = self.currentIndex()
        return index.data(ITEM) if index.isValid() else None

    def choose_first(self):
        for row, line in enumerate(self.model().lines):
            if not isinstance(line, Heading):
                self.setCurrentIndex(self.model().index(row, THING))
                return

    def toggle_current(self):
        line = self.current_line()
        if line is None or isinstance(line, (Heading, CacheLine)):
            return
        index = self.model().index(self.currentIndex().row(), THING)
        checked = index.data(Qt.ItemDataRole.CheckStateRole) == Qt.CheckState.Checked
        self.model().setData(index, Qt.CheckState.Unchecked if checked else Qt.CheckState.Checked, Qt.ItemDataRole.CheckStateRole)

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
