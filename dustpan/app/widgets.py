"""Small pieces that several views use."""
from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QLabel, QPushButton


class Button(QPushButton):
    """A button that Enter presses too, also outside a dialog. A held key does not press it again."""

    def keyPressEvent(self, event):
        if event.key() in (Qt.Key.Key_Return, Qt.Key.Key_Enter) and not event.modifiers() & ~Qt.KeyboardModifier.KeypadModifier:
            if not event.isAutoRepeat():
                self.click()
        else:
            super().keyPressEvent(event)


def label(name="", text="", wrap=True):
    out = QLabel(text)
    out.setObjectName(name)
    out.setWordWrap(wrap)
    out.setTextFormat(Qt.TextFormat.PlainText)
    return out


def button(text, **marks):
    """A button; `main`, `quiet` and `tab` choose its look in the style sheet."""
    out = Button(text)
    for name, value in marks.items():
        out.setProperty(name, value)
    out.setCursor(Qt.CursorShape.PointingHandCursor)
    return out


def restyle(widget, **marks):
    for name, value in marks.items():
        widget.setProperty(name, value)
    widget.style().unpolish(widget)
    widget.style().polish(widget)


class Elided(QLabel):
    """One line that gives way: it is cut in the middle instead of pushing its neighbours out."""

    def __init__(self, name="", mode=Qt.TextElideMode.ElideMiddle, parent=None):
        super().__init__(parent)
        self.full, self.mode = "", mode
        self.setObjectName(name)
        self.setTextFormat(Qt.TextFormat.PlainText)
        self.setMinimumWidth(40)

    def setText(self, text):
        self.full = text
        self._cut()

    def _cut(self):
        super().setText(self.fontMetrics().elidedText(self.full, self.mode, max(self.width() - 2, 10)))

    def resizeEvent(self, event):
        self._cut()

    def sizeHint(self):
        hint = super().sizeHint()
        hint.setWidth(10)
        return hint
