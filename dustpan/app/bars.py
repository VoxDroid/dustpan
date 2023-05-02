"""The tools above the list: where to look and the filter, or the way down into the drive."""
from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtWidgets import (QCheckBox, QHBoxLayout, QLineEdit, QProgressBar, QStackedWidget, QVBoxLayout, QWidget)

from . import texts
from .widgets import Elided, button, label, restyle


class Crumbs(QWidget):
    """C: > Users > sam, each part a way back up."""

    went = pyqtSignal(int)          # how many names to keep

    def __init__(self, parent=None):
        super().__init__(parent)
        self.row = QHBoxLayout(self)
        self.row.setContentsMargins(0, 0, 0, 0)
        self.row.setSpacing(0)
        self.row.addStretch()

    def show_path(self, root, names):
        while self.row.count() > 1:
            widget = self.row.takeAt(0).widget()
            widget.hide()
            widget.deleteLater()
        parts = [root.rstrip("\\"), *names]
        keep = range(len(parts)) if len(parts) <= 5 else [0, len(parts) - 3, len(parts) - 2, len(parts) - 1]
        at = 0
        for place, number in enumerate(keep):
            if place:
                sign = label("muted", "\u203a" if number == keep[place - 1] + 1 else "\u203a \u2026 \u203a", wrap=False)
                self.row.insertWidget(at, sign)
                at += 1
            crumb = button(parts[number], quiet=True)
            here = number == len(parts) - 1
            restyle(crumb, quiet=True, here=here)
            crumb.setEnabled(not here)
            crumb.clicked.connect(lambda _, n=number: self.went.emit(n))
            self.row.insertWidget(at, crumb)
            at += 1


class Bars(QWidget):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.setObjectName("bar")
        self.setAttribute(Qt.WidgetAttribute.WA_StyledBackground)

        self.folder = QLineEdit()
        self.folder.setPlaceholderText(texts.EVERYTHING)
        self.folder.setAccessibleName("Folder to look in")
        self.folder.setMaximumWidth(440)
        self.scan = button("Scan")
        self.scan.setMinimumWidth(84)
        self.scan.setToolTip("Scan (F5)")
        self.filter = QLineEdit()
        self.filter.setPlaceholderText("Filter (Ctrl+F)")
        self.filter.setAccessibleName("Filter the list by name, kind or path")
        self.filter.setClearButtonEnabled(True)
        self.filter.setMaximumWidth(240)
        can = QWidget()
        row = QHBoxLayout(can)
        row.setContentsMargins(0, 0, 0, 0)
        row.setSpacing(8)
        row.addWidget(self.folder, 5)
        row.addWidget(self.scan)
        row.addStretch(1)
        row.addWidget(self.filter, 3)

        self.crumbs = Crumbs()
        self.again = button("Add it up again")
        self.again.setToolTip("Read the drive again (F5)")
        drive = QWidget()
        row = QHBoxLayout(drive)
        row.setContentsMargins(0, 0, 0, 0)
        row.addWidget(self.crumbs, 1)
        row.addWidget(self.again)

        self.tools = QStackedWidget()
        self.tools.addWidget(can)
        self.tools.addWidget(drive)
        self.tools.setFixedHeight(36)

        self.status = Elided("muted")
        self.small = QCheckBox()
        line = QHBoxLayout()
        line.addWidget(self.status, 1)
        line.addWidget(self.small)

        self.busy = QProgressBar()
        self.busy.setRange(0, 0)
        self.busy.setTextVisible(False)

        box = QVBoxLayout(self)
        box.setContentsMargins(0, 0, 0, 0)
        box.setSpacing(0)
        inner = QVBoxLayout()
        inner.setContentsMargins(20, 12, 16, 7)
        inner.setSpacing(7)
        inner.addWidget(self.tools)
        inner.addLayout(line)
        box.addLayout(inner)
        box.addWidget(self.busy)
        self.set_busy(False)

    def set_busy(self, on):
        policy = self.busy.sizePolicy()
        policy.setRetainSizeWhenHidden(True)
        self.busy.setSizePolicy(policy)
        self.busy.setVisible(on)
