"""The list as a table model: headings, things that can go, and the caches that are only shown."""
from dataclasses import dataclass

from PyQt6.QtCore import QAbstractTableModel, QModelIndex, Qt

from .. import ages, sizes
from . import texts

ITEM = Qt.ItemDataRole.UserRole
THING, WHY, CHANGED, SIZE = range(4)
HEADERS = ("What", "Why it can go", "Changed", "Size")
SORTS = {THING: "name", CHANGED: "age", SIZE: "size"}


@dataclass(frozen=True)
class Heading:
    key: str
    title: str
    note: str
    size: int


@dataclass(frozen=True)
class CacheLine:
    cache: object
    size: int

    @property
    def key(self):
        return "cache|" + self.cache.title


def lines(items, caches=()):
    out = []
    for safe, title, note in ((True, texts.SAFE_HEADING, texts.SAFE_NOTE), (False, texts.CHECK_HEADING, texts.CHECK_NOTE)):
        part = [item for item in items if item.safe == safe]
        if part:
            out.append(Heading(title, title, note, sum(item.size for item in part)))
            out += part
    if caches:
        out.append(Heading("caches", texts.CACHES_HEADING, texts.CACHES_NOTE, sum(line.size for line in caches)))
        out += caches
    return out


class ListModel(QAbstractTableModel):
    def __init__(self, session, clock, parent=None):
        super().__init__(parent)
        self.session, self.clock, self.lines = session, clock, []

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
        if not isinstance(line, CacheLine) and index.column() == THING:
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
        if isinstance(line, CacheLine):
            values = (line.cache.title, line.cache.command, "", sizes.show(line.size))
            if role == Qt.ItemDataRole.DisplayRole:
                return values[column]
            if role == Qt.ItemDataRole.AccessibleTextRole:
                return f"{line.cache.title}, {sizes.show(line.size)}, not cleaned by Dustpan, command {line.cache.command}"
            return None
        if role == Qt.ItemDataRole.CheckStateRole and column == THING:
            return Qt.CheckState.Checked if line.key in self.session.picked else Qt.CheckState.Unchecked
        if role == Qt.ItemDataRole.DisplayRole:
            return (line.title, texts.REASONS[line.rule.key], ages.ago(self.clock() - line.changed),
                    sizes.show(line.size))[column]
        if role == Qt.ItemDataRole.ToolTipRole:
            return "\n".join([texts.REASONS[line.rule.key], "", *(find.path for find in line.finds[:8])])
        if role == Qt.ItemDataRole.AccessibleTextRole:
            state = "picked" if line.key in self.session.picked else "not picked"
            return (f"{line.title}, {line.kind_name}, {sizes.show(line.size)}, "
                    f"changed {ages.ago(self.clock() - line.changed)}, {texts.REASONS[line.rule.key]}, {state}")
        return None

    def setData(self, index, value, role=Qt.ItemDataRole.EditRole):
        line = self.lines[index.row()]
        if role != Qt.ItemDataRole.CheckStateRole or isinstance(line, (Heading, CacheLine)):
            return False
        if (value == Qt.CheckState.Checked) != (line.key in self.session.picked):
            self.session.toggle(line.key)
            self.repaint_checks()
        return True

    def repaint_checks(self):
        if self.lines:
            self.dataChanged.emit(self.index(0, 0), self.index(len(self.lines) - 1, SIZE), [Qt.ItemDataRole.CheckStateRole])

    def sort(self, column, order=Qt.SortOrder.AscendingOrder):
        if column in SORTS:
            self.session.order = SORTS[column]
            # Biggest, oldest and A to Z are what a first click should give.
            self.session.backwards = (order == Qt.SortOrder.AscendingOrder) if column == SIZE else (order == Qt.SortOrder.DescendingOrder)
            self.show(lines(self.session.visible(), [l for l in self.lines if isinstance(l, CacheLine)]))
