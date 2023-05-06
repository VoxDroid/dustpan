"""The panel at the right: what the current line is and how Dustpan knows."""
import os

from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QApplication, QFrame, QHBoxLayout, QScrollArea, QVBoxLayout, QWidget

from .. import ages, report, sizes
from . import evidence, texts
from .tree import EvidenceTree
from .widgets import button, label


def wrappable(path):
    return path.replace("\\", "\\\u200b")      # lets a long path wrap after a backslash


class Details(QFrame):
    def __init__(self, backend, theme, parent=None):
        super().__init__(parent)
        self.backend, self.path, self.copy_text = backend, "", ""
        self._shown = object()
        self.setObjectName("side")
        self.area = QScrollArea()
        self.area.setWidgetResizable(True)
        self.area.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.area.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self.area.setAccessibleName("Details of the current line")
        body = QWidget()
        body.setObjectName("sheet")
        box = QVBoxLayout(body)
        box.setContentsMargins(22, 20, 18, 16)
        box.setSpacing(5)
        self.title, self.meta, self.where = label("title"), label("muted"), label("muted")
        self.knows = label("section")
        self.tree = EvidenceTree(theme)
        self.first_head, self.first = label("section"), label()
        self.second_head, self.second = label("section"), label()
        self.third_head, self.third = label("section"), label("rebuild")
        for widget in (self.title, self.meta, self.where, self.knows, self.tree, self.first_head, self.first,
                       self.second_head, self.second, self.third_head, self.third):
            box.addWidget(widget)
        row = QHBoxLayout()
        row.setContentsMargins(0, 18, 0, 0)
        self.open, self.copy = button("Open folder"), button("Copy path")
        self.open.clicked.connect(self._open)
        self.copy.clicked.connect(lambda: QApplication.clipboard().setText(self.copy_text))
        row.addWidget(self.open)
        row.addWidget(self.copy)
        row.addStretch()
        box.addLayout(row)
        box.addStretch()
        self.area.setWidget(body)
        outer = QVBoxLayout(self)
        outer.setContentsMargins(1, 0, 0, 0)
        outer.addWidget(self.area)
        self.show_line(None)

    def show_line(self, line, drive_total=0):
        shown = line and (line.key, line.size, line.title)
        if shown == self._shown:
            return
        self._shown = shown
        self.path = self.copy_text = ""
        self.tree.show_lines(())
        self.knows.setText("")
        if line is None:
            self._fill("No line chosen", "Choose a line to see what it is.", "", ())
        elif line.item:
            self._item(line.item)
        elif line.cache:
            self._cache(line)
        elif line.node:
            self._node(line, drive_total)
        else:
            self._fill(line.title, sizes.show(line.size), line.sub, ())
        self.knows.setVisible(bool(self.knows.text()))
        self.tree.setVisible(bool(self.tree.lines))
        self.open.setVisible(bool(self.path))
        self.open.setEnabled(not self.backend.demo)
        self.open.setToolTip("The made-up computer has no folders to open" if self.backend.demo else self.path)
        self.copy.setVisible(bool(self.copy_text))
        self.copy.setText("Copy command" if line is not None and line.cache else "Copy path")
        self.area.verticalScrollBar().setValue(0)

    def _fill(self, title, meta, where, parts):
        self.title.setText(wrappable(title))
        self.meta.setText(meta)
        self.where.setText(wrappable(where))
        self.where.setVisible(bool(where))
        labels = ((self.first_head, self.first), (self.second_head, self.second), (self.third_head, self.third))
        for number, (head, body) in enumerate(labels):
            name, text = parts[number] if number < len(parts) else ("", "")
            head.setText(name)
            body.setText(text)
            head.setVisible(bool(text))
            body.setVisible(bool(text))

    def _item(self, item):
        first = item.finds[0]
        self.path = first.path if item.count == 1 else os.path.dirname(first.path)
        self.copy_text = "\n".join(find.path for find in item.finds)
        self.knows.setText("How Dustpan knows")
        self.tree.show_lines(evidence.tree(self.backend.disk, self.backend.home, item))
        self._fill(item.title, f"{item.kind_name}, {sizes.show(item.size)}, "
                   f"changed {ages.ago(self.backend.clock() - item.changed)}", "", (
                       ("Checked", "\n".join("\u2713  " + check for check in evidence.checks(item))),
                       ("", ""),
                       ("To get it back", texts.rebuild(item.rule)),
                   ))

    def _cache(self, line):
        self.copy_text = line.cache.command
        self._fill(line.cache.title, f"Cache, {sizes.show(line.size)}", line.cache.path(self.backend.places), (
            ("Why Dustpan leaves it", "Its own tool knows what is still needed."),
            ("", ""),
            ("To empty it", line.cache.command),
        ))

    def _node(self, line, drive_total):
        node, path = line.node
        self.path = self.copy_text = path
        parts = []
        inside = sorted(node.below, key=lambda n: -n.size)[:7]
        if inside:
            self.knows.setText("Largest inside")
            self.tree.show_lines([evidence.Line(0, path.rstrip("\\").rsplit("\\", 1)[-1] + "\\")] + [
                evidence.Line(1, report.visible(child.name) + ("\\" if child.folder else ""), sizes.show(child.size))
                for child in inside])
        if node.locked:
            parts.append(("Not counted", f"{texts.number(node.locked, 'folder')} could not be read."))
        self._fill(line.title, f"{sizes.show(line.size)}, {texts.share(line.size, drive_total)}", path, parts)

    def _open(self):
        # A file is shown in its folder, never started.
        folder = self.path if os.path.isdir(self.path) else os.path.dirname(self.path)
        if os.path.isdir(folder):
            os.startfile(folder)

    def focus(self):
        self.area.setFocus()

    def has_focus(self):
        focused = QApplication.focusWidget()
        return focused is not None and self.isAncestorOf(focused)
