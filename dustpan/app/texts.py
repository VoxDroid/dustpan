"""The words on screen, in one place."""

APP = "Dustpan"
HOME = "Your folder"


def number(count, one, many=""):
    return f"{count:,} {one if count == 1 else many or one + 's'}"


def status_done(things):
    return f"{number(things, 'thing')} found" if things else "Nothing found"
