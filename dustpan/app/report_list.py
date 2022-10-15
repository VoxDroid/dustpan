"""The list in the review step and in the result: what goes where, and what became of it."""
from dataclasses import dataclass

from PyQt5.QtCore import QAbstractListModel, QModelIndex, QRect, QSize, Qt
from PyQt5.QtWidgets import QAbstractItemView, QListView, QStyledItemDelegate

from .. import report, sizes
from . import texts, theme
from .delegate import elided


@dataclass(frozen=True)
class Entry:
    title: str
    sub: str = ""
    right: str = ""
    heading: bool = False
    failed: bool = False


def plan_entries(plan, base):
    out = []
    for items, title, note in ((plan.for_good, texts.FOR_GOOD, texts.FOR_GOOD_NOTE),
                               (plan.to_bin, texts.TO_BIN, texts.TO_BIN_NOTE)):
        if not items:
            continue
        out.append(Entry(title, note, sizes.show(sum(item.size for item in items)), heading=True))
        for item in sorted(items, key=lambda i: -i.size):
            where = item.where if item.count == 1 else f"{item.where}, for example {report.short(item.finds[0].path, base)}"
            out.append(Entry(f"{item.title}  ·  {item.kind_name}", where, sizes.show(item.size)))
    return out


def result_entries(outcomes, base):
    """What stayed comes first. Small things taken together are one line for those that went."""
    out = []
    stayed = [o for o in outcomes if not o.done]
    if stayed:
        out.append(Entry("Stayed", "", sizes.show(sum(o.find.measure.size for o in stayed)), heading=True))
        for o in stayed:
            out.append(Entry(report.short(o.find.path, base), texts.stayed(o.text),
                             sizes.show(o.find.measure.size), failed=True))
    for forever, title in ((True, "Deleted"), (False, "In the Recycle Bin")):
        went = [o for o in outcomes if o.done and o.forever == forever]
        if not went:
            continue
        out.append(Entry(title, "", sizes.show(sum(o.find.measure.size for o in went)), heading=True))
        seen = set()
        for o in went:
            if o.item.count > 1:
                if o.item.key not in seen:
                    seen.add(o.item.key)
                    mine = [w for w in went if w.item.key == o.item.key]
                    out.append(Entry(o.item.title, f"{len(mine):,} of {o.item.count:,} went",
                                     sizes.show(sum(w.find.measure.size for w in mine))))
                continue
            out.append(Entry(o.item.title, report.short(o.find.path, base), sizes.show(o.find.measure.size)))
    return out


class _Model(QAbstractListModel):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.entries = []

    def show(self, entries):
        self.beginResetModel()
        self.entries = list(entries)
        self.endResetModel()

    def rowCount(self, parent=QModelIndex()):
        return 0 if parent.isValid() else len(self.entries)

    def data(self, index, role=Qt.DisplayRole):
        entry = self.entries[index.row()]
        if role == Qt.UserRole:
            return entry
        if role in (Qt.DisplayRole, Qt.AccessibleTextRole):
            return ", ".join(part for part in (entry.title, entry.sub, entry.right) if part)
        if role == Qt.ToolTipRole:
            return f"{entry.title}\n{entry.sub}" if entry.failed else entry.sub or entry.title
        return None


class _Delegate(QStyledItemDelegate):
    def sizeHint(self, option, index):
        entry = index.data(Qt.UserRole)
        return QSize(100, 36 if entry.heading else 46 if entry.sub else 32)

    def paint(self, painter, option, index):
        entry, cell = index.data(Qt.UserRole), option.rect
        painter.save()
        fill = theme.WINDOW if entry.heading else theme.SHEET
        if option.widget.hasFocus() and option.widget.currentIndex() == index:
            fill = theme.CHOSEN
        painter.fillRect(cell, theme.color(fill))
        painter.setFont(theme.font(13, bold=True))
        painter.setPen(theme.color(theme.INK))
        elided(painter, cell.adjusted(12, 0, -12, 0), entry.right, align=Qt.AlignRight)
        width = cell.width() - 36 - painter.fontMetrics().horizontalAdvance(entry.right)
        if entry.heading:
            elided(painter, QRect(cell.left() + 12, cell.top(), width, cell.height()), entry.title)
            used = painter.fontMetrics().horizontalAdvance(entry.title) + 12
            painter.setFont(theme.font(12))
            painter.setPen(theme.color(theme.MUTED))
            elided(painter, QRect(cell.left() + 12 + used, cell.top(), width - used, cell.height()), entry.sub)
        else:
            painter.setFont(theme.font(13))
            top = cell.top() + (5 if entry.sub else 0)
            elided(painter, QRect(cell.left() + 12, top, width, 19 if entry.sub else cell.height()), entry.title, Qt.ElideMiddle)
            if entry.sub:
                painter.setFont(theme.font(12))
                painter.setPen(theme.color(theme.WARN if entry.failed else theme.MUTED))
                elided(painter, QRect(cell.left() + 12, top + 19, width, 17), entry.sub,
                       Qt.ElideRight if entry.failed else Qt.ElideMiddle)
        painter.setPen(theme.color(theme.LINE))
        painter.drawLine(cell.bottomLeft(), cell.bottomRight())
        painter.restore()


class ReportList(QListView):
    def __init__(self, name, parent=None):
        super().__init__(parent)
        self.setModel(_Model(self))
        self.setItemDelegate(_Delegate(self))
        self.setAccessibleName(name)
        self.setSelectionMode(QAbstractItemView.NoSelection)
        self.setVerticalScrollMode(QAbstractItemView.ScrollPerPixel)
        self.setHorizontalScrollBarPolicy(Qt.ScrollBarAlwaysOff)

    def content_height(self):
        return sum(self.sizeHintForRow(row) for row in range(self.model().rowCount())) + 2

    def show_entries(self, entries):
        self.model().show(entries)
        self.setCurrentIndex(self.model().index(0))
