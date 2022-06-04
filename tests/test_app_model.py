from PyQt5.QtCore import Qt


def rows(window):
    return [window.table.topLevelItem(n) for n in range(window.table.topLevelItemCount())]


def test_safe_and_look_first_are_apart(scanned):
    names = [row.text(0) for row in rows(scanned)]
    look = next(n for n, name in enumerate(names) if name.startswith("Look first"))
    safe = sum(item.safe for item in scanned.session.items())
    assert names[0].startswith("Safe to clean") and look == safe + 1
    assert len(names) == len(scanned.session.items()) + 2


def test_things_that_stay_are_not_listed(scanned):
    where = " ".join(find.path for i in scanned.session.items() for find in i.finds)
    for kept in ("museum-kiosk", "old-ledger", "patched-player", "Pictures\\target", "scratch", "OneDrive"):
        assert kept not in where


def test_headings_cannot_be_chosen(scanned):
    assert not rows(scanned)[0].flags() & Qt.ItemIsSelectable


def test_small_things_of_one_kind_are_one_line(scanned):
    temp = next(i for i in scanned.session.items() if i.count > 1 and i.rule.key == "old-temp")
    assert temp.count > 1000 and "temp files" in temp.title
