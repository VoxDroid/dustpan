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
    from dustpan.app.window import Window
    out = Window(backend)
    qtbot.addWidget(out)
    out.show()
    out.activateWindow()
    qtbot.waitUntil(out.isActiveWindow)
    return out


@pytest.fixture
def scanned(window):
    """A window that has looked through the whole made-up computer."""
    window.scan()
    return window
