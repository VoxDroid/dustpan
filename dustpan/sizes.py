"""Sizes in bytes."""

UNITS = ["B", "KB", "MB", "GB", "TB", "PB"]


def show(size):
    """1536 -> '1.5 KB'. With one decimal."""
    if size < 1024:
        return f"{size} B"
    unit, power = 1024, 1
    while power < len(UNITS) - 1 and size >= unit * 1024:
        unit, power = unit * 1024, power + 1
    tenths = (size * 20 + unit) // (unit * 2)
    return f"{tenths // 10}.{tenths % 10} {UNITS[power]}"
