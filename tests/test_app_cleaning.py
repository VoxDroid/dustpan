import pytest
from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QApplication

from dustpan import paths
from dustpan.app import jobs, texts
from dustpan.app.plan import Plan, summary
from dustpan.app.review import ASK, DONE, SURE
from tests.conftest import item


def review(window, *titles):
    for title in titles:
        window.toggle(item(window, title).key)
    window.review()
    assert window.screens.currentWidget() is window.reviewing
    return window.reviewing


def done(qtbot, view):
    qtbot.waitUntil(lambda: view.job is None and bool(view.outcomes), timeout=300000)


def test_recycles_after_the_review_and_says_what_happened(qtbot, scanned, computer):
    view = review(scanned, "kettle", "tidepool")
    assert not computer.bin, "nothing may happen before the button"
    view.go.click()
    done(qtbot, view)
    assert sorted(computer.bin) == [paths.join(computer.home, "code", name, "target") for name in ("kettle", "tidepool")]
    assert summary(view.outcomes)[:2] == (2, 0)
    assert not any(i.title in ("kettle", "tidepool") for i in scanned.session.items())


def test_partly_failed(qtbot, scanned, computer):
    harbor = next(i for i in scanned.session.items() if i.title == "harbor-site" and i.rule.key == "node-modules")
    scanned.toggle(harbor.key)
    view = review(scanned, "kettle")
    view.go.click()
    done(qtbot, view)
    assert summary(view.outcomes)[:2] == (1, 1)
    assert view.result_head.text() == "1 went, 1 stayed"
    assert any(getattr(line, "failed", False) and "program" in line.sub for line in view.model.lines)
    assert harbor.key in scanned.session.picked


def test_deleting_for_good_needs_a_second_yes(qtbot, scanned, computer):
    target = paths.join(computer.home, "code", "kettle", "target")
    view = review(scanned, "kettle")
    view.permanent.setChecked(True)
    view.go.click()
    assert view.pages.currentIndex() == SURE and view.job is None and view.no.hasFocus()
    qtbot.keyClick(view.no, Qt.Key.Key_Return)
    assert view.pages.currentIndex() == ASK and computer.disk.look(target)
    free = computer.free()
    view.go.click()
    view.yes.click()
    done(qtbot, view)
    assert not computer.bin and computer.free() > free and not computer.disk.look(target)


def test_escape_at_the_second_question_goes_back_one_step(qtbot, scanned, computer):
    view = review(scanned, "kettle")
    view.permanent.setChecked(True)
    view.go.click()
    qtbot.keyClick(view.no, Qt.Key.Key_Escape)
    assert view.pages.currentIndex() == ASK and scanned.screens.currentIndex() == 1
    qtbot.keyClick(view.back, Qt.Key.Key_Escape)
    assert scanned.screens.currentIndex() == 0 and not computer.bin


def test_no_cleaning_with_administrator_rights(scanned, computer):
    scanned.backend.is_admin = lambda: True
    view = review(scanned, "kettle")
    assert not view.go.isEnabled() and view.warning.text() == texts.ADMIN
    view.ask()
    view.start()
    assert view.job is None and not computer.bin


def test_closing_while_cleaning_finishes_the_one_it_is_on(qtbot, scanned, computer):
    import threading
    import time
    recycle, inside = computer.recycle, threading.Event()
    scanned.backend.recycle = lambda path: inside.set() or time.sleep(0.15) or recycle(path)
    view = review(scanned, "kettle", "tidepool", "lantern")
    view.go.click()
    qtbot.waitUntil(inside.is_set)
    scanned.close()
    assert scanned.isVisible()
    qtbot.waitUntil(lambda: not scanned.isVisible(), timeout=30000)
    assert len(computer.bin) == 1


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


def test_enter_on_the_first_button_twice_deletes_nothing(qtbot, scanned, computer):
    view = review(scanned, "kettle")
    view.permanent.setChecked(True)
    view.go.setFocus()
    qtbot.keyClick(view.go, Qt.Key.Key_Return)
    qtbot.keyClick(QApplication.focusWidget(), Qt.Key.Key_Return)
    assert view.pages.currentIndex() == ASK and view.job is None and not view.outcomes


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


def test_what_is_not_where_it_was_is_shown_first_and_leaves_the_list(qtbot, scanned, computer):
    scanned.backend.recycle = gone_or_refused(computer)
    view = review(scanned, "kettle", "tidepool")
    view.go.click()
    done(qtbot, view)
    assert [line.title for line in view.model.lines if not hasattr(line, "sub")] == [texts.MOVED_HEADING, "Stayed"]
    assert "kettle" in view.model.lines[1].key
    assert view.result_head.text() == "1 stayed, 1 to look at"
    assert "not where it was" in view.result_body.text() and "What stayed" not in view.result_body.text()
    assert view.note.isVisibleTo(view), "nothing went, but the history has both"
    titles = [i.title for i in scanned.session.items()]
    assert "kettle" not in titles and "tidepool" in titles


def test_the_whole_reason_of_a_failed_line_can_be_read(qtbot, scanned, computer):
    scanned.backend.recycle = gone_or_refused(computer)
    view = review(scanned, "kettle", "tidepool")
    view.go.click()
    done(qtbot, view)
    index, short = view.model.index(1), view.model.index(3)
    line = view.model.lines[1]
    tip = view.model.data(index, Qt.ItemDataRole.ToolTipRole)
    assert line.key in tip and line.sub in tip
    assert view.list.sizeHintForIndex(index).height() > view.list.sizeHintForIndex(short).height()
    view.list.setCurrentIndex(index)
    QApplication.clipboard().clear()
    qtbot.keyClick(view.list, Qt.Key.Key_C, Qt.KeyboardModifier.ControlModifier)
    assert QApplication.clipboard().text() == f"{line.key}\n{line.sub}"


@pytest.mark.parametrize("lost", [False, True])
def test_closing_while_cleaning_stays_open_when_something_is_not_where_it_was(qtbot, scanned, computer, lost):
    import threading
    inside, closed = threading.Event(), threading.Event()

    def held():                     # the work waits until the window has been asked to close
        inside.set()
        closed.wait(10)
    recycle = gone_or_refused(computer, held) if lost else lambda path: held() or computer.recycle(path)
    scanned.backend.recycle = recycle
    view = review(scanned, "kettle")
    view.go.click()
    qtbot.waitUntil(inside.is_set)
    scanned.close()
    closed.set()
    qtbot.waitUntil(lambda: view.job is None and bool(view.outcomes), timeout=30000)
    qtbot.wait(200)
    assert scanned.isVisible() == lost
    if lost:
        assert view.pages.currentIndex() == DONE
        scanned.close()
        assert not scanned.isVisible()
