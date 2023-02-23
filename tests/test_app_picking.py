from dustpan.app import plan as plans
from dustpan.app.review import plan_lines
from tests.conftest import item


def test_picking_counts_and_adds_up(scanned):
    wanted = [item(scanned, "kettle"), item(scanned, "plotter", "venv")]
    for thing in wanted:
        scanned.toggle(thing.key)
    chosen = scanned.session.chosen()
    assert [c.safe for c in chosen] == [True, False]
    assert scanned.pan.total_label.text() == "2 things, 71.0 GB"
    assert scanned.pan.strip.items == chosen and scanned.pan.review.isEnabled()
    assert plans.Plan(tuple(chosen)).size == sum(w.size for w in wanted)
    scanned.empty_pan()
    assert not scanned.session.picked and not scanned.pan.review.isEnabled()


def test_a_filter_does_not_let_go_of_what_is_picked(scanned):
    scanned.toggle(item(scanned, "kettle").key)
    scanned.bars.filter.setText("plotter")
    assert [c.title for c in scanned.session.chosen()] == ["kettle"]


def test_pick_all_safe_and_release(scanned):
    scanned.pick_safe()
    assert scanned.session.chosen() and all(c.safe for c in scanned.session.chosen())
    scanned.pick_safe()
    assert not scanned.session.chosen()


def test_only_safe_things_are_deleted_for_good(scanned):
    chosen = (item(scanned, "kettle"), item(scanned, "plotter", "venv"))
    plan = plans.Plan(chosen, permanent=True)
    assert [i.title for i in plan.for_good] == ["kettle"] and [i.title for i in plan.to_bin] == ["plotter"]
    assert [l.title for l in plan_lines(plan, scanned.backend.home)] == ["Deleted for good", "kettle",
                                                                       "To the Recycle Bin", "plotter"]


def test_taking_out_in_the_review(scanned):
    for title in ("kettle", "tidepool"):
        scanned.toggle(item(scanned, title).key)
    scanned.review()
    view = scanned.reviewing
    view.list.choose(item(scanned, "kettle").key)
    view.list.toggle_current()
    assert [i.title for i in view.plan.items] == ["tidepool"]
    assert [i.title for i in scanned.session.chosen()] == ["tidepool"]
    view.list.toggle_current()
    assert not view.plan.items and not view.go.isEnabled()
