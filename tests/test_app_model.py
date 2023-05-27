from PyQt6.QtCore import Qt

from dustpan.app.listing import Heading, Line
from dustpan.app.model import LINE
from tests.conftest import item


def lines(window):
    return window.model.lines


def test_safe_and_look_first_are_apart(scanned):
    assert [l.title for l in lines(scanned) if isinstance(l, Heading)] == ["Safe to clean", "Look first", "Not cleaned by Dustpan"]
    part = None
    for line in lines(scanned):
        if isinstance(line, Heading):
            part = line.title
        elif line.item:
            assert line.item.safe == (part == "Safe to clean")


def test_things_that_stay_are_not_listed(scanned):
    where = " ".join(find.path for i in scanned.session.items() for find in i.finds)
    for kept in ("museum-kiosk", "old-ledger", "patched-player", "Pictures\\target", "scratch", "OneDrive"):
        assert kept not in where


def test_headings_cannot_be_chosen_and_caches_cannot_be_picked(scanned):
    model = scanned.model
    for row, line in enumerate(lines(scanned)):
        if isinstance(line, Heading):
            assert model.flags(model.index(row)) == Qt.ItemFlag.NoItemFlags
        elif line.cache:
            assert not line.pick and not line.layer


def test_the_current_line_follows_its_thing(scanned):
    wanted = item(scanned, "lantern")
    scanned.list.choose(wanted.key)
    scanned.bars.filter.setText("rust")
    assert scanned.list.current_line().key == wanted.key


def test_filter_and_small_things(scanned):
    scanned.bars.filter.setText("rust")
    shown = [l for l in lines(scanned) if isinstance(l, Line)]
    assert shown and all("Rust" in l.item.kind_name for l in shown)
    scanned.bars.filter.setText("")
    before = len(scanned.session.visible())
    hidden, _ = scanned.session.hidden_small()
    scanned.bars.small.setChecked(True)
    assert hidden and len(scanned.session.visible()) == before + hidden


def test_every_line_says_why_to_screen_readers(scanned):
    model = scanned.model
    for row, line in enumerate(lines(scanned)):
        said = model.data(model.index(row), Qt.ItemDataRole.AccessibleTextRole)
        assert line.title in said and model.data(model.index(row), LINE) is line
    assert "not picked" in model.data(model.index(1), Qt.ItemDataRole.AccessibleTextRole)


def test_twenty_thousand_lines(qtbot, window):
    window.model.show([Line(f"row{n}", f"folder {n}", "made up", 1000 + n, "rust", pick=f"row{n}") for n in range(20000)])
    window.content.setCurrentIndex(1)
    window.core.forget()
    assert len(window.core.layers()) == 20000
    window.list.scrollToBottom()
    window.grab()
    assert window.core.shown_rows()[-1][0].key == "row19999"
