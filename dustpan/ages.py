"""Ages: how long ago something changed."""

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
