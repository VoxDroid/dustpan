def test_the_demo_never_touches_the_real_disk(monkeypatch, scanned, backend):
    """Every way the engine has to move or delete a real file is made to fail loudly."""
    import os
    import shutil
    from dustpan import recycle, remove, windows

    def real(*args, **kwargs):
        raise AssertionError(f"the demo reached for the real disk: {args}")

    with monkeypatch.context() as patch:
        for module, names in ((os, ("rename", "replace", "remove", "unlink", "rmdir", "mkdir", "makedirs")),
                              (shutil, ("rmtree", "move")), (windows, ("delete",)),
                              (recycle, ("recycle", "_recycle")), (remove, ("remove", "_remove", "everything"))):
            for name in names:
                patch.setattr(module, name, real)
        cleaner = backend.cleaner()
        results = [cleaner.clean([find])[0] for i in scanned.session.items() for find in i.finds]
    went = sum(result.done for result in results)
    assert went > 1000 and went == len(results) - 1, [r.text for r in results if not r.done]


def test_the_demo_backend_holds_nothing_of_the_real_one(backend, computer):
    from dustpan.log import Log
    from dustpan.recycle import recycle
    from dustpan.remove import remove
    assert backend.disk is computer.disk and not isinstance(backend.log, Log)
    assert backend.recycle != recycle and backend.remove != remove
