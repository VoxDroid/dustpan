"""Small pieces that several views use."""
from PyQt5.QtCore import Qt
from PyQt5.QtWidgets import QPushButton


class Button(QPushButton):
    """A button that Enter presses too, also outside a dialog. A held key does not press it again."""

    def keyPressEvent(self, event):
        if event.key() in (Qt.Key_Return, Qt.Key_Enter) and not event.modifiers() & ~Qt.KeypadModifier:
            if not event.isAutoRepeat():
                self.click()
        else:
            super().keyPressEvent(event)


def primary(text):
    button = Button(text)
    button.setProperty("primary", True)
    return button
