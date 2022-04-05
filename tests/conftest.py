"""The window tests run without a screen, on a disk that only exists in memory."""
import os

os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")

import pytest

from tests.fake import FakeDisk, places


@pytest.fixture
def window(qtbot):
    from dustpan.app.window import Window
    disk = FakeDisk({"C:\\Users\\sam\\code\\kettle\\Cargo.toml": 1,
                     "C:\\Users\\sam\\code\\kettle\\target\\.rustc_info.json": 10,
                     "C:\\Users\\sam\\Music\\song.mp3": 10})
    out = Window(disk, places())
    qtbot.addWidget(out)
    out.show()
    out.activateWindow()
    qtbot.waitUntil(out.isActiveWindow)
    return out
