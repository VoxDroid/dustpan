"""The words on screen, in one place."""
from .. import sizes

APP = "Dustpan"
DEMO_TITLE = "Dustpan (demo: a made-up computer, nothing real is touched)"
EVERYTHING = "Your folder, with temp files, caches and downloads"

SAFE_HEADING = "Safe to clean"
SAFE_NOTE = "the tool that made it makes it again"
CHECK_HEADING = "Look first"
CHECK_NOTE = "only you know whether you still need it"

KIND_NAMES = {
    "rust-target": "Rust build", "cargo-elsewhere": "Rust build", "old-temp": "Temp files",
    "crash-dumps": "Crash dump", "old-installer": "Old installer", "npm-cache": "Download cache",
    "cargo-registry-cache": "Download cache", "cargo-registry-src": "Unpacked sources",
}

REASONS = {
    "rust-target": "Cargo.toml beside it, cargo's note inside",
    "cargo-elsewhere": "Signed by cargo, only cargo's folders",
    "node-modules": "Lock file beside it, install note inside",
    "next-build": "package.json beside it, build manifest inside",
    "python-venv": "pyvenv.cfg inside, requirements beside it",
    "python-bytecode": "Nothing in it but .pyc files",
    "python-tools": "Signed CACHEDIR.TAG inside",
    "old-temp": "In your temp folder, unused for a week",
    "unity-library": "A Unity project around it",
    "unreal-intermediate": "A .uproject file beside it",
    "cmake-build": "CMake's cache inside, sources elsewhere",
    "dotnet-obj": "Project file beside it, NuGet's note inside",
    "maven-target": "pom.xml beside it, Maven's folders inside",
    "npm-cache": "npm's own cache folder",
    "cargo-registry-cache": "cargo's registry, index beside it",
    "cargo-registry-src": "cargo's registry, index beside it",
    "crash-dumps": "A real minidump, over a week old",
    "old-installer": "A real installer, unused for 90 days",
}

GROUPS = {
    "old-temp": "{n} old temp files and folders", "python-bytecode": "{n} __pycache__ folders",
    "python-tools": "{n} Python tool caches", "crash-dumps": "{n} crash dumps",
}


def group_title(rule, count):
    return GROUPS.get(rule, "{n} small ones").format(n=f"{count:,}")


def number(count, one, many=""):
    return f"{count:,} {one if count == 1 else many or one + 's'}"


# Start, scanning and the states without a list.
START_HEAD = "Nothing has been looked at yet"
START_BODY = ("Scan reads folder names, sizes and dates, and the few files that show what made a folder. "
              "It changes nothing. What can go is listed with the reason for it.\n\n"
              "With the folder field empty it looks through your user folder, the temp folder, crash dumps, "
              "download caches and old installers in Downloads.")
SCANNING_HEAD = "Looking"
SCANNING_BODY = "Things appear here as soon as they are recognised."
EMPTY_HEAD = "Nothing to clean here"
EMPTY_BODY = ("No folder here has the evidence a rule asks for. That is a normal answer: "
              "a name alone is never enough.")
STOPPED_EMPTY_HEAD = "Stopped before anything was found"
STOPPED_EMPTY_BODY = "Press F5 to look again."
FILTER_EMPTY_HEAD = "Nothing matches the filter"
FILTER_EMPTY_BODY = "Press Esc to clear it."
ERROR_HEAD = "Cannot look in that folder"
OWN_FOLDER = "Scan my own folder instead"


def small_only(count, size):
    return f"Only small things here: {number(count, 'thing')}, {sizes.show(size)} in all."


def not_a_folder(path):
    return f"{path} is not a folder on a drive of this computer. Give a full path, like C:\\Users\\name\\code."


def refused(path, why):
    return f"Dustpan does not look in {path}: it {why}." if why.startswith(("belongs", "holds")) else \
        f"Dustpan does not look in {path}: it is {why}."


def gone(path):
    return f"There is no folder {path}. It may have been moved, renamed or removed."


def unreadable(path, why):
    return f"{path} cannot be read: {why}."


def status_scanning(folders, things, size):
    return f"Looked in {number(folders, 'folder')}, found {number(things, 'thing')}, {sizes.show(size)}"


def status_done(folders, things, size, seconds, stopped):
    head = "Stopped. " if stopped else ""
    if not things:
        return f"{head}Looked in {number(folders, 'folder')}, nothing found"
    return f"{head}{number(things, 'thing')}, {sizes.show(size)}, from {number(folders, 'folder')} in {seconds:.1f} s"


def hidden(count, size):
    return f"Show {number(count, 'small thing')} ({sizes.show(size)})"


def picked(count, size):
    return f"{number(count, 'thing')}, {sizes.show(size)}" if count else "Nothing picked"


# Review, cleaning, results.
ADMIN = ("Dustpan is running with administrator rights and will not clean like that. Nothing it cleans needs them. "
         "Close it and start it normally.")
TO_BIN = "To the Recycle Bin"
TO_BIN_NOTE = "can be restored"
FOR_GOOD = "Deleted for good"
FOR_GOOD_NOTE = "cannot be restored"
PERMANENT = "Delete the safe ones for good"
CONFIRM_HEAD = "Delete for good?"
NOT_TRIED = "not tried, you stopped it"
MOVED_HEADING = "Not where it was: have a look"


def review_head(plan):
    return f"{number(len(plan.items), 'thing')}, {sizes.show(plan.size)}"


def review_button(plan):
    if not plan.for_good:
        return f"Move {sizes.show(plan.size)} to the Recycle Bin"
    if not plan.to_bin:
        return f"Delete {sizes.show(plan.size)} for good"
    return "Recycle and delete"


def confirm_body(plan):
    items = plan.for_good
    size = sum(item.size for item in items)
    return (f"{number(sum(i.count for i in items), 'thing')}, {sizes.show(size)}, "
            "will be deleted without going to the Recycle Bin. There is no way to get them back except to "
            "build or download them again.")


def confirm_button(plan):
    return f"Delete {number(sum(i.count for i in plan.for_good), 'thing')} for good"


def working(done, total, forever):
    return f"{'Deleting' if forever else 'Recycling'} {done + 1:,} of {total:,}"


def result_head(went, stayed, moved=0):
    """`stayed` are those still where they were, `moved` are not done and not there either."""
    if moved:
        parts = [f"{count:,} {what}" for count, what in ((went, "went"), (stayed, "stayed"), (moved, "to look at")) if count]
        return ", ".join(parts)
    if not stayed:
        return f"All {went:,} went" if went > 1 else "It went"
    if not went:
        return "Nothing went"
    return f"{went:,} went, {stayed:,} stayed"


def result_body(binned, freed, stayed, moved=0):
    parts = []
    if moved:      # first: it is what must not be missed
        where = "thing is not where it was" if moved == 1 else "things are not where they were"
        parts.append(f"{moved:,} {where}: see the top of the list.")
    if binned:
        parts.append(f"{sizes.show(binned)} are in the Recycle Bin. Empty it to get the space back.")
    if freed:
        parts.append(f"{sizes.show(freed)} are free again.")
    if stayed and not moved:
        parts.append("What stayed is where it was, with the reason beside it.")
    return " ".join(parts)


def outcome(text, done):
    if done:
        return "In the Recycle Bin" if text == "recycled" else "Deleted"
    return "Stayed: " + text


def stayed(why):
    return why[:1].upper() + why[1:]


def log_note(path, demo):
    if demo:
        return "This was the made-up computer. Nothing on a real disk was touched."
    return f"What was cleaned or tried is listed in {path}"


def rebuild(rule):
    """How to get it back, as a sentence; commands stay as they are typed."""
    text = rule.rebuild
    return text[0].upper() + text[1:] if text.split()[0] in ("from", "download", "open", "the") else text

CACHES_HEADING = "Not cleaned by Dustpan"
CACHES_NOTE = "these have a command of their own"
TAB_CAN = "What can go"
TAB_DRIVE = "What fills the drive"
PAN_CLEAR = "Empty the pan"
PICK_SAFE = "Pick all safe"
REVIEW = "Review before it goes"
BACK = "Back to the list"
REVIEW_NOTE = "Nothing has happened yet. Space takes a thing out of the pan again."
NO_GO_BACK = "No, go back"
THEMES = {"system": "Theme: Windows", "light": "Theme: light", "dark": "Theme: dark"}

DRIVE_START_HEAD = "The drive has not been added up yet"
DRIVE_START_BODY = ("This reads every folder of the drive and adds up the sizes, also of places that "
                    "Dustpan never cleans. It changes nothing.")
DRIVE_START_BUTTON = "Add it up"
DRIVE_WORKING_HEAD = "Adding up"
DRIVE_STOPPED_HEAD = "Stopped before the end"
DRIVE_STOPPED_BODY = "The sizes are only known once every folder has been read."

CATEGORY_NAMES = {
    "video": "video", "picture": "pictures", "audio": "sound", "document": "documents", "vm": "virtual machines",
    "program": "programs", "system": "Windows", "appdata": "application data", "code": "projects",
    "other": "other files", "free": "nothing", "unseen": "not counted",
}


def drive_sub(folder, category, going):
    head = f"Folder, mostly {CATEGORY_NAMES[category]}" if folder else CATEGORY_NAMES[category].capitalize()
    return f"{head}   {sizes.show(going)} of it can go" if going else head


def smaller(count):
    return f"{number(count, 'smaller thing')}, and files under 1 MB"


def free_of(free, total):
    return f"{sizes.show(free)} free of {sizes.show(total)}"


def share(size, total):
    part = 100 * size / total if total else 0
    return "under 1 % of the drive" if part < 1 else f"{part:.0f} % of the drive"
