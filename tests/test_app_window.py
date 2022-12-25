import pytest
from PyQt6.QtCore import QPoint, Qt
from PyQt6.QtWidgets import QApplication

from dustpan import paths
from dustpan.app import shots, texts, theme
from tests.conftest import item


def test_the_title_says_it_is_a_demo(window):
    assert "demo" in window.windowTitle()


def test_states(qtbot, window, computer):
    assert window.state == "start" and not window.details.isVisible()
    for folder, state in (("C:\\Windows", "error"), (paths.join(computer.home, "nothing"), "error"),
                          (paths.join(computer.home, "Music"), "results"), ("", "results")):
        window.bars.folder.setText(folder)
        window.scan()
        qtbot.waitUntil(lambda: window.job is None, timeout=300000)
        assert window.state == state
    assert window.content.currentIndex() == 1


def test_keys(qtbot, scanned):
    view = scanned.list
    view.setFocus()
    first = view.current_line()
    qtbot.keyClick(view, Qt.Key.Key_Space)
    assert first.key in scanned.session.picked
    qtbot.keyClick(view, Qt.Key.Key_Down)
    assert view.current_line().key != first.key
    qtbot.keyClick(view, Qt.Key.Key_Return)
    assert scanned.details.hasFocus()
    qtbot.keyClick(scanned.details, Qt.Key.Key_Escape)
    assert view.hasFocus()
    qtbot.keyClick(view, Qt.Key.Key_F, Qt.KeyboardModifier.ControlModifier)
    assert scanned.bars.filter.hasFocus()
    qtbot.keyClicks(scanned.bars.filter, "kettle")
    qtbot.keyClick(scanned.bars.filter, Qt.Key.Key_Escape)
    assert scanned.bars.filter.text() == "" and view.hasFocus()


def test_f5_scans_and_control_enter_reviews(qtbot, window, monkeypatch):
    qtbot.keyClick(window, Qt.Key.Key_F5)
    qtbot.waitUntil(lambda: window.end is not None, timeout=300000)
    opened = []
    monkeypatch.setattr("dustpan.app.review.ReviewDialog.exec", lambda dialog: opened.append(dialog))
    window.toggle(item(window, "kettle").key)
    qtbot.keyClick(window.list, Qt.Key.Key_Return, Qt.KeyboardModifier.ControlModifier)
    assert len(opened) == 1


def test_tab_walks_the_window_in_order(qtbot, scanned):
    scanned.bars.folder.setFocus()
    seen = []
    for _ in range(5):
        qtbot.keyClick(QApplication.focusWidget(), Qt.Key.Key_Tab)
        seen.append(QApplication.focusWidget())
    # Browse is off on the made-up computer.
    assert seen[:4] == [scanned.bars.scan, scanned.bars.filter, scanned.list, scanned.details]


def test_controls_have_names(window):
    for widget in (window.bars.folder, window.bars.filter, window.list, window.details, window.core):
        assert widget.accessibleName()


def test_every_kind_has_a_colour():
    from dustpan.app.items import KINDS
    assert set(KINDS.values()) <= set(theme.LIGHT.pigments)
    from dustpan.rules import RULES
    assert {rule.key for rule in RULES} == set(KINDS) == set(texts.REASONS)


def test_clicking_the_column_scrolls_there(qtbot, scanned):
    layers = scanned.core.layers()
    last = layers[-1]
    qtbot.mouseClick(scanned.core, Qt.MouseButton.LeftButton, pos=QPoint(20, int((last.top + last.bottom) / 2)))
    assert scanned.list.current_line().item.safe is False


def test_layers_are_true_to_size(scanned):
    layers = {l.line.title: l for l in scanned.core.layers()}
    a, b = layers["kettle"], layers["tidepool"]
    assert (a.bottom - a.top) / (b.bottom - b.top) == pytest.approx(a.line.size / b.line.size)


@pytest.mark.parametrize("state", shots.STATES)
def test_every_state_renders(qtbot, tmp_path, state):
    target = tmp_path / f"{state}.png"
    shots.take(state, str(target))
    assert target.stat().st_size > 5000


def test_no_words_shout():
    words = [value for value in vars(texts).values() if isinstance(value, str)]
    assert not any("!" in word for word in words)
