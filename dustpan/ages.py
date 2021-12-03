"""Ages: how long ago something changed."""
import re

HOUR = 3600
DAY = 24 * HOUR


def show(seconds):
    """A rough age, rounded down: '5 hours', '3 days', '2 years'."""
    if seconds < HOUR:
        return "just now"
    for unit, word in ((365 * DAY, "year"), (30 * DAY, "month"), (DAY, "day"), (HOUR, "hour")):
        if seconds >= unit:
            count = int(seconds // unit)
            return f"{count} {word}{'' if count == 1 else 's'}"


def read(text):
    """'2w' -> 14 days. Takes d, w, m and y; a bare number is days."""
    found = re.fullmatch(r"\s*(\d+)\s*([dwmy]?)\s*", text, re.I)
    if not found:
        raise ValueError(f"not an age: {text!r}")
    return int(found[1]) * {"": 1, "d": 1, "w": 7, "m": 30, "y": 365}[found[2].lower()]


def ago(seconds):
    age = show(seconds)
    return age if age == "just now" else age + " ago"
