"""The step between picking and cleaning, the cleaning itself and what came of it."""
from PyQt6.QtCore import pyqtSignal
from PyQt6.QtWidgets import (QCheckBox, QDialog, QHBoxLayout, QMessageBox, QProgressBar, QStackedWidget, QVBoxLayout,
                             QWidget)

from .. import report
from . import jobs, texts
from .listing import Heading, Line
from .model import ListModel
from .plan import Plan, summary
from .view import StrataList
from .widgets import button, label
from .worker import Job

ASK, WORKING, DONE = range(3)


def plan_lines(plan, base):
    out = []
    for items, title, note in ((plan.for_good, texts.FOR_GOOD, texts.FOR_GOOD_NOTE),
                               (plan.to_bin, texts.TO_BIN, texts.TO_BIN_NOTE)):
        if not items:
            continue
        out.append(Heading(title, title, note, sum(item.size for item in items)))
        for item in sorted(items, key=lambda i: -i.size):
            where = item.where if item.count == 1 else f"{item.where}, for example {report.short(item.finds[0].path, base)}"
            out.append(Line(item.key, item.title, f"{item.kind_name}   {where}", item.size, item.kind, item=item))
    return out


def result_lines(outcomes, base):
    """What stayed comes first. Small things taken together are one line for those that went."""
    out = []
    stayed = [o for o in outcomes if not o.done]
    if stayed:
        out.append(Heading("stayed", "Stayed", "", sum(o.find.measure.size for o in stayed)))
        out += [Line(o.find.path, report.short(o.find.path, base), texts.stayed(o.text), o.find.measure.size,
                     o.item.kind, failed=True) for o in stayed]
    for forever, title in ((True, "Deleted"), (False, "In the Recycle Bin")):
        went = [o for o in outcomes if o.done and o.forever == forever]
        if not went:
            continue
        out.append(Heading(title, title, "", sum(o.find.measure.size for o in went)))
        together = {}
        for o in went:
            if o.item.count > 1:
                together.setdefault(o.item.key, []).append(o)
            else:
                out.append(Line(o.find.path, o.item.title, report.short(o.find.path, base), o.find.measure.size,
                                o.item.kind))
        for key, mine in together.items():
            item = mine[0].item
            out.append(Line(key, item.title, f"{len(mine):,} of {item.count:,} went",
                            sum(o.find.measure.size for o in mine), item.kind))
    return out


class ReviewDialog(QDialog):
    cleaned = pyqtSignal(object)    # the outcomes, once the work has ended

    def __init__(self, backend, theme, items, parent=None):
        super().__init__(parent)
        self.backend, self.items, self.job, self.outcomes = backend, tuple(items), None, []
        self.setWindowTitle("Review")
        self.resize(720, 560)
        self.setMinimumSize(520, 360)
        self.model, self.results_model = ListModel(lambda: (), self), ListModel(lambda: (), self)
        self.list = StrataList(self.model, theme, lambda: (), "What goes where")
        self.results = StrataList(self.results_model, theme, lambda: (), "What happened to each")
        self.pages = QStackedWidget()
        for page in (self._review_page(), self._work_page(), self._result_page()):
            self.pages.addWidget(page)
        layout = QVBoxLayout(self)
        layout.setContentsMargins(0, 0, 0, 0)
        layout.addWidget(self.pages)
        self._fill()
        self.back.setFocus()

    def _page(self):
        page = QWidget()
        box = QVBoxLayout(page)
        box.setContentsMargins(20, 18, 20, 16)
        box.setSpacing(8)
        return page, box

    def _review_page(self):
        page, box = self._page()
        self.head = label("title")
        self.permanent = QCheckBox(texts.PERMANENT)
        self.permanent.setEnabled(any(item.safe for item in self.items))
        self.permanent.toggled.connect(lambda on: self._fill())
        self.warning = label("warning")
        self.back = button(texts.BACK)
        self.go = button("", main=True)
        self.back.clicked.connect(self.reject)
        self.go.clicked.connect(self.start)
        buttons = QHBoxLayout()
        buttons.addStretch()
        buttons.addWidget(self.back)
        buttons.addWidget(self.go)
        box.addWidget(self.head)
        box.addWidget(label("muted", texts.REVIEW_NOTE))
        box.addWidget(self.list, 1)
        box.addWidget(self.permanent)
        box.addWidget(self.warning)
        box.addLayout(buttons)
        return page

    def _work_page(self):
        page, box = self._page()
        self.work_head, self.work_path = label("title"), label("muted")
        self.bar = QProgressBar()
        self.bar.setTextVisible(False)
        self.stop = button("Stop after this one")
        self.stop.clicked.connect(self.ask_stop)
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
        self.result_head, self.result_body, self.note = label("title"), label(), label("muted")
        self.close_button = button("Close", main=True)
        self.close_button.clicked.connect(self.accept)
        row = QHBoxLayout()
        row.addStretch()
        row.addWidget(self.close_button)
        box.addWidget(self.result_head)
        box.addWidget(self.result_body)
        box.addWidget(self.results, 1)
        box.addWidget(self.note)
        box.addLayout(row)
        return page

    @property
    def plan(self):
        return Plan(self.items, self.permanent.isChecked())

    def _fill(self):
        plan = self.plan
        self.model.show(plan_lines(plan, self.backend.home))
        self.list.choose_first()
        self.head.setText(texts.review_head(plan))
        admin = self.backend.is_admin()
        self.warning.setText(texts.ADMIN if admin else "")
        self.warning.setVisible(admin)
        self.go.setText(texts.review_button(plan))
        self.go.setEnabled(bool(plan.items) and not admin)

    def confirm(self):
        """The second question, only for what is deleted for good."""
        box = QMessageBox(QMessageBox.Icon.Warning, texts.CONFIRM_HEAD, texts.confirm_body(self.plan),
                          QMessageBox.StandardButton.NoButton, self)
        no = box.addButton("Go back", QMessageBox.ButtonRole.RejectRole)
        yes = box.addButton(texts.confirm_button(self.plan), QMessageBox.ButtonRole.DestructiveRole)
        box.setDefaultButton(no)
        box.setEscapeButton(no)
        box.exec()
        return box.clickedButton() is yes

    # the work

    def start(self):
        plan = self.plan
        if self.job or self.backend.is_admin() or not plan.items or (plan.for_good and not self.confirm()):
            return
        self.pages.setCurrentIndex(WORKING)
        self.bar.setRange(0, plan.things)
        self.work_head.setText(texts.working(0, plan.things, False))
        self.stop.setFocus()
        self.job = Job(lambda emit, cancelled: jobs.clean_job(self.backend, plan, emit, cancelled), self)
        self.job.report.connect(self.progress)
        self.job.ended.connect(self.finish)
        self.job.failed.connect(self._failed)
        self.job.start()

    def progress(self, report_):
        done, total, path, forever = report_
        self.bar.setValue(done)
        self.work_head.setText(texts.working(done, total, forever))
        self.work_path.setText(path)

    def ask_stop(self):
        if self.job:
            self.job.cancel()
            self.stop.setEnabled(False)
            self.stop.setText("Stopping")

    def finish(self, outcomes):
        self.job, self.outcomes = None, outcomes
        went, left, binned, freed = summary(outcomes)
        moved = sum(o.moved for o in outcomes)
        tried = any(o.tried for o in outcomes)
        self.results_model.show(result_lines(outcomes, self.backend.home))
        self.results.choose_first()
        self.result_head.setText(texts.result_head(went, left - moved, moved))
        self.result_body.setText(texts.result_body(binned, freed, left - moved, moved))
        self.note.setText(texts.log_note(self.backend.log.path, self.backend.demo) if tried else "")
        self.note.setVisible(tried)
        self.pages.setCurrentIndex(DONE)
        self.close_button.setFocus()
        self.cleaned.emit(outcomes)

    def _failed(self, why):
        """The job catches what goes wrong per thing; this is for what goes wrong before that."""
        self.job = None
        self.result_head.setText("Cleaning did not start")
        self.result_body.setText(why)
        self.note.setVisible(False)
        self.pages.setCurrentIndex(DONE)
        self.close_button.setFocus()

    def reject(self):
        """Esc and the close button: while cleaning they only ask to stop."""
        if self.job:
            self.ask_stop()
        else:
            super().reject()
