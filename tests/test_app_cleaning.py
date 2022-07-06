from PyQt5.QtWidgets import QMessageBox

from dustpan import paths
from dustpan.app import jobs
from dustpan.app.plan import summary
from tests.conftest import item


def review(monkeypatch, window, *titles, answer=QMessageBox.Yes):
    for title in titles:
        window.session.toggle(item(window, title).key)
    monkeypatch.setattr(QMessageBox, "question", lambda *args: answer)
    window.review()


def test_recycles_after_a_yes(monkeypatch, scanned, computer):
    review(monkeypatch, scanned, "kettle", "tidepool")
    assert sorted(computer.bin) == [paths.join(computer.home, "code", name, "target") for name in ("kettle", "tidepool")]
    assert scanned.status.text().startswith("All 2 went")
    assert not any(i.title in ("kettle", "tidepool") for i in scanned.session.items())


def test_nothing_happens_without_a_yes(monkeypatch, scanned, computer):
    review(monkeypatch, scanned, "kettle", answer=QMessageBox.Cancel)
    assert not computer.bin and "kettle" in [i.title for i in scanned.session.items()]


def test_partly_failed(monkeypatch, scanned, computer):
    harbor = next(i for i in scanned.session.items() if i.title == "harbor-site" and i.rule.key == "node-modules")
    scanned.session.toggle(harbor.key)
    review(monkeypatch, scanned, "kettle")
    assert scanned.status.text().startswith("1 went, 1 stayed")
    assert harbor.key in scanned.session.picked


def test_something_that_changed_since_stays(scanned, backend, computer):
    wanted = item(scanned, "kettle")
    computer.disk.add(paths.join(computer.home, "code", "kettle", "target", "new.bin"), size=1, days=0)
    outcome, = jobs.clean_job(backend, [wanted])
    assert not outcome.done and outcome.text == "it changed after you saw it"


def test_the_demo_never_touches_the_real_disk(monkeypatch, scanned, backend, computer):
    """Every way the engine has to move or delete a real file is made to fail loudly."""
    import os
    import shutil
    from dustpan import recycle, remove, windows

    def real(*args, **kwargs):
        raise AssertionError(f"the demo reached for the real disk: {args}")

    with monkeypatch.context() as patch:
        for module, names in ((os, ("rename", "replace", "remove", "unlink", "rmdir", "mkdir", "makedirs")),
                              (shutil, ("rmtree", "move")), (windows, ("delete",)),
                              (recycle, ("recycle", "_recycle")), (remove, ("remove", "_remove", "everything"))):
            for name in names:
                patch.setattr(module, name, real)
        outcomes = jobs.clean_job(backend, scanned.session.items())
    went, stayed, _ = summary(outcomes)
    assert went > 1000 and stayed == 1, [o.text for o in outcomes if not o.done]


def test_the_demo_backend_holds_nothing_of_the_real_one(backend, computer):
    from dustpan.log import Log
    from dustpan.recycle import recycle
    from dustpan.remove import remove
    assert backend.disk is computer.disk and not isinstance(backend.log, Log)
    assert backend.recycle != recycle and backend.remove != remove
