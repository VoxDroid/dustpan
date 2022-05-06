from dustpan import paths
from dustpan.app import texts


def test_the_title_says_it_is_a_demo(window):
    assert "demo" in window.windowTitle()


def test_states(qtbot, window, computer):
    assert window.state == "start"
    for folder, state in (("C:\\Windows", "error"), (paths.join(computer.home, "Music"), "empty"), ("", "results")):
        window.folder.setText(folder)
        window.scan()
        qtbot.waitUntil(lambda: window.job is None, timeout=300000)
        assert window.state == state


def test_no_words_shout():
    words = [value for value in vars(texts).values() if isinstance(value, str)]
    assert not any("!" in word for word in words)
