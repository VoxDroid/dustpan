"""The step between picking and cleaning, the cleaning itself and what came of it."""
from PyQt5.QtCore import Qt, pyqtSignal
from PyQt5.QtWidgets import QApplication, QDialog, QHBoxLayout, QLabel, QListWidget, QPushButton, QVBoxLayout

from .. import sizes
from . import jobs, texts
from .plan import Plan
from .widgets import primary


def plan_lines(plan):
    out = [f"{texts.TO_BIN}: {texts.TO_BIN_NOTE}"]
    return out + [f"    {sizes.show(item.size)}  {item.title}  ({item.where})" for item in plan.items]


def _label(name, text=""):
    label = QLabel(text)
    label.setObjectName(name)
    label.setWordWrap(True)
    return label


class ReviewDialog(QDialog):
    cleaned = pyqtSignal(object)    # the outcomes, once the work has ended

    def __init__(self, backend, items, parent=None):
        super().__init__(parent)
        self.backend, self.items, self.outcomes = backend, tuple(items), []
        self.setWindowTitle("Review")
        self.resize(640, 480)
        self.setMinimumSize(520, 360)
        box = QVBoxLayout(self)
        box.setContentsMargins(18, 16, 18, 14)
        box.setSpacing(8)
        self.head = _label("heading")
        self.list = QListWidget()
        self.back = QPushButton("Back to the list")
        self.go = primary("")
        self.back.clicked.connect(self.reject)
        self.go.clicked.connect(self.start)
        buttons = QHBoxLayout()
        buttons.addStretch()
        buttons.addWidget(self.back)
        buttons.addWidget(self.go)
        box.addWidget(self.head)
        box.addWidget(_label("muted", "Nothing has happened yet. This is what will go where."))
        box.addWidget(self.list, 1)
        box.addLayout(buttons)
        self._fill()

    @property
    def plan(self):
        return Plan(self.items)

    def _fill(self):
        plan = self.plan
        self.head.setText(texts.review_head(plan))
        self.list.clear()
        self.list.addItems(plan_lines(plan))
        self.go.setText(texts.review_button(plan))
        self.go.setEnabled(bool(self.items))

    def start(self):
        plan = self.plan
        QApplication.setOverrideCursor(Qt.WaitCursor)
        try:
            self.outcomes = jobs.clean_job(self.backend, plan)
        finally:
            QApplication.restoreOverrideCursor()
        self.cleaned.emit(self.outcomes)
        self.accept()
