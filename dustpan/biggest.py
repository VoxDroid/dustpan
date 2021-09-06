"""What takes the most space, whether it can be cleaned or not."""
from .measure import measure


def folders(disk, root):
    """[(Entry, Measure)] for everything directly in `root`, biggest first."""
    out = [(item, measure(disk, item)) for item in disk.listing(root)]
    return sorted(out, key=lambda pair: (-pair[1].size, pair[0].name.lower()))
