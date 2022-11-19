from PyQt6.QtCore import Qt

from dustpan.app.model import ITEM, SIZE, THING, CacheLine, Heading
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
        elif not isinstance(line, CacheLine):
            assert line.safe == (part == "Safe to clean")


def test_things_that_stay_are_not_listed(scanned):
    where = " ".join(find.path for i in scanned.session.items() for find in i.finds)
    for kept in ("museum-kiosk", "old-ledger", "patched-player", "Pictures\\target", "scratch", "OneDrive"):
        assert kept not in where


def test_headings_cannot_be_chosen_and_caches_cannot_be_picked(scanned):
    model = scanned.model
    for row, line in enumerate(lines(scanned)):
        flags = model.flags(model.index(row, THING))
        if isinstance(line, Heading):
            assert flags == Qt.ItemFlag.NoItemFlags
        assert bool(flags & Qt.ItemFlag.ItemIsUserCheckable) == (not isinstance(line, (Heading, CacheLine)))


def test_sorting_keeps_the_current_thing(scanned):
    wanted = item(scanned, "lantern")
    scanned._jump(wanted.key)
    scanned.model.sort(THING, Qt.SortOrder.AscendingOrder)
    assert scanned.table.current_line().key == wanted.key
    titles = [line.title.lower() for line in lines(scanned) if not isinstance(line, (Heading, CacheLine)) and line.safe]
    assert titles == sorted(titles)
    scanned.model.sort(SIZE, Qt.SortOrder.DescendingOrder)
    sizes = [line.size for line in lines(scanned) if not isinstance(line, (Heading, CacheLine)) and line.safe]
    assert sizes == sorted(sizes, reverse=True)


def test_filter_and_small_things(scanned):
    scanned.bars.filter.setText("rust")
    shown = [line for line in lines(scanned) if not isinstance(line, (Heading, CacheLine))]
    assert shown and all("Rust" in line.kind_name for line in shown)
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
