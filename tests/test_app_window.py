import pytest
from PyQt6.QtCore import QPoint, Qt
from PyQt6.QtWidgets import QApplication

from dustpan import paths
from dustpan.app import shots, texts, theme
from tests.conftest import item


def test_the_title_says_it_is_a_demo(window):
    assert "demo" in window.windowTitle()


def test_states(qtbot, window, computer):
    assert window.state == "start"
    for folder, state in (("C:\\Windows", "error"), (paths.join(computer.home, "Music"), "empty"), ("", "results")):
        window.bars.folder.setText(folder)
        window.scan()
        qtbot.waitUntil(lambda: window.job is None, timeout=300000)
        assert window.state == state


def test_keys(qtbot, scanned):
    table = scanned.table
    table.setFocus()
    first = table.current_line()
    qtbot.keyClick(table, Qt.Key.Key_Space)
    assert first.key in scanned.session.picked
    qtbot.keyClick(table, Qt.Key.Key_Down)
    assert table.current_line().key != first.key
    qtbot.keyClick(table, Qt.Key.Key_Return)
    assert scanned.details.hasFocus()
    qtbot.keyClick(scanned.details, Qt.Key.Key_Escape)
    assert table.hasFocus()
    qtbot.keyClick(table, Qt.Key.Key_F, Qt.KeyboardModifier.ControlModifier)
    assert scanned.bars.filter.hasFocus()
    qtbot.keyClicks(scanned.bars.filter, "kettle")
    qtbot.keyClick(scanned.bars.filter, Qt.Key.Key_Escape)
    assert scanned.bars.filter.text() == "" and table.hasFocus()


def test_f5_scans_and_control_enter_reviews(qtbot, window, monkeypatch):
    qtbot.keyClick(window, Qt.Key.Key_F5)
    qtbot.waitUntil(lambda: window.end is not None, timeout=300000)
    opened = []
    monkeypatch.setattr("dustpan.app.review.ReviewDialog.exec", lambda dialog: opened.append(dialog))
    window.session.toggle(item(window, "kettle").key)
    qtbot.keyClick(window.table, Qt.Key.Key_Return, Qt.KeyboardModifier.ControlModifier)
    assert len(opened) == 1


def test_tab_walks_the_window_in_order(qtbot, scanned):
    scanned.bars.folder.setFocus()
    seen = []
    for _ in range(5):
        qtbot.keyClick(QApplication.focusWidget(), Qt.Key.Key_Tab)
        seen.append(QApplication.focusWidget())
    # Browse is off on the made-up computer.
    assert seen[:4] == [scanned.bars.scan, scanned.bars.filter, scanned.table, scanned.details]


def test_controls_have_names(window):
    for widget in (window.bars.folder, window.bars.filter, window.table, window.details, window.core):
        assert widget.accessibleName()


def test_every_kind_has_a_colour():
    from dustpan.app.items import KINDS
    assert set(KINDS.values()) <= set(theme.LIGHT.pigments)
    from dustpan.rules import RULES
    assert {rule.key for rule in RULES} == set(KINDS) == set(texts.REASONS)


def test_clicking_the_column_scrolls_there(qtbot, scanned):
    layers = scanned.core.layers()
    last, top, bottom = layers[-1]
    qtbot.mouseClick(scanned.core, Qt.MouseButton.LeftButton, pos=QPoint(20, int((top + bottom) / 2)))
    assert scanned.table.current_line().item.safe is False


def test_layers_are_true_to_size(scanned):
    layers = scanned.core.layers()
    biggest = max(layers, key=lambda l: l[0].size)
    other = next(l for l in layers if l[0].title == "tidepool")
    ratio = (biggest[2] - biggest[1]) / (other[2] - other[1])
    assert ratio == pytest.approx(biggest[0].size / other[0].size)


@pytest.mark.parametrize("state", shots.STATES)
def test_every_state_renders(qtbot, tmp_path, state):
    target = tmp_path / f"{state}.png"
    shots.take(state, str(target))
    assert target.stat().st_size > 5000


def test_no_words_shout():
    words = [value for value in vars(texts).values() if isinstance(value, str)]
    assert not any("!" in word for word in words)
