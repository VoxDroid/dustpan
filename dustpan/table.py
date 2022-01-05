"""Plain text tables."""


def shorten(path, width):
    """Cut the middle out of a long path, keeping its end readable."""
    if len(path) <= width:
        return path
    head = max(3, (width - 3) // 3)
    return path[:head] + "..." + path[len(path) - (width - 3 - head):]


def columns(rows, right=()):
    """Line up rows of text. Columns in `right` are pushed to the right."""
    if not rows:
        return []
    widths = [max(len(row[i]) for row in rows) for i in range(len(rows[0]))]
    lines = []
    for row in rows:
        cells = [cell.rjust(w) if i in right else cell.ljust(w) for i, (cell, w) in enumerate(zip(row, widths))]
        lines.append("  ".join(cells).rstrip())
    return lines
