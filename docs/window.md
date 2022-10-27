# How the window is put together

`dustpan/` is the engine. `dustpan/app/` is the window, and `dustpan/demo.py`
the made-up computer.

The app never removes anything itself. It builds a `Cleaner` and hands it what
was reviewed. The engine got two small additions for this, and no decision
changed:

- `scan` and `scan_homes` take `found` and `cancelled`, so that things appear
  while the scan runs and Stop can end it.
- `Cleaner` takes `together`, the part that moves many small things through one
  folder. The made-up computer brings its own, so that in demo mode no code
  that moves real files is involved at all. That is decided when the program
  builds its `Backend`, not by a test before each deletion.

Stop also has to work while one large folder is being measured. For that the
scan reads through a disk that gives up as soon as it is asked to stop.

Anything that takes time runs in a worker thread and reports a few times a
second. Closing the window stops a scan at once. While cleaning, it lets the
thing it is on finish first and reports the rest as not tried. Many small
things from one folder count as one thing there, as they do in the engine.
