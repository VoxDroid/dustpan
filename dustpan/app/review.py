"""The review step, inside the window: what goes where, the cleaning and what came of it."""
from PyQt6.QtCore import Qt, pyqtSignal
from PyQt6.QtWidgets import (QCheckBox, QFrame, QHBoxLayout, QMenu, QProgressBar, QStackedWidget, QVBoxLayout,
                             QWidget)

from .. import report, sizes
from . import jobs, texts
from .core import Core
from .listing import Heading, Line
from .model import LINE, ListModel
from .plan import Plan, summary
from .view import StrataList
from .widgets import button, label
from .worker import Job

ASK, SURE, WORKING, DONE = range(4)


def plan_lines(plan, base):
    out = []
    for items, title, note in ((plan.for_good, texts.FOR_GOOD, texts.FOR_GOOD_NOTE),
                               (plan.to_bin, texts.TO_BIN, texts.TO_BIN_NOTE)):
        if not items:
            continue
        out.append(Heading(title, title, note, sum(item.size for item in items)))
        for item in sorted(items, key=lambda i: -i.size):
            where = item.where if item.count == 1 else f"{item.where}, for example {report.short(item.finds[0].path, base)}"
            out.append(Line(item.key, item.title, f"{item.kind_name}   {where}", item.size, item.kind,
                            pick=item.key, item=item))
    return out


def result_lines(outcomes, base):
    """What stayed comes first. Small things taken together are one line for those that went."""
    out = []
    for moved, key, title, note in ((True, "moved", texts.MOVED_HEADING, ""),
                                    (False, "stayed", "Stayed", "where it was")):
        stayed = [o for o in outcomes if not o.done and o.moved == moved]
        if not stayed:
            continue
        out.append(Heading(key, title, note, sum(o.find.measure.size for o in stayed)))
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


class Review(QWidget):
    closed = pyqtSignal()               # back to the list
    cleaned = pyqtSignal(object)        # the outcomes
    taken_out = pyqtSignal(str)         # a pick key was released here

    def __init__(self, backend, theme, parent=None):
        super().__init__(parent)
        self.backend, self.items, self.job, self.outcomes = backend, (), None, []
        self.picked = set()
        self.model = ListModel(lambda: self.picked, self)
        self.list = StrataList(self.model, theme, lambda: self.picked, "What goes where")
        self.core = Core(self.list, theme, lambda: set())
        self.core.wanted.connect(lambda key: self.list.choose(key, center=True))
        self.list.toggled.connect(self._take_out)
        self.list.setContextMenuPolicy(Qt.ContextMenuPolicy.CustomContextMenu)
        self.list.customContextMenuRequested.connect(self._menu)

        side = QFrame()
        side.setObjectName("side")
        side.setFixedWidth(340)
        self.pages = QStackedWidget()
        self.pages.setObjectName("sheet")
        for page in (self._ask_page(), self._sure_page(), self._working_page(), self._done_page()):
            self.pages.addWidget(page)
        box = QVBoxLayout(side)
        box.setContentsMargins(1, 0, 0, 0)
        box.addWidget(self.pages)

        row = QHBoxLayout(self)
        row.setContentsMargins(0, 0, 0, 0)
        row.setSpacing(0)
        row.addWidget(self.core, 30)
        row.addWidget(self.list, 70)
        row.addSpacing(8)
        row.addWidget(side)

    def _menu(self, point):
        index = self.list.indexAt(point)
        if index.isValid() and getattr(index.data(LINE), "failed", False):
            self.list.setCurrentIndex(index)
            menu = QMenu(self)
            menu.addAction("Copy path", self.list.copy_failed)     # with the reason
            menu.exec(self.list.viewport().mapToGlobal(point))

    def _page(self):
        page = QWidget()
        page.setObjectName("sheet")
        box = QVBoxLayout(page)
        box.setContentsMargins(22, 22, 22, 20)
        box.setSpacing(10)
        return page, box

    def _ask_page(self):
        page, box = self._page()
        self.head, self.where_to = label("headline"), label()
        self.permanent = QCheckBox(texts.PERMANENT)
        self.permanent.toggled.connect(lambda on: self._fill())
        self.permanent_note = label("muted", "Only what the tool that made it makes again. The rest still goes "
                                             "to the Recycle Bin.")
        self.warning = label("warning")
        self.go = button("", main=True)
        self.back = button(texts.BACK)
        self.go.clicked.connect(self.ask)
        self.back.clicked.connect(self.leave)
        box.addWidget(self.head)
        box.addWidget(label("muted", texts.REVIEW_NOTE))
        box.addSpacing(8)
        box.addWidget(self.where_to)
        box.addStretch()
        for widget in (self.permanent, self.permanent_note, self.warning):
            box.addWidget(widget)
        box.addSpacing(8)
        box.addWidget(self.go)
        box.addWidget(self.back)
        return page

    def _sure_page(self):
        page, box = self._page()
        self.sure_body = label()
        self.yes = button("", main=True)
        self.no = button(texts.NO_GO_BACK)
        self.yes.clicked.connect(self.start)
        self.no.clicked.connect(self._reconsider)
        box.addWidget(label("headline", texts.CONFIRM_HEAD))
        box.addWidget(self.sure_body)
        box.addStretch()
        box.addWidget(self.no)
        box.addSpacing(18)
        box.addWidget(self.yes)
        return page

    def _working_page(self):
        page, box = self._page()
        self.work_head, self.work_path = label("headline"), label("muted")
        self.bar = QProgressBar()
        self.bar.setTextVisible(False)
        self.stop = button("Stop after this one")
        self.stop.clicked.connect(self.ask_stop)
        box.addWidget(self.work_head)
        box.addWidget(self.bar)
        box.addWidget(self.work_path)
        box.addStretch()
        box.addWidget(self.stop)
        return page

    def _done_page(self):
        page, box = self._page()
        self.result_head, self.result_body, self.note = label("headline"), label(), label("muted")
        self.done = button(texts.BACK, main=True)
        self.done.clicked.connect(self.leave)
        box.addWidget(self.result_head)
        box.addWidget(self.result_body)
        box.addStretch()
        box.addWidget(self.note)
        box.addWidget(self.done)
        return page

    # the question

    def open(self, items):
        self.items, self.outcomes = tuple(items), []
        self.picked = {item.key for item in self.items}
        self.permanent.setChecked(False)
        self.stop.setEnabled(True)
        self.stop.setText("Stop after this one")
        self.pages.setCurrentIndex(ASK)
        self.list.setEnabled(True)
        self._fill()
        self.list.choose_first()
        self.back.setFocus()

    @property
    def plan(self):
        return Plan(tuple(i for i in self.items if i.key in self.picked), self.permanent.isChecked())

    def _fill(self):
        plan = self.plan
        self.model.show(plan_lines(plan, self.backend.home))
        self.core.forget()
        self.head.setText(texts.review_head(plan))
        rows = []
        if plan.to_bin:
            rows.append(f"{sizes.show(sum(i.size for i in plan.to_bin))} to the Recycle Bin. "
                        "The space comes back when you empty it.")
        if plan.for_good:
            rows.append(f"{sizes.show(sum(i.size for i in plan.for_good))} deleted for good.")
        self.where_to.setText("\n\n".join(rows))
        self.permanent.setEnabled(any(item.safe for item in plan.items))
        admin = self.backend.is_admin()
        self.warning.setText(texts.ADMIN if admin else "")
        self.warning.setVisible(admin)
        self.go.setText(texts.review_button(plan) if plan.items else "Nothing left in the pan")
        self.go.setEnabled(bool(plan.items) and not admin)

    def _take_out(self, key):
        if self.pages.currentIndex() != ASK:
            return
        row = self.model.row_of(key)
        self.picked.discard(key)
        self.taken_out.emit(key)
        self._fill()
        lines = self.model.lines
        for line in lines[min(row, len(lines) - 1):] + lines[::-1]:
            if isinstance(line, Line):
                self.list.choose(line.key)
                break

    def ask(self):
        """Clean, but put the second question first when something would be deleted for good."""
        plan = self.plan
        if self.job or self.backend.is_admin() or not plan.items:
            return
        if not plan.for_good:
            self.start()
            return
        self.sure_body.setText(texts.confirm_body(plan))
        self.yes.setText(texts.confirm_button(plan))
        self.list.setEnabled(False)
        self.pages.setCurrentIndex(SURE)
        self.no.setFocus()

    def _reconsider(self):
        self.list.setEnabled(True)
        self.pages.setCurrentIndex(ASK)
        self.go.setFocus()

    # the work

    def start(self):
        plan = self.plan
        if self.job or self.backend.is_admin() or not plan.items:
            return
        self.list.setEnabled(False)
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
        self.work_path.setText(path.replace("\\", "\\\u200b"))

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
        self.picked = set()
        self.model.show(result_lines(outcomes, self.backend.home))
        self.core.forget()
        self.list.setEnabled(True)
        self.list.choose_first()
        self.result_head.setText(texts.result_head(went, left - moved, moved))
        self.result_body.setText(texts.result_body(binned, freed, left - moved, moved))
        self.note.setText(texts.log_note(self.backend.log.path, self.backend.demo) if tried else "")
        self.note.setVisible(tried)
        self.pages.setCurrentIndex(DONE)
        self.done.setFocus()
        self.cleaned.emit(outcomes)

    def _failed(self, why):
        """The job catches what goes wrong per thing; this is for what goes wrong before that."""
        self.job = None
        self.list.setEnabled(True)
        self.result_head.setText("Cleaning did not start")
        self.result_body.setText(why)
        self.note.setVisible(False)
        self.pages.setCurrentIndex(DONE)
        self.done.setFocus()

    def leave(self):
        """Esc: one step back. While cleaning it only asks to stop."""
        if self.job:
            self.ask_stop()
        elif self.pages.currentIndex() == SURE:
            self._reconsider()
        else:
            self.closed.emit()
