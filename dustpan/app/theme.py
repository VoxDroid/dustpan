"""Paper and ink, and the orange of marking tape for what is picked."""
from dataclasses import dataclass

from PyQt6.QtCore import QObject, pyqtSignal
from PyQt6.QtGui import QColor, QFont, QPalette
from PyQt6.QtWidgets import QApplication

TAPE_INK = "#ffffff"    # words on the accent

# Flat colour for each kind of thing, for the column at the left.
LAYERS = {
    "rust": "#c4725a", "npm": "#5f8ea6", "venv": "#b5a54a", "cache": "#6ea58a", "temp": "#c4a772",
    "game": "#9c7399", "cmake": "#7f8d9c", "dotnet": "#777db5", "next": "#8f9893", "pyc": "#93a453",
    "dump": "#b06672", "setup": "#a58e7d",
}


@dataclass(frozen=True)
class Colors:
    paper: str
    sheet: str
    ink: str
    mid: str
    line: str
    edge: str       # borders that must be seen: fields, buttons
    wash: str       # the row under the pointer
    tape: str
    warn: str


LIGHT = Colors("#e7ebea", "#f3f6f5", "#14211f", "#4f5f5c", "#c2ccc9", "#8b9996", "#dde3e1", "#1d6b64",
               "#a5320a")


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
QWidget#bar {{ background: {c.paper}; border-bottom: 1px solid {c.line}; }}
QPushButton {{ background: transparent; border: 1px solid {c.edge}; border-radius: 4px; padding: 6px 14px; min-height: 18px; }}
QPushButton:hover {{ background: {c.wash}; border-color: {c.ink}; }}
QPushButton:pressed {{ background: {c.line}; }}
QPushButton:focus {{ border: 2px solid {c.ink}; padding: 5px 13px; }}
QPushButton:disabled {{ color: {c.mid}; border-color: {c.line}; }}
QPushButton[main="true"] {{ background: {c.tape}; border: 2px solid {c.tape}; color: {TAPE_INK}; font-weight: 600; padding: 5px 16px; }}
QPushButton[main="true"]:hover {{ background: {c.tape}; border-color: {c.ink}; }}
QPushButton[main="true"]:focus {{ border-color: {c.ink}; }}
QPushButton[main="true"]:disabled {{ background: transparent; border: 1px solid {c.line}; color: {c.mid}; padding: 6px 17px; }}
QScrollArea#details {{ background: {c.sheet}; border: 1px solid {c.line}; }}
QScrollArea#details:focus {{ border: 1px solid {c.ink}; }}
QWidget#detailsBody {{ background: {c.sheet}; }}
QTableView {{ background: {c.sheet}; border: 1px solid {c.line}; outline: 0; }}
QTableView:focus {{ border: 1px solid {c.ink}; }}
QHeaderView::section {{ background: {c.sheet}; color: {c.mid}; border: 0; border-bottom: 1px solid {c.line};
                        padding: 6px 8px; font-size: 12px; }}
QHeaderView::section:last {{ padding-right: 18px; }}
QLineEdit {{ background: {c.sheet}; border: 1px solid {c.edge}; border-radius: 4px; padding: 6px 9px; min-height: 18px;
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
QScrollBar::handle:vertical {{ background: {c.line}; border-radius: 3px; min-height: 40px; margin: 2px 3px; }}
QScrollBar::handle:vertical:hover {{ background: {c.edge}; }}
QScrollBar::add-line, QScrollBar::sub-line, QScrollBar::add-page, QScrollBar::sub-page {{ background: none; border: 0; height: 0; }}
QProgressBar {{ background: {c.line}; border: 0; max-height: 4px; min-height: 4px; }}
QProgressBar::chunk {{ background: {c.ink}; }}
QToolTip {{ border-radius: 3px; background: {c.sheet}; color: {c.ink}; border: 1px solid {c.ink}; padding: 5px 7px; }}
QMenu {{ background: {c.sheet}; border: 1px solid {c.ink}; padding: 4px; }}
QMenu::item {{ padding: 6px 26px 6px 12px; }}
QMenu::item:selected {{ background: {c.wash}; }}
QLabel#headline {{ font-size: 30px; font-weight: 500; }}
QLabel#title {{ font-size: 24px; font-weight: 500; }}
QLabel#big {{ font-size: 21px; }}
QLabel#muted {{ color: {c.mid}; }}
QLabel#section {{ color: {c.mid}; font-size: 13px; font-weight: 600; margin-left: -2px; padding-top: 12px; }}
QLabel#warning {{ color: {c.warn}; }}
"""


class Theme(QObject):
    """The colours everything is painted with, and the style sheet made from them."""

    changed = pyqtSignal()

    def __init__(self):
        super().__init__()
        self.colors = LIGHT

    def apply(self):
        app, c = QApplication.instance(), self.colors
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
