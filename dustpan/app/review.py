"""The step between picking and cleaning, the cleaning itself and what came of it."""
from PyQt5.QtCore import pyqtSignal
from PyQt5.QtWidgets import (QCheckBox, QDialog, QHBoxLayout, QLabel, QListWidget, QMessageBox, QProgressBar, QPushButton,
                             QStackedWidget, QVBoxLayout, QWidget)

from .. import report, sizes
from . import jobs, texts
from .plan import Plan, summary
from .widgets import primary
from .worker import Job


def plan_lines(plan):
    out = []
    for items, title, note in ((plan.for_good, texts.FOR_GOOD, texts.FOR_GOOD_NOTE),
                               (plan.to_bin, texts.TO_BIN, texts.TO_BIN_NOTE)):
        if items:
            out.append(f"{title}: {note}")
            out += [f"    {sizes.show(item.size)}  {item.title}  ({item.where})" for item in items]
    return out


def result_lines(outcomes, base):
    """What stayed comes first; what went is one line for each thing of the review."""
    out = [f"Stayed: {report.short(o.find.path, base)}, {o.text}" for o in outcomes if not o.done]
    went = {}
    for o in outcomes:
        if o.done:
            went.setdefault(o.item.key, []).append(o)
    for parts in went.values():
        how = "Deleted" if parts[0].forever else "Recycled"
        out.append(f"{how}: {parts[0].item.title}, {sizes.show(sum(o.find.measure.size for o in parts))}")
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
        self.backend, self.items, self.job, self.outcomes = backend, tuple(items), None, []
        self.setWindowTitle("Review")
        self.resize(640, 560)
        self.setMinimumSize(520, 360)
        self.pages = QStackedWidget()
        for page in (self._review_page(), self._work_page(), self._result_page()):
            self.pages.addWidget(page)
        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(self.pages)
        self._fill()

    def _page(self):
        page = QWidget()
        box = QVBoxLayout(page)
        box.setContentsMargins(18, 16, 18, 14)
        box.setSpacing(8)
        return page, box

    def _review_page(self):
        page, box = self._page()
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
        return page

    def _work_page(self):
        page, box = self._page()
        self.work_head, self.work_path = _label("heading"), _label("muted")
        self.bar = QProgressBar()
        self.bar.setTextVisible(False)
        self.stop = QPushButton("Stop after this one")
        self.stop.clicked.connect(self._stop)
        row = QHBoxLayout()
        row.addStretch()
        row.addWidget(self.stop)
        box.addStretch()
        for widget in (self.work_head, self.bar, self.work_path):
            box.addWidget(widget)
        box.addStretch()
        box.addLayout(row)
        return page

    def _result_page(self):
        page, box = self._page()
        self.result_head, self.result_body = _label("heading"), _label("muted")
        self.results = QListWidget()
        self.note = _label("muted")
        self.close_button = primary("Close")
        self.close_button.clicked.connect(self.accept)
        row = QHBoxLayout()
        row.addStretch()
        row.addWidget(self.close_button)
        for widget in (self.result_head, self.result_body):
            box.addWidget(widget)
        box.addWidget(self.results, 1)
        box.addWidget(self.note)
        box.addLayout(row)
        return page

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
        if self.job or (plan.for_good and not self.confirm()):
            return
        self.pages.setCurrentIndex(1)
        self.bar.setRange(0, plan.things)
        self.work_head.setText(texts.working(0, plan.things, False))
        self.stop.setFocus()
        self.job = Job(lambda emit, cancelled: jobs.clean_job(self.backend, plan, emit, cancelled), self)
        self.job.report.connect(self.progress)
        self.job.ended.connect(self.finish)
        self.job.start()

    def progress(self, report):
        done, total, path, forever = report
        self.bar.setValue(done)
        self.work_head.setText(texts.working(done, total, forever))
        self.work_path.setText(path)

    def _stop(self):
        self.job.cancel()
        self.stop.setEnabled(False)
        self.stop.setText("Stopping")

    def finish(self, outcomes):
        self.job = None
        self.outcomes = outcomes
        went, left, binned, freed = summary(outcomes)
        self.result_head.setText(texts.result_head(went, left))
        self.result_body.setText(texts.result_body(binned, freed, left))
        self.results.addItems(result_lines(outcomes, self.backend.home))
        self.note.setText(texts.log_note(self.backend.log.path, self.backend.demo))
        self.pages.setCurrentIndex(2)
        self.close_button.setDefault(True)
        self.close_button.setFocus()
        self.cleaned.emit(outcomes)

    def reject(self):
        """Esc and the close button: while cleaning they only ask to stop."""
        if self.job:
            self._stop()
        else:
            super().reject()
