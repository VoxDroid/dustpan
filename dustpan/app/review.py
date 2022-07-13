"""The step between picking and cleaning, the cleaning itself and what came of it."""
from PyQt5.QtCore import Qt, pyqtSignal
from PyQt5.QtWidgets import (
    QApplication,
    QCheckBox,
    QDialog,
    QHBoxLayout,
    QLabel,
    QListWidget,
    QMessageBox,
    QPushButton,
    QVBoxLayout,
)

from .. import sizes
from . import jobs, texts
from .plan import Plan
from .widgets import primary


def plan_lines(plan):
    out = []
    for items, title, note in ((plan.for_good, texts.FOR_GOOD, texts.FOR_GOOD_NOTE),
                               (plan.to_bin, texts.TO_BIN, texts.TO_BIN_NOTE)):
        if items:
            out.append(f"{title}: {note}")
            out += [f"    {sizes.show(item.size)}  {item.title}  ({item.where})" for item in items]
    return out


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
        self.permanent = QCheckBox(texts.PERMANENT)
        self.permanent.setEnabled(any(item.safe for item in self.items))
        self.permanent.toggled.connect(self._fill)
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
        box.addWidget(self.permanent)
        box.addLayout(buttons)
        self._fill()

    @property
    def plan(self):
        return Plan(self.items, self.permanent.isChecked())

    def _fill(self, *_):
        plan = self.plan
        self.head.setText(texts.review_head(plan))
        self.list.clear()
        self.list.addItems(plan_lines(plan))
        self.go.setText(texts.review_button(plan))
        self.go.setEnabled(bool(self.items))

    def confirm(self):
        """The second question, only for what is deleted for good."""
        box = QMessageBox(QMessageBox.Warning, texts.CONFIRM_HEAD, texts.confirm_body(self.plan), QMessageBox.NoButton, self)
        box.addButton("Go back", QMessageBox.RejectRole)
        yes = box.addButton(texts.confirm_button(self.plan), QMessageBox.DestructiveRole)
        box.exec_()
        return box.clickedButton() is yes

    def start(self):
        plan = self.plan
        if plan.for_good and not self.confirm():
            return
        QApplication.setOverrideCursor(Qt.WaitCursor)
        try:
            self.outcomes = jobs.clean_job(self.backend, plan, lambda report: None)
        finally:
            QApplication.restoreOverrideCursor()
        self.cleaned.emit(self.outcomes)
        self.accept()
