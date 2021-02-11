"""Sizes in bytes, and how people write them."""
import re

UNITS = ["B", "KB", "MB", "GB", "TB", "PB"]


def show(size):
    """1536 -> '1.5 KB'. One decimal below 100, none from there on."""
    if size < 1024:
        return f"{size} B"
    unit, power = 1024, 1
    while power < len(UNITS) - 1 and size * 2 >= unit * 2047:
        unit, power = unit * 1024, power + 1
    tenths = (size * 20 + unit) // (unit * 2)
    if tenths >= 1000:
        return f"{(size * 2 + unit) // (unit * 2)} {UNITS[power]}"
    return f"{tenths // 10}.{tenths % 10} {UNITS[power]}"


def read(text):
    """'1.5 GB' -> 1610612736. A bare number is bytes."""
    found = re.fullmatch(r"\s*(\d+)(?:\.(\d+))?\s*([kmgtp]?)b?\s*", text, re.I)
    if not found:
        raise ValueError(f"not a size: {text!r}")
    whole, rest, letter = found[1], found[2] or "", found[3].upper()
    unit = 1024 ** " KMGTP".index(letter or " ")
    return int(whole + rest) * unit // 10 ** len(rest)
