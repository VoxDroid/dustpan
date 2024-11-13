"""Paper and ink, light and dark, and the orange of marking tape for what is picked."""
from dataclasses import dataclass

from PyQt6.QtCore import QObject, Qt, pyqtSignal
from PyQt6.QtGui import QColor, QFont, QPalette
from PyQt6.QtWidgets import QApplication

TAPE_INK = "#160600"    # words on tape


@dataclass(frozen=True)
class Colors:
    dark: bool
    paper: str
    sheet: str
    ink: str
    mid: str
    line: str
    edge: str       # borders that must be seen: fields, buttons
    wash: str       # the row under the pointer
    tape: str
    warn: str
    hatch: str      # the ink of the rock patterns
    pan: str
    pan_ink: str
    pan_mid: str
    pigments: dict


KINDS = ("rust", "npm", "venv", "cache", "temp", "game", "cmake", "dotnet", "next", "pyc", "dump", "setup",
         "video", "picture", "audio", "document", "vm", "program", "system", "appdata", "code", "other",
         "unseen", "free", "tool")
_LIGHT = ("#dd9a86 #9fc3d3 #dcd08a #a5cdb9 #e4cfa4 #cbaecb #bcc6cf #aeb4de #c9cfcb #c6d293 #dca6ae #d5c3b6 "
          "#c99ab2 #cbaecb #a5cdb9 #dcd08a #aeb4de #9fc3d3 #bcc6cf #e4cfa4 #c6d293 #c9cfcb #d4d9d7 #eef2f1 #c9cfcb")
_DARK = ("#8c4a3c #3d5f73 #7d7434 #456b5c #8a7350 #6d4d6a #5a6470 #4d5288 #5d6460 #6f7a3f #7a3f4a #7c6a5f "
         "#7b4763 #6d4d6a #456b5c #7d7434 #4d5288 #3d5f73 #5a6470 #8a7350 #6f7a3f #5d6460 #333d40 #141c1f #5d6460")

LIGHT = Colors(False, "#e7ebea", "#f3f6f5", "#14211f", "#4f5f5c", "#c2ccc9", "#8b9996", "#dde3e1", "#ff4d12",
               "#a5320a", "#8014211f", "#14211f", "#eef2f1", "#a7b5b2", dict(zip(KINDS, _LIGHT.split())))
DARK = Colors(True, "#10171a", "#161f22", "#e3ebe8", "#93a4a1", "#2b383b", "#566669", "#1b2528", "#ff6a33",
              "#ff9d78", "#66e6eeeb", "#e3ebe8", "#10171a", "#4f5f5c", dict(zip(KINDS, _DARK.split())))


def color(value, alpha=255):
    out = QColor(value)
    if alpha != 255:
        out.setAlpha(alpha)
    return out


def font(size, width=100, weight=QFont.Weight.Normal):
    """Bahnschrift at a pixel size; width 75 is condensed, 87 semi-condensed."""
    out = QFont("Bahnschrift")
    out.setPixelSize(size)
    out.setStretch(width)
    out.setWeight(weight)
    return out


def style(c):
    return f"""
QWidget {{ font-family: "Bahnschrift"; font-size: 14px; color: {c.ink}; }}
QMainWindow, QWidget#paper {{ background: {c.paper}; }}
QWidget#header {{ background: {c.paper}; border-bottom: 1px solid {c.line}; }}
QWidget#bar {{ background: {c.paper}; border-bottom: 1px solid {c.line}; }}
QFrame#side {{ background: {c.sheet}; border: 0; border-left: 1px solid {c.line}; }}
QWidget#sheet {{ background: {c.sheet}; }}
QPushButton {{ background: transparent; border: 1px solid {c.edge}; padding: 6px 14px; min-height: 18px; }}
QPushButton:hover {{ background: {c.wash}; border-color: {c.ink}; }}
QPushButton:pressed {{ background: {c.line}; }}
QPushButton:focus {{ border: 2px solid {c.ink}; padding: 5px 13px; }}
QPushButton:disabled {{ color: {c.mid}; border-color: {c.line}; }}
QPushButton[main="true"] {{ background: {c.tape}; border: 2px solid {c.tape}; color: {TAPE_INK}; font-weight: 600; padding: 5px 16px; }}
QPushButton[main="true"]:hover {{ background: {c.tape}; border-color: {c.ink}; }}
QPushButton[main="true"]:focus {{ border-color: {c.ink}; }}
QPushButton[main="true"]:disabled {{ background: transparent; border: 1px solid {c.line}; color: {c.mid}; padding: 6px 17px; }}
QPushButton[quiet="true"] {{ border-color: transparent; color: {c.mid}; padding: 6px 10px; }}
QPushButton[quiet="true"]:hover {{ color: {c.ink}; border-color: {c.line}; }}
QPushButton[quiet="true"]:focus {{ border-color: {c.ink}; padding: 5px 9px; }}
QPushButton[here="true"], QPushButton[here="true"]:disabled {{ color: {c.ink}; font-size: 18px; font-weight: 600; border-color: transparent; }}
QPushButton[tab="true"] {{ border: 0; border-bottom: 3px solid transparent; color: {c.mid}; padding: 16px 2px 13px 2px; font-size: 15px; }}
QPushButton[tab="true"]:hover {{ background: transparent; color: {c.ink}; }}
QPushButton[tab="true"]:checked {{ color: {c.ink}; border-bottom-color: {c.ink}; }}
QPushButton[tab="true"]:focus {{ background: {c.wash}; padding: 16px 2px 13px 2px; }}
QWidget#pan {{ background: {c.pan}; }}
QWidget#pan QLabel {{ color: {c.pan_ink}; }}
QWidget#pan QLabel#panMuted {{ color: {c.pan_mid}; }}
QWidget#pan QPushButton {{ color: {c.pan_ink}; border-color: {c.pan_mid}; }}
QWidget#pan QPushButton:hover {{ background: transparent; border-color: {c.pan_ink}; }}
QWidget#pan QPushButton:focus {{ border: 2px solid {c.pan_ink}; }}
QWidget#pan QPushButton[main="true"] {{ color: {TAPE_INK}; border: 2px solid {c.tape}; }}
QWidget#pan QPushButton[main="true"]:focus {{ border-color: {c.pan_ink}; }}
QWidget#pan QPushButton:disabled, QWidget#pan QPushButton[main="true"]:disabled {{ background: transparent; border: 1px solid {c.pan_mid}; color: {c.pan_mid}; padding: 6px 17px; }}
QLineEdit {{ background: {c.sheet}; border: 1px solid {c.edge}; padding: 6px 9px; min-height: 18px;
             selection-background-color: {c.ink}; selection-color: {c.paper}; }}
QLineEdit:focus {{ border: 2px solid {c.ink}; padding: 5px 8px; }}
QLineEdit:disabled {{ border-color: {c.line}; background: transparent; }}
QCheckBox {{ spacing: 8px; }}
QCheckBox::indicator {{ width: 14px; height: 14px; border: 1px solid {c.ink}; background: {c.sheet}; }}
QCheckBox::indicator:checked {{ background: {c.tape}; border: 3px solid {c.sheet}; outline: 1px solid {c.ink}; }}
QCheckBox:focus {{ text-decoration: underline; }}
QListView {{ background: {c.paper}; border: 0; outline: 0; }}
QScrollArea {{ background: transparent; border: 0; }}
QScrollBar:vertical {{ background: transparent; width: 12px; margin: 0; }}
QScrollBar::handle:vertical {{ background: {c.line}; min-height: 40px; margin: 2px 3px; }}
QScrollBar::handle:vertical:hover {{ background: {c.edge}; }}
QScrollBar::add-line, QScrollBar::sub-line, QScrollBar::add-page, QScrollBar::sub-page {{ background: none; border: 0; height: 0; }}
QProgressBar {{ background: {c.line}; border: 0; max-height: 4px; min-height: 4px; }}
QProgressBar::chunk {{ background: {c.ink}; }}
QToolTip {{ background: {c.sheet}; color: {c.ink}; border: 1px solid {c.ink}; padding: 5px 7px; }}
QMenu {{ background: {c.sheet}; border: 1px solid {c.ink}; padding: 4px; }}
QMenu::item {{ padding: 6px 26px 6px 12px; }}
QMenu::item:selected {{ background: {c.wash}; }}
QLabel#wordmark {{ font-family: "Bahnschrift"; font-size: 22px; font-weight: 600; }}
QLabel#headline {{ font-size: 30px; font-weight: 500; }}
QLabel#title {{ font-size: 24px; font-weight: 500; }}
QLabel#big {{ font-size: 21px; }}
QLabel#rebuild {{ font-size: 17px; }}
QLabel#muted {{ color: {c.mid}; }}
QLabel#section {{ color: {c.mid}; font-size: 13px; font-weight: 600; margin-left: -2px; padding-top: 12px; }}
QLabel#warning {{ color: {c.warn}; }}
"""


class Theme(QObject):
    """Follows Windows unless somebody chose light or dark."""

    changed = pyqtSignal()
    MODES = ("system", "light", "dark")

    def __init__(self, mode="system"):
        super().__init__()
        self.mode, self.colors = mode if mode in self.MODES else "system", LIGHT
        QApplication.styleHints().colorSchemeChanged.connect(lambda scheme: self.apply())

    def set_mode(self, mode):
        self.mode = mode
        self.apply()

    def next_mode(self):
        self.set_mode(self.MODES[(self.MODES.index(self.mode) + 1) % len(self.MODES)])

    def apply(self):
        app, hints = QApplication.instance(), QApplication.styleHints()
        schemes = {"light": Qt.ColorScheme.Light, "dark": Qt.ColorScheme.Dark}
        # Also turns the title bar Windows draws.
        hints.blockSignals(True)
        hints.setColorScheme(schemes.get(self.mode, Qt.ColorScheme.Unknown))
        hints.blockSignals(False)
        dark = self.mode == "dark" or self.mode == "system" and hints.colorScheme() == Qt.ColorScheme.Dark
        c = self.colors = DARK if dark else LIGHT
        palette = QPalette()
        role = QPalette.ColorRole
        for which, value in ((role.Window, c.paper), (role.WindowText, c.ink), (role.Base, c.sheet), (role.Text, c.ink),
                             (role.Button, c.sheet), (role.ButtonText, c.ink), (role.Highlight, c.ink),
                             (role.HighlightedText, c.paper), (role.PlaceholderText, c.mid), (role.ToolTipBase, c.sheet),
                             (role.ToolTipText, c.ink), (role.Link, c.ink)):
            palette.setColor(which, color(value))
        app.setStyle("Fusion")
        app.setPalette(palette)
        app.setFont(font(14))
        app.setStyleSheet(style(c))
        self.changed.emit()
