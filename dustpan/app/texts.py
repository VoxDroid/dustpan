"""The words on screen, in one place."""

APP = "Dustpan"
DEMO_TITLE = "Dustpan (demo: a made-up computer, nothing real is touched)"
HOME = "Your folder"


def number(count, one, many=""):
    return f"{count:,} {one if count == 1 else many or one + 's'}"


def status_done(things):
    return f"{number(things, 'thing')} found" if things else "Nothing found"
