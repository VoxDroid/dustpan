"""Windows paths as text. Nothing in here touches a disk."""
import ntpath


def tidy(path):
    """One spelling for a path: backslashes, no dots."""
    path = ntpath.normpath(path.replace("/", "\\"))
    return path


def join(folder, *names):
    return ntpath.join(folder, *names)


def name(path):
    return ntpath.basename(path)


def parent(path):
    return ntpath.dirname(path)
