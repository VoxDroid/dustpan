"""Colours and the style sheet. This version of Dustpan is light only."""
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


LIGHT = Colors("#f4f4f1", "#ffffff", "#1c2422", "#5e6a67", "#dcddd7", "#c3c6be", "#f3f6f5", "#1d6b64",
               "#9a3b1e")


def color(value, alpha=255):
    out = QColor(value)
    if alpha != 255:
        out.setAlpha(alpha)
    return out


def font(size, weight=QFont.Weight.Normal):
    out = QFont("Segoe UI")
    out.setPixelSize(size)
    out.setWeight(weight)
    return out


def style(c):
    return f"""
QWidget {{ font-family: "Segoe UI"; font-size: 13px; color: {c.ink}; }}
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
QLineEdit {{ background: {c.sheet}; border: 1px solid {c.edge}; border-radius: 4px; padding: 6px 9px; min-height: 18px;
             selection-background-color: {c.ink}; selection-color: {c.paper}; }}
QLineEdit:focus {{ border: 2px solid {c.ink}; padding: 5px 8px; }}
QLineEdit:disabled {{ border-color: {c.line}; background: transparent; }}
QCheckBox {{ spacing: 8px; }}
QCheckBox::indicator {{ width: 14px; height: 14px; border: 1px solid {c.ink}; background: {c.sheet}; }}
QCheckBox::indicator:checked {{ background: {c.tape}; border: 3px solid {c.sheet}; outline: 1px solid {c.ink}; }}
QCheckBox:focus {{ text-decoration: underline; }}
QTableView, QListView {{ background: {c.sheet}; border: 1px solid {c.line}; outline: 0; }}
QTableView:focus, QListView:focus {{ border: 1px solid {c.tape}; }}
QHeaderView::section {{ background: {c.sheet}; color: {c.mid}; border: 0; border-bottom: 1px solid {c.line};
                        padding: 6px 8px; font-size: 12px; }}
QHeaderView::section:last {{ padding-right: 18px; }}
QHeaderView::down-arrow, QHeaderView::up-arrow {{ width: 8px; height: 8px; right: 4px; }}
QHeaderView::section:hover {{ color: {c.ink}; }}
QScrollBar:vertical {{ background: transparent; width: 12px; margin: 0; }}
QScrollBar::handle:vertical {{ background: #c5c9c2; border-radius: 4px; min-height: 36px; margin: 2px; }}
QScrollBar::handle:vertical:hover {{ background: #a3a9a0; }}
QScrollBar:horizontal {{ height: 0; }}
QScrollBar::add-line, QScrollBar::sub-line, QScrollBar::add-page, QScrollBar::sub-page {{ background: none; border: 0; height: 0; }}
QScrollArea#details {{ background: {c.sheet}; border: 1px solid {c.line}; }}
QScrollArea#details:focus {{ border: 1px solid {c.tape}; }}
QWidget#detailsBody {{ background: {c.sheet}; }}
QLabel#headline {{ font-size: 20px; font-weight: 600; }}
QLabel#title {{ font-size: 17px; font-weight: 600; }}
QLabel#muted {{ color: {c.mid}; }}
QLabel#section {{ color: {c.mid}; font-size: 11px; font-weight: 600; padding-top: 10px; }}
QLabel#warning {{ color: {c.warn}; }}
QProgressBar {{ background: {c.line}; border: 0; border-radius: 3px; max-height: 6px; min-height: 6px; }}
QProgressBar::chunk {{ background: {c.tape}; border-radius: 3px; }}
QToolTip {{ background: {c.sheet}; color: {c.ink}; border: 1px solid {c.edge}; padding: 4px; }}
QMenu {{ background: {c.sheet}; border: 1px solid {c.edge}; padding: 4px; }}
QMenu::item {{ padding: 5px 24px 5px 12px; }}
QMenu::item:selected {{ background: {c.wash}; }}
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
        app.setFont(font(13))
        app.setStyleSheet(style(c))
        self.changed.emit()
