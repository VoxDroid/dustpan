"""The lines of the list as a Qt model. Which things are picked is asked, not stored."""
from PyQt6.QtCore import QAbstractListModel, QModelIndex, Qt

from .listing import Heading, describe

LINE = Qt.ItemDataRole.UserRole


class ListModel(QAbstractListModel):
    def __init__(self, picked, parent=None):
        super().__init__(parent)
        self.picked, self.lines, self._rows = picked, [], {}

    def show(self, lines):
        """Put new lines in place; the current row follows its thing."""
        self.layoutAboutToBeChanged.emit()
        old = self.persistentIndexList()
        keys = [self.lines[index.row()].key for index in old]
        self.lines = list(lines)
        self._rows = {line.key: row for row, line in enumerate(self.lines)}
        self.changePersistentIndexList(
            old, [self.index(self._rows[key]) if key in self._rows else QModelIndex() for key in keys])
        self.layoutChanged.emit()

    def row_of(self, key):
        return self._rows.get(key, -1)

    def rowCount(self, parent=QModelIndex()):
        return 0 if parent.isValid() else len(self.lines)

    def flags(self, index):
        if isinstance(self.lines[index.row()], Heading):
            return Qt.ItemFlag.NoItemFlags
        return Qt.ItemFlag.ItemIsEnabled | Qt.ItemFlag.ItemIsSelectable

    def data(self, index, role=Qt.ItemDataRole.DisplayRole):
        if not index.isValid():
            return None
        line = self.lines[index.row()]
        if role == LINE:
            return line
        if role == Qt.ItemDataRole.DisplayRole:
            return line.title
        if role == Qt.ItemDataRole.ToolTipRole and getattr(line, "failed", False):
            return f"{line.key}\n{line.sub}"
        if role == Qt.ItemDataRole.AccessibleTextRole:
            return describe(line, self.picked())
        return None

    def picks_changed(self):
        if self.lines:
            self.dataChanged.emit(self.index(0), self.index(len(self.lines) - 1))
