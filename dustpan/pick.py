"""Understands which numbers somebody chose."""


def pick(text, count):
    """'1 3-5' -> [1, 3, 4, 5]. Raises ValueError for anything doubtful."""
    out = set()
    for word in text.replace(",", " ").split():
        first, dash, last = word.partition("-")
        if not (first.isascii() and first.isdigit()) or dash and not (last.isascii() and last.isdigit()):
            raise ValueError(f"not a number: {word}")
        low, high = int(first), int(last) if dash else int(first)
        if not 1 <= low <= high <= count:
            raise ValueError(f"not in the list: {word}")
        out.update(range(low, high + 1))
    return sorted(out)
