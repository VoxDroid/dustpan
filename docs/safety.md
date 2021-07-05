# How dustpan keeps your files safe

When in doubt it leaves things alone. A folder that stays costs some space, a
folder that goes by mistake costs somebody's work.

## Before something is offered

1. A rule must know it, and the evidence the rule asks for must be there.
2. The path must be a plain full path on a built-in drive, at least two names
   deep, and must not be reached through a link, a junction, a short name like
   `PROGRA~1` or a drive made with `subst`.
3. It must not be, or hold, your user folder, Desktop, Documents, Downloads,
   Pictures, Music, Videos, the folder you are in, or dustpan and Python
   themselves.
4. It must not be inside Windows, installed programs, `ProgramData`, another
   user's folder, a OneDrive folder, `AppData` or a dot folder such as
   `.vscode`. A few rules are about one exact spot in there, and open only that.
5. All of it must be readable, without cloud files and without a git
   repository inside.
6. Git must not have files of it. Dustpan reads git's index itself. If it
   cannot understand the index, the folder stays.
