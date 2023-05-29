import pytest
from PyQt6.QtCore import QPoint, Qt
from PyQt6.QtWidgets import QApplication

from dustpan import paths
from dustpan.app import shots, texts, theme
from dustpan.app.header import CAN, DRIVE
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
    assert scanned.details.has_focus()
    qtbot.keyClick(scanned.details.area, Qt.Key.Key_Escape)
    assert view.hasFocus()
    qtbot.keyClick(view, Qt.Key.Key_F, Qt.KeyboardModifier.ControlModifier)
    assert scanned.bars.filter.hasFocus()
    qtbot.keyClicks(scanned.bars.filter, "kettle")
    qtbot.keyClick(scanned.bars.filter, Qt.Key.Key_Escape)
    assert scanned.bars.filter.text() == "" and view.hasFocus()
    qtbot.keyClick(view, Qt.Key.Key_Return, Qt.KeyboardModifier.ControlModifier)
    assert scanned.screens.currentIndex() == 1


def test_f5_scans(qtbot, window):
    qtbot.keyClick(window, Qt.Key.Key_F5)
    qtbot.waitUntil(lambda: window.end is not None, timeout=300000)


def test_into_the_drive_and_out_again(qtbot, scanned):
    scanned.show_tab(DRIVE)
    qtbot.keyClick(scanned, Qt.Key.Key_F5)
    qtbot.waitUntil(lambda: scanned.drive_job is None and scanned.tree is not None, timeout=300000)
    view = scanned.list
    view.setFocus()
    assert view.current_line().title == "Users\\" and "can go" in view.current_line().sub
    qtbot.keyClick(view, Qt.Key.Key_Return)
    qtbot.keyClick(view, Qt.Key.Key_Return)
    assert scanned.names == ["Users", "sam"]
    qtbot.keyClick(view, Qt.Key.Key_Backspace)
    qtbot.keyClick(view, Qt.Key.Key_Escape)
    assert scanned.names == [] and view.current_line().title == "Users\\"
    scanned.show_tab(CAN)
    assert view.current_line().item


def test_the_drive_shows_all_of_it(qtbot, scanned, computer):
    scanned.show_tab(DRIVE)
    scanned.measure_drive()
    qtbot.waitUntil(lambda: scanned.drive_job is None, timeout=300000)
    total, free = scanned.backend.drive_use("C:\\")
    assert sum(line.size for line in scanned.model.lines) == total
    assert scanned.model.lines[-1].title == "Free" and scanned.model.lines[-1].size == free


def test_a_find_can_be_picked_from_the_drive(qtbot, scanned):
    scanned.show_tab(DRIVE)
    scanned.measure_drive()
    qtbot.waitUntil(lambda: scanned.drive_job is None, timeout=300000)
    for name in ("Users", "sam", "code", "kettle"):
        scanned._go([*scanned.names, name])
    scanned.list.choose(item(scanned, "kettle").key)
    qtbot.keyClick(scanned.list, Qt.Key.Key_Space)
    assert [i.title for i in scanned.session.chosen()] == ["kettle"]


def test_tab_walks_the_window_in_order(qtbot, scanned):
    scanned.bars.folder.setFocus()
    seen = []
    for _ in range(5):
        qtbot.keyClick(QApplication.focusWidget(), Qt.Key.Key_Tab)
        seen.append(QApplication.focusWidget())
    bars = scanned.bars
    assert seen == [bars.scan, bars.filter, bars.small, scanned.list, scanned.details.area]


def test_controls_have_names(window):
    for widget in (window.bars.folder, window.bars.filter, window.list, window.details.area, window.core, window.pan):
        assert widget.accessibleName()


def test_clicking_a_layer_goes_to_its_line(qtbot, scanned):
    layer = scanned.core.layers()[1]
    qtbot.mouseClick(scanned.core, Qt.MouseButton.LeftButton, pos=QPoint(80, int((layer.top + layer.bottom) / 2)))
    assert scanned.list.current_line().key == layer.line.key


def test_layers_are_true_to_size(scanned):
    layers = {l.line.title: l for l in scanned.core.layers()}
    a, b = layers["kettle"], layers["tidepool"]
    assert (a.bottom - a.top) / (b.bottom - b.top) == pytest.approx(a.line.size / b.line.size)


def test_ribbons_move_with_the_list(scanned):
    before = scanned.core.shown_rows()[1]
    scanned.list.verticalScrollBar().setValue(30)
    after = next(row for row in scanned.core.shown_rows() if row[0].key == before[0].key)
    assert after[1] == before[1] - 30


def test_light_and_dark(window):
    window.theme.set_mode("dark")
    assert window.theme.colors is theme.DARK
    window.theme.set_mode("light")
    assert window.theme.colors is theme.LIGHT
    seen = []
    for _ in range(3):
        window.header.theme.click()
        seen.append(window.header.theme.text())
    assert seen == ["Theme: dark", "Theme: Windows", "Theme: light"]


def test_every_kind_has_a_colour():
    from dustpan.app.items import KINDS
    for colors in (theme.LIGHT, theme.DARK):
        assert set(KINDS.values()) | {"free", "unseen", "other"} <= set(colors.pigments)
    from dustpan.rules import RULES
    assert {rule.key for rule in RULES} == set(KINDS) == set(texts.REASONS)


@pytest.mark.parametrize("state", shots.STATES)
@pytest.mark.parametrize("dark", [False, True])
def test_every_state_renders(qtbot, tmp_path, state, dark):
    target = tmp_path / f"{state}.png"
    shots.take(state, str(target), dark)
    assert target.stat().st_size > 5000


def test_no_words_shout():
    assert not any("!" in value for value in vars(texts).values() if isinstance(value, str))
