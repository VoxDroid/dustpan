"""The list in the review step and in the result: what goes where, and what became of it."""
from dataclasses import dataclass

from PyQt6.QtCore import QAbstractListModel, QModelIndex, QRect, QSize, Qt
from PyQt6.QtGui import QFont, QFontMetrics, QKeySequence, QTextLayout, QTextOption
from PyQt6.QtWidgets import QAbstractItemView, QApplication, QListView, QMenu, QStyledItemDelegate

from .. import report, sizes
from . import texts, theme

MOST, STEP = 3, 17      # lines of a reason, and their height


def elided(painter, rect, text, mode=Qt.TextElideMode.ElideRight, align=Qt.AlignmentFlag.AlignLeft):
    painter.drawText(rect, int(align | Qt.AlignmentFlag.AlignVCenter), painter.fontMetrics().elidedText(text, mode, rect.width()))


@dataclass(frozen=True)
class Entry:
    title: str
    sub: str = ""
    right: str = ""
    heading: bool = False
    failed: bool = False
    path: str = ""          # in full, for the clipboard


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
    for moved, title in ((True, texts.MOVED_HEADING), (False, "Stayed")):
        stayed = [o for o in outcomes if not o.done and o.moved == moved]
        if not stayed:
            continue
        out.append(Entry(title, "", sizes.show(sum(o.find.measure.size for o in stayed)), heading=True))
        for o in stayed:
            out.append(Entry(report.short(o.find.path, base), texts.stayed(o.text),
                             sizes.show(o.find.measure.size), failed=True, path=o.find.path))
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

    def data(self, index, role=Qt.ItemDataRole.DisplayRole):
        entry = self.entries[index.row()]
        if role == Qt.ItemDataRole.UserRole:
            return entry
        if role in (Qt.ItemDataRole.DisplayRole, Qt.ItemDataRole.AccessibleTextRole):
            return ", ".join(part for part in (entry.title, entry.sub, entry.right) if part)
        if role == Qt.ItemDataRole.ToolTipRole:
            return f"{entry.title}\n{entry.sub}" if entry.failed else entry.sub or entry.title
        return None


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


def text_width(entry, row_width):
    """What is left for the words beside the size."""
    return row_width - 36 - QFontMetrics(theme.font(13, weight=QFont.Weight.DemiBold)).horizontalAdvance(entry.right)


def reason_lines(view, entry):
    """A failed line's reason, broken as if the scroll bar were there.

    Rows get their height before it appears; the breaks must be the same after.
    """
    row_width = view.width() - 2 * view.frameWidth() - view.verticalScrollBar().sizeHint().width()
    return wrapped(entry.sub, theme.font(12), text_width(entry, row_width))


class _Delegate(QStyledItemDelegate):
    def sizeHint(self, option, index):
        entry = index.data(Qt.ItemDataRole.UserRole)
        if entry.failed:
            return QSize(100, 46 + (len(reason_lines(self.parent(), entry)) - 1) * STEP)
        return QSize(100, 36 if entry.heading else 46 if entry.sub else 32)

    def paint(self, painter, option, index):
        entry, cell = index.data(Qt.ItemDataRole.UserRole), option.rect
        painter.save()
        fill = theme.LIGHT.paper if entry.heading else theme.LIGHT.sheet
        if option.widget.hasFocus() and option.widget.currentIndex() == index:
            fill = theme.LIGHT.wash
        painter.fillRect(cell, theme.color(fill))
        painter.setFont(theme.font(13, weight=QFont.Weight.DemiBold))
        painter.setPen(theme.color(theme.LIGHT.ink))
        elided(painter, cell.adjusted(12, 0, -12, 0), entry.right, align=Qt.AlignmentFlag.AlignRight)
        width = text_width(entry, cell.width())
        if entry.heading:
            elided(painter, QRect(cell.left() + 12, cell.top(), width, cell.height()), entry.title)
            used = painter.fontMetrics().horizontalAdvance(entry.title) + 12
            painter.setFont(theme.font(12))
            painter.setPen(theme.color(theme.LIGHT.mid))
            elided(painter, QRect(cell.left() + 12 + used, cell.top(), width - used, cell.height()), entry.sub)
        else:
            painter.setFont(theme.font(13))
            top = cell.top() + (5 if entry.sub else 0)
            elided(painter, QRect(cell.left() + 12, top, width, 19 if entry.sub else cell.height()), entry.title, Qt.TextElideMode.ElideMiddle)
            if entry.sub:
                painter.setFont(theme.font(12))
                painter.setPen(theme.color(theme.LIGHT.warn if entry.failed else theme.LIGHT.mid))
                parts = reason_lines(self.parent(), entry) if entry.failed else [entry.sub]
                for number, part in enumerate(parts):
                    elided(painter, QRect(cell.left() + 12, top + 19 + number * STEP, width, STEP), part,
                           Qt.TextElideMode.ElideRight if entry.failed else Qt.TextElideMode.ElideMiddle)
        painter.setPen(theme.color(theme.LIGHT.line))
        painter.drawLine(cell.bottomLeft(), cell.bottomRight())
        painter.restore()


class ReportList(QListView):
    def __init__(self, name, parent=None):
        super().__init__(parent)
        self.setModel(_Model(self))
        self.setItemDelegate(_Delegate(self))
        self.setResizeMode(QListView.ResizeMode.Adjust)        # a failed line's height depends on the width
        self.setAccessibleName(name)
        self.setSelectionMode(QAbstractItemView.SelectionMode.NoSelection)
        self.setVerticalScrollMode(QAbstractItemView.ScrollMode.ScrollPerPixel)
        self.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.customContextMenuRequested.connect(self._menu)

    def _failed_entry(self):
        entry = self.currentIndex().data(Qt.ItemDataRole.UserRole) if self.currentIndex().isValid() else None
        return entry if entry and entry.failed else None

    def copy_failed(self):
        """The path and the whole reason of a line that did not go."""
        entry = self._failed_entry()
        if entry:
            QApplication.clipboard().setText(f"{entry.path}\n{entry.sub}")

    def _menu(self, point):
        self.setCurrentIndex(self.indexAt(point))
        if self._failed_entry():
            menu = QMenu(self)
            menu.addAction("Copy path", self.copy_failed)
            menu.exec(self.viewport().mapToGlobal(point))

    def keyPressEvent(self, event):
        if event.matches(QKeySequence.StandardKey.Copy):
            self.copy_failed()
        else:
            super().keyPressEvent(event)

    def content_height(self):
        return sum(self.sizeHintForRow(row) for row in range(self.model().rowCount())) + 2

    def show_entries(self, entries):
        self.model().show(entries)
        self.setCurrentIndex(self.model().index(0))
