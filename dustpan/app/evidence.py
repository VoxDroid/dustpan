"""Why a thing was recognised."""


def checks(item):
    """What the engine made sure of before it offered this."""
    out = ["Git has no files of it", "No repository and no keep file inside", "No cloud files, nothing unreadable"]
    if item.rule.days:
        out.append(f"Unchanged for at least {item.rule.days} days")
    out.append("Looked at again right before it goes")
    return out
