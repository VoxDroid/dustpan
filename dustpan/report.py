"""Turns finds into text."""


def visible(text):
    """Show characters that hide or turn text around as codes."""
    return "".join(c if c.isprintable() else f"\\u{ord(c):04x}" for c in text)
