"""The step between picking and cleaning, the cleaning itself and what came of it."""
from PyQt5.QtCore import pyqtSignal
from PyQt5.QtWidgets import (QCheckBox, QDialog, QHBoxLayout, QLabel, QMessageBox, QProgressBar,
                             QStackedWidget, QVBoxLayout, QWidget)

from . import jobs, texts
from .plan import Plan, summary
from .report_list import ReportList, plan_entries, result_entries
from .widgets import Button, primary
from .worker import Job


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
        self.list = ReportList("What goes where")
        self.permanent = QCheckBox(texts.PERMANENT)
        self.permanent.setEnabled(any(item.safe for item in self.items))
        self.permanent.toggled.connect(self._fill)
        self.warning = _label("warning")
        self.back = Button("Back to the list")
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
        box.addWidget(self.warning)
        box.addLayout(buttons)
        return page

    def _work_page(self):
        page, box = self._page()
        self.work_head, self.work_path = _label("heading"), _label("muted")
        self.bar = QProgressBar()
        self.bar.setTextVisible(False)
        self.stop = Button("Stop after this one")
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
        self.results = ReportList("What happened to each")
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
        self.list.show_entries(plan_entries(plan, self.backend.home))
        if not self.isVisible():
            self.resize(640, max(360, min(600, 206 + self.list.content_height())))
        admin = self.backend.is_admin()
        self.warning.setText(texts.ADMIN if admin else "")
        self.warning.setVisible(admin)
        self.go.setText(texts.review_button(plan))
        self.go.setEnabled(not admin and bool(self.items))
        # Enter goes back unless the other button was walked to on purpose.
        self.back.setDefault(True)
        self.go.setAutoDefault(True)
        if self.isVisible():
            return
        self.back.setFocus()

    def confirm(self):
        """The second question, only for what is deleted for good."""
        box = QMessageBox(QMessageBox.Icon.Warning, texts.CONFIRM_HEAD, texts.confirm_body(self.plan), QMessageBox.StandardButton.NoButton, self)
        no = box.addButton("Go back", QMessageBox.ButtonRole.RejectRole)
        yes = box.addButton(texts.confirm_button(self.plan), QMessageBox.ButtonRole.DestructiveRole)
        box.setDefaultButton(no)
        box.setEscapeButton(no)
        box.exec_()
        return box.clickedButton() is yes

    def start(self):
        plan = self.plan
        if self.job or self.backend.is_admin() or (plan.for_good and not self.confirm()):
            return
        self.pages.setCurrentIndex(1)
        self.bar.setRange(0, plan.things)
        self.work_head.setText(texts.working(0, plan.things, False))
        self.stop.setFocus()
        self.job = Job(lambda emit, cancelled: jobs.clean_job(self.backend, plan, emit, cancelled), self)
        self.job.report.connect(self.progress)
        self.job.ended.connect(self.finish)
        self.job.failed.connect(self._failed)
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
        moved = sum(o.moved for o in outcomes)
        tried = any(o.tried for o in outcomes)
        self.result_head.setText(texts.result_head(went, left - moved, moved))
        self.result_body.setText(texts.result_body(binned, freed, left - moved, moved))
        self.results.show_entries(result_entries(outcomes, self.backend.home))
        self.note.setText(texts.log_note(self.backend.log.path, self.backend.demo) if tried else "")
        self.note.setVisible(tried)
        self.pages.setCurrentIndex(2)
        self.close_button.setDefault(True)
        self.close_button.setFocus()
        self.cleaned.emit(outcomes)

    def _failed(self, why):
        """The job catches what goes wrong per thing; this is for what goes wrong before that."""
        self.job = None
        self.result_head.setText("Cleaning did not start")
        self.result_body.setText(why)
        self.results.show_entries([])
        self.note.setVisible(False)
        self.pages.setCurrentIndex(2)

    def reject(self):
        """Esc and the close button: while cleaning they only ask to stop."""
        if self.job:
            self._stop()
        else:
            super().reject()
