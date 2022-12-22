from PyQt6.QtCore import Qt

from dustpan.app.listing import Heading, Line
from dustpan.app.model import ITEM, THING
from tests.conftest import item


def lines(window):
    return window.model.lines


def test_safe_and_look_first_are_apart(scanned):
    headings = [line.title for line in lines(scanned) if isinstance(line, Heading)]
    assert headings == ["Safe to clean", "Look first", "Not cleaned by Dustpan"]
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
            assert model.flags(model.index(row, THING)) == Qt.ItemFlag.NoItemFlags
        elif line.cache:
            assert not line.pick and not line.layer


def test_the_current_line_follows_its_thing(scanned):
    wanted = item(scanned, "lantern")
    scanned.table.choose(wanted.key)
    scanned.bars.filter.setText("rust")
    assert scanned.table.current_line().key == wanted.key


def test_filter_and_small_things(scanned):
    scanned.bars.filter.setText("rust")
    shown = [line for line in lines(scanned) if not isinstance(line, Heading) and line.item]
    assert shown and all("Rust" in line.item.kind_name for line in shown)
    scanned.bars.filter.setText("")
    before = len(scanned.session.visible())
    hidden, _ = scanned.session.hidden_small()
    scanned.small.setChecked(True)
    assert hidden and len(scanned.session.visible()) == before + hidden


def test_small_things_of_one_kind_are_one_line(scanned):
    temp = next(i for i in scanned.session.items() if i.count > 1 and i.rule.key == "old-temp")
    assert temp.count > 1000 and "temp files" in temp.title


def test_every_row_says_why_to_screen_readers(scanned):
    model = scanned.model
    for row, line in enumerate(lines(scanned)):
        assert model.data(model.index(row, THING), Qt.ItemDataRole.AccessibleTextRole)
        assert model.data(model.index(row, THING), ITEM) is line


def test_twenty_thousand_lines(qtbot, window):
    window.model.show([Line(f"row{n}", f"folder {n}", "made up", 1000 + n, "rust", pick=f"row{n}") for n in range(20000)])
    window.pages.setCurrentIndex(1)
    window.core.forget()
    assert len(window.core.layers()) == 20000
    window.table.scrollToBottom()
    window.grab()
    assert window.core.shown_rows()[-1][0].key == "row19999"
