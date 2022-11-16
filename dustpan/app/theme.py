"""Colours and the style sheet. This version of Dustpan is light only."""
from PyQt6.QtGui import QColor, QFont, QPalette

WINDOW, SHEET, INK, MUTED, FAINT = "#f4f4f1", "#ffffff", "#1c2422", "#5e6a67", "#8a948f"
LINE, HOVER, CHOSEN, PICKED = "#dcddd7", "#f3f6f5", "#dbeae6", "#f0f7f5"
ACCENT, ACCENT_DOWN, WARN = "#1d6b64", "#15514c", "#9a3b1e"

# Flat colour for each kind of thing, for the column at the left.
LAYERS = {
    "rust": "#c4725a", "npm": "#5f8ea6", "venv": "#b5a54a", "cache": "#6ea58a", "temp": "#c4a772",
    "game": "#9c7399", "cmake": "#7f8d9c", "dotnet": "#777db5", "next": "#8f9893", "pyc": "#93a453",
    "dump": "#b06672", "setup": "#a58e7d",
}


def color(value):
    return QColor(value)


def font(size, bold=False):
    out = QFont("Segoe UI")
    out.setPixelSize(size)
    out.setWeight(QFont.Weight.DemiBold if bold else QFont.Weight.Normal)
    return out


def palette():
    out = QPalette()
    for role, value in (
        (QPalette.ColorRole.Window, WINDOW), (QPalette.ColorRole.WindowText, INK), (QPalette.ColorRole.Base, SHEET),
        (QPalette.ColorRole.AlternateBase, HOVER), (QPalette.ColorRole.Text, INK), (QPalette.ColorRole.Button, SHEET),
        (QPalette.ColorRole.ButtonText, INK), (QPalette.ColorRole.Highlight, ACCENT), (QPalette.ColorRole.HighlightedText, SHEET),
        (QPalette.ColorRole.ToolTipBase, SHEET), (QPalette.ColorRole.ToolTipText, INK), (QPalette.ColorRole.PlaceholderText, FAINT),
        (QPalette.ColorRole.Link, ACCENT),
    ):
        out.setColor(role, color(value))
    for role in (QPalette.ColorRole.Text, QPalette.ColorRole.ButtonText, QPalette.ColorRole.WindowText):
        out.setColor(QPalette.ColorGroup.Disabled, role, color(FAINT))
    return out


STYLE = f"""
QWidget {{ font-family: "Segoe UI"; font-size: 13px; }}
QPushButton {{ background: {SHEET}; border: 1px solid #c3c6be; border-radius: 4px; padding: 5px 14px; min-height: 18px; }}
QPushButton:hover {{ background: {HOVER}; border-color: #a5aaa1; }}
QPushButton:pressed {{ background: {LINE}; }}
QPushButton:focus {{ border: 2px solid {ACCENT}; padding: 4px 13px; }}
QPushButton:disabled {{ color: {FAINT}; background: {WINDOW}; border-color: {LINE}; }}
QPushButton[primary="true"] {{ background: {ACCENT}; color: white; border: 1px solid {ACCENT}; font-weight: 600; }}
QPushButton[primary="true"]:hover {{ background: {ACCENT_DOWN}; }}
QPushButton[primary="true"]:focus {{ border: 2px solid {INK}; padding: 4px 13px; }}
QPushButton[primary="true"]:disabled {{ background: #c9cfca; border-color: #c9cfca; color: #ffffff; }}
QLineEdit {{ background: {SHEET}; border: 1px solid #c3c6be; border-radius: 4px; padding: 5px 8px; min-height: 18px;
             selection-background-color: {ACCENT}; }}
QLineEdit:focus {{ border: 2px solid {ACCENT}; padding: 4px 7px; }}
QTableView, QListView {{ background: {SHEET}; border: 1px solid {LINE}; outline: 0; }}
QTableView:focus, QListView:focus {{ border: 1px solid {ACCENT}; }}
QHeaderView::section {{ background: {SHEET}; color: {MUTED}; border: 0; border-bottom: 1px solid {LINE};
                        padding: 6px 8px; font-size: 12px; }}
QHeaderView::section:last {{ padding-right: 18px; }}
QHeaderView::down-arrow, QHeaderView::up-arrow {{ width: 8px; height: 8px; right: 4px; }}
QHeaderView::section:hover {{ color: {INK}; }}
QScrollBar:vertical {{ background: transparent; width: 12px; margin: 0; }}
QScrollBar::handle:vertical {{ background: #c5c9c2; border-radius: 4px; min-height: 36px; margin: 2px; }}
QScrollBar::handle:vertical:hover {{ background: #a3a9a0; }}
QScrollBar:horizontal {{ height: 0; }}
QScrollBar::add-line, QScrollBar::sub-line, QScrollBar::add-page, QScrollBar::sub-page {{ background: none; border: 0; height: 0; }}
QScrollArea#details {{ background: {SHEET}; border: 1px solid {LINE}; }}
QScrollArea#details:focus {{ border: 1px solid {ACCENT}; }}
QWidget#detailsBody {{ background: {SHEET}; }}
QLabel#headline {{ font-size: 20px; font-weight: 600; }}
QLabel#title {{ font-size: 17px; font-weight: 600; }}
QLabel#muted {{ color: {MUTED}; }}
QLabel#section {{ color: {MUTED}; font-size: 11px; font-weight: 600; padding-top: 10px; }}
QLabel#warning {{ color: {WARN}; }}
QCheckBox {{ spacing: 6px; }}
QCheckBox:focus {{ color: {ACCENT}; text-decoration: underline; }}
QProgressBar {{ background: {LINE}; border: 0; border-radius: 3px; max-height: 6px; min-height: 6px; }}
QProgressBar::chunk {{ background: {ACCENT}; border-radius: 3px; }}
QToolTip {{ background: {SHEET}; color: {INK}; border: 1px solid #c3c6be; padding: 4px; }}
QMenu {{ background: {SHEET}; border: 1px solid #c3c6be; padding: 4px; }}
QMenu::item {{ padding: 5px 24px 5px 12px; }}
QMenu::item:selected {{ background: {CHOSEN}; }}
"""


def apply(app):
    app.setStyle("Fusion")
    app.setPalette(palette())
    app.setFont(font(13))
    app.setStyleSheet(STYLE)
