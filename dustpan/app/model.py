"""The lines of the list as a table model."""
from PyQt6.QtCore import QAbstractTableModel, QModelIndex, Qt

from .. import sizes
from . import texts
from .listing import Heading

ITEM = Qt.ItemDataRole.UserRole
THING, WHY, CHANGED, SIZE = range(4)
HEADERS = ("What", "Why it can go", "Changed", "Size")


class ListModel(QAbstractTableModel):
    def __init__(self, session, parent=None):
        super().__init__(parent)
        self.session, self.lines = session, []

    def show(self, new):
        """Put new lines in place; the current row and its selection follow their thing."""
        self.layoutAboutToBeChanged.emit()
        old = self.persistentIndexList()
        keys = [self.lines[i.row()].key for i in old]
        self.lines = new
        rows = {line.key: row for row, line in enumerate(new)}
        self.changePersistentIndexList(
            old, [self.index(rows[key], i.column()) if key in rows else QModelIndex() for i, key in zip(old, keys)])
        self.layoutChanged.emit()

    def rowCount(self, parent=QModelIndex()):
        return 0 if parent.isValid() else len(self.lines)

    def columnCount(self, parent=QModelIndex()):
        return 0 if parent.isValid() else len(HEADERS)

    def headerData(self, section, orientation, role=Qt.ItemDataRole.DisplayRole):
        if orientation == Qt.Orientation.Horizontal and role == Qt.ItemDataRole.DisplayRole:
            return HEADERS[section]
        if orientation == Qt.Orientation.Horizontal and role == Qt.ItemDataRole.TextAlignmentRole:
            return int((Qt.AlignmentFlag.AlignRight if section == SIZE else Qt.AlignmentFlag.AlignLeft) | Qt.AlignmentFlag.AlignVCenter)
        return None

    def flags(self, index):
        line = self.lines[index.row()]
        if isinstance(line, Heading):
            return Qt.ItemFlag.NoItemFlags
        out = Qt.ItemFlag.ItemIsEnabled | Qt.ItemFlag.ItemIsSelectable
        if line.pick and index.column() == THING:
            out |= Qt.ItemFlag.ItemIsUserCheckable
        return out

    def data(self, index, role=Qt.ItemDataRole.DisplayRole):
        if not index.isValid():
            return None
        line, column = self.lines[index.row()], index.column()
        if role == ITEM:
            return line
        if isinstance(line, Heading):
            if role in (Qt.ItemDataRole.DisplayRole, Qt.ItemDataRole.AccessibleTextRole):
                return f"{line.title}, {line.note}, {sizes.show(line.size)}" if column == THING else None
            return None
        if line.cache:
            values = (line.title, line.sub, "", sizes.show(line.size))
            if role == Qt.ItemDataRole.DisplayRole:
                return values[column]
            if role == Qt.ItemDataRole.AccessibleTextRole:
                return f"{line.title}, {sizes.show(line.size)}, not cleaned by Dustpan, command {line.cache.command}"
            return None
        if role == Qt.ItemDataRole.CheckStateRole and column == THING:
            return Qt.CheckState.Checked if line.key in self.session.picked else Qt.CheckState.Unchecked
        if role == Qt.ItemDataRole.DisplayRole:
            return (line.title, texts.REASONS[line.item.rule.key], line.age, sizes.show(line.size))[column]
        if role == Qt.ItemDataRole.ToolTipRole:
            return "\n".join([texts.REASONS[line.item.rule.key], "", *(find.path for find in line.item.finds[:8])])
        if role == Qt.ItemDataRole.AccessibleTextRole:
            state = "picked" if line.key in self.session.picked else "not picked"
            return (f"{line.title}, {line.item.kind_name}, {sizes.show(line.size)}, "
                    f"changed {line.age}, {texts.REASONS[line.item.rule.key]}, {state}")
        return None

    def setData(self, index, value, role=Qt.ItemDataRole.EditRole):
        line = self.lines[index.row()]
        if role != Qt.ItemDataRole.CheckStateRole or isinstance(line, Heading) or not line.pick:
            return False
        if (value == Qt.CheckState.Checked) != (line.key in self.session.picked):
            self.session.toggle(line.key)
            self.repaint_checks()
        return True

    def repaint_checks(self):
        if self.lines:
            self.dataChanged.emit(self.index(0, 0), self.index(len(self.lines) - 1, SIZE), [Qt.ItemDataRole.CheckStateRole])
