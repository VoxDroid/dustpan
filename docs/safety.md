# How dustpan keeps your files safe

When in doubt it leaves things alone. A folder that stays costs some space, a
folder that goes by mistake costs somebody's work.

## Before something is offered

1. A rule must know it, and the evidence the rule asks for must be there.
2. The path must be a plain full path on a built-in drive, at least two names
   deep, and must not be reached through a link, a junction, a short name like
   `PROGRA~1` or a drive made with `subst`.
3. It must not be, or hold, your user folder, Desktop, Documents, Downloads,
   Pictures, Music, Videos, the folder you are in, or dustpan itself.
4. It must not be inside Windows, installed programs, `ProgramData`, another
   user's folder, a OneDrive folder, `AppData` or a dot folder such as
   `.vscode`. A few rules are about one exact spot in there, and open only that.
5. All of it must be readable, without cloud files and without a git
   repository inside.
6. Git must not have files of it. Dustpan reads git's index itself. If it
   cannot understand the index, the folder stays.
7. There is no `.dustpan-keep` file above it or anywhere in it.

## Before something goes

Looking never changes anything. In the window, what you pick goes to a review
page first. It shows everything that would go and what stays after all, and
only its button moves something. Before anything is deleted for good, you type
the word `delete`. The page can only ask for what this review showed, and only
once.

On the command line `scan` cannot clean. `clean` lets you choose numbers, and
then you type words like `recycle 3`, with the number of things that go. There
is no option that answers for you.

Every item is looked at again right before it goes, with all of the checks
above. If a file was added, changed or removed since you saw the list, or if
another folder has taken its place, it stays.

## The Recycle Bin

Windows deletes for good, without a word, what does not fit in the bin.
Dustpan listens while Windows works and stops it when that would happen.

Every entry in the bin takes Windows a good part of a second. So ten or more
things from the temp folder first move into one new folder there, called
`dustpan` and a number, and that folder goes to the bin. If Windows says no,
everything moves back and each half is tried again, so one awkward file does
not keep the others. To restore them, restore that folder.

If something swapped places on the way into that folder and cannot go back,
the folder stays where it is, and dustpan says where. It never goes to the bin.

## Deleting for good

This, or `--permanent` on the command line, only works for rules marked *safe*. The folder gets another name
first (`.dustpan-` and some letters). Windows refuses that while a program has
a file in it open. Then every file that is named like a program or a library is
checked: when one is running or read-only, the old name comes back and the
folder stays whole. Links and junctions inside are removed as links; what they
point to is not touched.

If you stop it half-way, the rest is in that folder with the new name. It can
be deleted by hand.

## What it cannot know

- It knows the folder of OneDrive. Folders of other sync programs are only
  recognised by files that are still in the cloud.
- If CMake was once run in the wrong folder, what you saved there later looks
  like part of the build. That is one reason why such folders are *look first*.
- When the Recycle Bin is nearly full, a big item can push out older ones.
- If you put a file of your own into a build folder, dustpan sees a build
  folder. `cargo clean` would delete that file as well.
- A program you start straight from `target\release` has to be built again.
- Somebody who can change files while dustpan runs could swap a folder in the
  short time between the last look and the deletion. That is one reason why it
  refuses to run with administrator rights.
