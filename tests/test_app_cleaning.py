import pytest
from PyQt5.QtCore import Qt
from PyQt5.QtWidgets import QApplication

from dustpan import paths
from dustpan.app import jobs, texts
from dustpan.app.plan import Plan, summary
from tests.conftest import item


def review(qtbot, window, *titles):
    for title in titles:
        window.session.toggle(item(window, title).key)
    dialog = window.make_review()
    qtbot.addWidget(dialog)
    return dialog


def test_recycles_after_the_review_and_says_what_happened(qtbot, scanned, computer):
    dialog = review(qtbot, scanned, "kettle", "tidepool")
    assert not computer.bin, "nothing may happen before the button"
    dialog.start()
    qtbot.waitUntil(lambda: dialog.job is None, timeout=300000)
    assert sorted(computer.bin) == [paths.join(computer.home, "code", name, "target") for name in ("kettle", "tidepool")]
    assert summary(dialog.outcomes)[:2] == (2, 0)
    assert not any(i.title in ("kettle", "tidepool") for i in scanned.session.items())


def test_partly_failed(qtbot, scanned, computer):
    harbor = next(i for i in scanned.session.items() if i.title == "harbor-site" and i.rule.key == "node-modules")
    scanned.session.toggle(harbor.key)
    dialog = review(qtbot, scanned, "kettle")
    dialog.start()
    qtbot.waitUntil(lambda: dialog.job is None, timeout=300000)
    assert summary(dialog.outcomes)[:2] == (1, 1)
    assert dialog.result_head.text() == "1 went, 1 stayed"
    assert any(e.failed and "program" in e.sub for e in dialog.results.model().entries)
    assert harbor.key in scanned.session.picked


def test_deleting_for_good_needs_a_second_yes(qtbot, scanned, computer):
    dialog = review(qtbot, scanned, "kettle")
    dialog.permanent.setChecked(True)
    dialog.confirm = lambda: False
    dialog.start()
    assert dialog.job is None and computer.disk.look(paths.join(computer.home, "code", "kettle", "target"))
    free = computer.free()
    dialog.confirm = lambda: True
    dialog.start()
    qtbot.waitUntil(lambda: dialog.job is None, timeout=300000)
    assert not computer.bin and computer.free() > free
    assert not computer.disk.look(paths.join(computer.home, "code", "kettle", "target"))


def test_the_second_question_defaults_to_going_back(qtbot, scanned, monkeypatch):
    from PyQt5.QtWidgets import QMessageBox
    dialog = review(qtbot, scanned, "kettle")
    dialog.permanent.setChecked(True)
    seen = []
    monkeypatch.setattr(QMessageBox, "exec_", lambda box: seen.append(box.defaultButton().text()))
    assert dialog.confirm() is False
    assert seen == ["Go back"]


def test_no_cleaning_with_administrator_rights(qtbot, scanned, computer):
    scanned.backend.is_admin = lambda: True
    dialog = review(qtbot, scanned, "kettle")
    assert not dialog.go.isEnabled() and dialog.warning.text() == texts.ADMIN
    dialog.start()
    assert dialog.job is None and not computer.bin


def test_something_that_changed_since_stays(scanned, backend, computer):
    plan = Plan((item(scanned, "kettle"),))
    computer.disk.add(paths.join(computer.home, "code", "kettle", "target", "new.bin"), size=1, days=0)
    outcome, = jobs.clean_job(backend, plan, lambda report: None, lambda: False)
    assert not outcome.done and outcome.text == "it changed after you saw it"


def test_stop_leaves_the_rest(scanned, backend, computer):
    plan = Plan((item(scanned, "kettle"), item(scanned, "tidepool")))
    asked = iter([False, True, True])
    outcomes = jobs.clean_job(backend, plan, lambda report: None, lambda: next(asked))
    assert [o.done for o in outcomes] == [True, False]
    assert outcomes[1].text == texts.NOT_TRIED and len(computer.bin) == 1


@pytest.mark.parametrize("permanent", [False, True])
def test_the_demo_never_touches_the_real_disk(monkeypatch, scanned, backend, computer, permanent):
    """Every way the engine has to move or delete a real file is made to fail loudly."""
    import os
    import shutil
    from dustpan import recycle, remove, together, windows

    def real(*args, **kwargs):
        raise AssertionError(f"the demo reached for the real disk: {args}")

    with monkeypatch.context() as patch:
        for module, names in ((os, ("rename", "replace", "remove", "unlink", "rmdir", "mkdir", "makedirs")),
                              (shutil, ("rmtree", "move")), (windows, ("delete",)),
                              (recycle, ("recycle", "_recycle")), (remove, ("remove", "_remove", "everything")),
                              (together, ("Together",))):
            for name in names:
                patch.setattr(module, name, real)
        plan = Plan(tuple(scanned.session.items()), permanent)
        assert any(i.count >= 10 for i in plan.items), "the many-at-once path is part of this"
        outcomes = jobs.clean_job(backend, plan, lambda report: None, lambda: False)
    went, stayed, _, _ = summary(outcomes)
    assert went > 1000 and stayed == 1, [o.text for o in outcomes if not o.done]


def test_the_demo_backend_holds_nothing_of_the_real_one(backend, computer):
    from dustpan.log import Log
    from dustpan.recycle import recycle
    from dustpan.remove import remove
    assert backend.disk is computer.disk and not isinstance(backend.log, Log)
    assert backend.recycle != recycle and backend.remove != remove and backend.together.__self__ is computer


def test_enter_goes_back_unless_the_other_button_has_the_focus(qtbot, scanned, computer):
    dialog = review(qtbot, scanned, "kettle")
    dialog.show()
    assert dialog.back.hasFocus() or dialog.back.isDefault()
    qtbot.keyClick(dialog.back, Qt.Key.Key_Return)
    assert not dialog.isVisible() and dialog.job is None and not computer.bin


def test_enter_presses_a_button_of_the_window(qtbot, window):
    window.scan_button.setFocus()
    qtbot.keyClick(window.scan_button, Qt.Key.Key_Return)
    qtbot.waitUntil(lambda: window.end is not None, timeout=30000)


LEFT_OVER = "3 items could not be deleted, what is left is in C:\\Users\\sam\\code\\kettle\\.dustpan-0123456789abcdef"


def gone_or_refused(computer, seen=lambda: None):
    """A recycle that loses kettle without the bin having it, and refuses the rest."""
    def recycle(path):
        seen()
        if "kettle" in path:
            computer.disk.delete(path)
            raise OSError(LEFT_OVER)
        raise OSError("it may be in use")
    return recycle


def test_the_job_says_what_is_no_longer_there(scanned, backend, computer):
    backend.recycle = gone_or_refused(computer)
    plan = Plan((item(scanned, "kettle"), item(scanned, "tidepool")))
    outcomes = jobs.clean_job(backend, plan, lambda report: None, lambda: False)
    assert [(o.done, o.moved, o.tried) for o in outcomes] == [(False, True, True), (False, False, True)]


def test_an_error_without_words_is_named(monkeypatch, scanned, backend):
    from dustpan.clean import Cleaner

    def broken(*args, **kwargs):
        raise RuntimeError
    monkeypatch.setattr(Cleaner, "clean", broken)
    outcome, = jobs.clean_job(backend, Plan((item(scanned, "kettle"),)), lambda report: None, lambda: False)
    assert outcome.text == "RuntimeError" and not outcome.moved


def test_stop_works_inside_a_group_and_the_progress_moves(scanned, backend, computer):
    group = next(i for i in scanned.session.items() if i.count >= 10 and i.rule.key == "old-temp")
    reports = []
    outcomes = jobs.clean_job(backend, Plan((group, item(scanned, "kettle"))), reports.append,
                              lambda: len(reports) >= 3)
    assert [r[0] for r in reports] == [0, 1, 2] and not computer.bin
    assert {(o.done, o.moved, o.text) for o in outcomes[:-1]} == {(False, False, "stopped before it")}
    assert outcomes[-1].text == texts.NOT_TRIED and not outcomes[-1].tried


def cleaned(qtbot, window, *titles):
    dialog = review(qtbot, window, *titles)
    dialog.cleaned.connect(window.cleaned)
    dialog.start()
    qtbot.waitUntil(lambda: dialog.job is None, timeout=300000)
    return dialog


def test_what_is_not_where_it_was_is_shown_first_and_leaves_the_list(qtbot, scanned, computer):
    scanned.backend.recycle = gone_or_refused(computer)
    dialog = cleaned(qtbot, scanned, "kettle", "tidepool")
    entries = dialog.results.model().entries
    assert [e.title for e in entries if e.heading] == [texts.MOVED_HEADING, "Stayed"]
    assert "kettle" in entries[1].title
    assert dialog.result_head.text() == "1 stayed, 1 to look at"
    assert "not where it was" in dialog.result_body.text() and "What stayed" not in dialog.result_body.text()
    assert dialog.note.isVisibleTo(dialog), "nothing went, but the history has both"
    titles = [i.title for i in scanned.session.items()]
    assert "kettle" not in titles and "tidepool" in titles


def test_the_whole_reason_of_a_failed_line_can_be_read(qtbot, scanned, computer):
    scanned.backend.recycle = gone_or_refused(computer)
    dialog = review(qtbot, scanned, "kettle", "tidepool")
    dialog.show()
    dialog.start()
    qtbot.waitUntil(lambda: dialog.job is None, timeout=300000)
    view = dialog.results
    index, short = view.model().index(1), view.model().index(3)
    entry = view.model().entries[1]
    tip = view.model().data(index, Qt.ItemDataRole.ToolTipRole)
    assert entry.title in tip and entry.sub in tip
    assert view.sizeHintForIndex(index).height() > view.sizeHintForIndex(short).height()
    view.setCurrentIndex(index)
    QApplication.clipboard().clear()
    qtbot.keyClick(view, Qt.Key.Key_C, Qt.KeyboardModifier.ControlModifier)
    assert QApplication.clipboard().text() == f"{entry.path}\n{entry.sub}"


@pytest.mark.parametrize("lost", [False, True])
def test_closing_while_cleaning_stays_open_when_something_is_not_where_it_was(qtbot, scanned, computer, lost):
    import threading
    inside, closed = threading.Event(), threading.Event()

    def held():                     # the work waits until the window has been asked to close
        inside.set()
        closed.wait(10)
    recycle = gone_or_refused(computer, held) if lost else lambda path: held() or computer.recycle(path)
    scanned.backend.recycle = recycle
    dialog = review(qtbot, scanned, "kettle")
    scanned.dialog = dialog
    dialog.show()
    dialog.start()
    qtbot.waitUntil(inside.is_set)
    scanned.close()
    closed.set()
    assert scanned.isVisible()
    qtbot.waitUntil(lambda: dialog.job is None, timeout=30000)
    qtbot.wait(200)
    assert scanned.isVisible() == lost
    if lost:
        scanned.close()
        assert not scanned.isVisible()
