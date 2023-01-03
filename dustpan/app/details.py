"""The pane that says why the current thing is offered."""
import html
import os

from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QApplication, QFrame, QHBoxLayout, QLabel, QScrollArea, QVBoxLayout, QWidget

from .. import ages, sizes
from . import evidence, theme
from .texts import rebuild
from .widgets import button

BREAK = "\u200b"        # lets a long path wrap after a backslash


def wrappable(path):
    return path.replace("\\", "\\" + BREAK)


class Details(QScrollArea):
    def __init__(self, backend, parent=None):
        super().__init__(parent)
        self.backend, self.path, self.copy_text = backend, "", ""
        self._shown = object()
        self.setObjectName("details")
        self.setAccessibleName("Details")
        self.setWidgetResizable(True)
        self.setHorizontalScrollBarPolicy(Qt.ScrollBarPolicy.ScrollBarAlwaysOff)
        self.setFocusPolicy(Qt.FocusPolicy.StrongFocus)
        self.setFrameShape(QFrame.Shape.StyledPanel)
        body = QWidget()
        body.setObjectName("detailsBody")
        box = QVBoxLayout(body)
        box.setContentsMargins(16, 14, 16, 14)
        box.setSpacing(4)
        self.title, self.meta, self.where = self._label("title"), self._label("muted"), self._label("muted")
        self.first_head, self.first = self._label("section"), self._label()
        self.second_head, self.second = self._label("section"), self._label()
        self.third_head, self.third = self._label("section"), self._label()
        for widget in (self.title, self.meta, self.where, self.first_head, self.first, self.second_head, self.second,
                       self.third_head, self.third):
            box.addWidget(widget)
        self.first.setTextFormat(Qt.TextFormat.RichText)
        self.second.setTextFormat(Qt.TextFormat.RichText)
        buttons = QHBoxLayout()
        buttons.setContentsMargins(0, 14, 0, 0)
        self.open = button("Open folder")
        self.copy = button("Copy path")
        self.open.clicked.connect(self._open)
        self.copy.clicked.connect(lambda: QApplication.clipboard().setText(self.copy_text))
        buttons.addWidget(self.open)
        buttons.addWidget(self.copy)
        buttons.addStretch()
        box.addLayout(buttons)
        box.addStretch()
        self.setWidget(body)
        self.show_line(None)

    def _label(self, name=""):
        label = QLabel()
        label.setObjectName(name)
        label.setWordWrap(True)
        label.setTextInteractionFlags(Qt.TextInteractionFlag.TextSelectableByMouse)
        return label

    def show_line(self, line):
        shown = line and (line.key, line.size, getattr(line, "title", ""))
        if shown == self._shown:
            return
        self._shown = shown
        self.path = self.copy_text = ""
        if line is None:
            self._fill("No row chosen", "Choose a row to see why it is offered.", "", ())
        elif line.cache:
            self._cache(line)
        else:
            self._item(line.item)
        self.open.setVisible(bool(self.path))
        self.open.setEnabled(not self.backend.demo)
        self.open.setToolTip("The made-up computer has no folders to open" if self.backend.demo else self.path)
        self.copy.setVisible(bool(self.copy_text))
        self.copy.setText("Copy command" if line is not None and line.cache else "Copy path")
        self.verticalScrollBar().setValue(0)

    def has_focus(self):
        focused = QApplication.focusWidget()
        return focused is self or focused is not None and self.isAncestorOf(focused)

    def _open(self):
        # A file is shown in its folder, never started.
        folder = self.path if os.path.isdir(self.path) else os.path.dirname(self.path)
        if os.path.isdir(folder):
            os.startfile(folder)

    def _fill(self, title, meta, where, parts):
        self.title.setText(wrappable(title))
        self.meta.setText(meta)
        self.where.setText(where)
        self.where.setVisible(bool(where))
        labels = ((self.first_head, self.first), (self.second_head, self.second), (self.third_head, self.third))
        for number, (head, body) in enumerate(labels):
            name, text = parts[number] if number < len(parts) else ("", "")
            head.setText(name)
            body.setText(text)
            head.setVisible(bool(text))
            body.setVisible(bool(text))

    def _cache(self, line):
        self.copy_text = line.cache.command
        self._fill(line.cache.title, f"Cache, {sizes.show(line.size)}",
                   wrappable(html.escape(line.cache.path(self.backend.places))), (
                       ("Why Dustpan leaves it", "Its own tool knows what is still needed."),
                       ("To empty it", f"<b>{html.escape(line.cache.command)}</b>"),
                   ))

    def _item(self, item):
        first = item.finds[0]
        self.path = first.path if item.count == 1 else os.path.dirname(first.path)
        self.copy_text = "\n".join(find.path for find in item.finds)
        age = ages.ago(self.backend.clock() - item.changed)
        rows = []
        for line in evidence.tree(self.backend.disk, self.backend.home, item):
            name = wrappable(html.escape(line.name))
            if line.marked:
                name = f"<b style='color:{theme.LIGHT.tape}'>{name}</b>"
            note = f" &nbsp;<span style='color:{theme.LIGHT.mid}'>{html.escape(line.note)}</span>" if line.note else ""
            rows.append(f"<p style='margin:0 0 0 {line.depth * 16}px; line-height:135%'>{name}{note}</p>")
        tick = f"<span style='color:{theme.LIGHT.tape}'>\u2713</span>&nbsp; "
        checks = "".join(f"<p style='margin:0 0 3px 0'>{tick}{html.escape(text)}</p>" for text in evidence.checks(item))
        self._fill(html.escape(item.title), f"{item.kind_name}, {sizes.show(item.size)}, changed {age}", "", (
            ("What is there", "".join(rows)),
            ("Checked", checks),
            ("To get it back", html.escape(rebuild(item.rule))),
        ))
