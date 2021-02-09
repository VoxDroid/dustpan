"""Sizes in bytes."""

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
