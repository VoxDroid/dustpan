"""Small pieces that several views use."""
from PyQt5.QtWidgets import QPushButton


def primary(text):
    button = QPushButton(text)
    button.setProperty("primary", True)
    return button
