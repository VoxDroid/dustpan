"""Understands which numbers somebody chose."""


def pick(text, count):
    """'1 3' -> [1, 3]. Raises ValueError for anything doubtful."""
    out = set()
    for word in text.replace(",", " ").split():
        if not (word.isascii() and word.isdigit()):
            raise ValueError(f"not a number: {word}")
        if not 1 <= int(word) <= count:
            raise ValueError(f"not in the list: {word}")
        out.add(int(word))
    return sorted(out)
