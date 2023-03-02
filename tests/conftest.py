"""The window tests run without a screen, on the made-up computer."""
import os

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

import pytest

from dustpan.demo import DemoComputer


@pytest.fixture
def computer():
    return DemoComputer()


@pytest.fixture
def backend(computer):
    from dustpan.app import backend
    return backend.demo(computer)


@pytest.fixture
def window(qtbot, backend):
    from dustpan.app.theme import Theme
    from dustpan.app.window import Window
    theme = Theme("light")
    theme.apply()
    out = Window(backend, theme)
    qtbot.addWidget(out)
    out.show()
    out.activateWindow()
    qtbot.waitUntil(out.isActiveWindow)
    return out


@pytest.fixture
def scanned(qtbot, window):
    """A window that has looked through the whole made-up computer."""
    window.scan()
    qtbot.waitUntil(lambda: window.job is None, timeout=30000)
    return window


def item(window, title, kind=""):
    """The thing with this title, and this kind when one title has several."""
    return next(i for i in window.session.items() if i.title == title and kind in i.kind_name)
