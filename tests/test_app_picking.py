from PyQt5.QtCore import Qt

from dustpan.app import plan as plans
from dustpan.app.model import THING
from tests.conftest import item


def test_picking_counts_and_adds_up(scanned):
    wanted = [item(scanned, "kettle"), item(scanned, "plotter", "venv")]
    for thing in wanted:
        scanned.session.toggle(thing.key)
    scanned.model.repaint_checks()
    chosen = scanned.session.chosen()
    assert [c.safe for c in chosen] == [True, False]
    assert "2 things" in scanned.picked.text()
    assert plans.Plan(tuple(chosen)).size == sum(w.size for w in wanted)


def test_a_filter_does_not_let_go_of_what_is_picked(scanned):
    scanned.session.toggle(item(scanned, "kettle").key)
    scanned.filter.setText("plotter")
    assert [c.title for c in scanned.session.chosen()] == ["kettle"]


def test_pick_all_safe_and_release(scanned):
    scanned.pick_safe()
    assert scanned.session.chosen() and all(c.safe for c in scanned.session.chosen())
    scanned.pick_safe()
    assert not scanned.session.chosen()


def test_the_check_box_picks(scanned):
    model = scanned.model
    row = next(r for r, line in enumerate(model.lines) if getattr(line, "title", "") == "kettle")
    model.setData(model.index(row, THING), Qt.CheckState.Checked, Qt.ItemDataRole.CheckStateRole)
    assert scanned.review_button.isEnabled()
    model.setData(model.index(row, THING), Qt.CheckState.Unchecked, Qt.ItemDataRole.CheckStateRole)
    assert not scanned.review_button.isEnabled()


def test_only_safe_things_are_deleted_for_good(scanned):
    chosen = (item(scanned, "kettle"), item(scanned, "plotter", "venv"))
    plan = plans.Plan(chosen, permanent=True)
    assert [i.title for i in plan.for_good] == ["kettle"]
    assert [i.title for i in plan.to_bin] == ["plotter"]
    assert not plans.Plan(chosen).for_good


def test_review_lists_what_goes_where(qtbot, scanned):
    scanned.session.toggle(item(scanned, "kettle").key)
    scanned.session.toggle(item(scanned, "plotter", "venv").key)
    dialog = scanned.make_review()
    qtbot.addWidget(dialog)
    headings = lambda: [e.title for e in dialog.list.model().entries if e.heading]
    assert headings() == ["To the Recycle Bin"]
    dialog.permanent.setChecked(True)
    assert headings() == ["Deleted for good", "To the Recycle Bin"]
    assert dialog.go.text() == "Recycle and delete"
