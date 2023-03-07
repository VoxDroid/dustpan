from dustpan import paths
from dustpan.app import jobs
from dustpan.app.worker import Job


def scan(backend, cancelled=lambda: False, root=""):
    reports = []
    end = jobs.scan_job(backend, root or backend.home, not root, reports.append, cancelled)
    return [find for finds, _ in reports for find in finds], end


def test_finds_arrive_through_the_callback(backend):
    finds, end = scan(backend)
    assert len(finds) > 1000 and not end.stopped and end.folders > 100
    assert [cache.title for cache, _ in end.caches][0] == "pnpm store"


def test_only_the_given_folder(backend, computer):
    finds, end = scan(backend, root=paths.join(computer.home, "code"))
    assert finds and all("\\code\\" in f.path for f in finds) and end.caches == ()


def test_cancel_reaches_into_a_long_measurement(backend, computer):
    calls = []
    listing = computer.disk.listing

    def counted(folder):
        calls.append(folder)
        return listing(folder)

    computer.disk.listing = counted
    finds, end = scan(backend, cancelled=lambda: len(calls) >= 20)
    assert end.stopped and len(calls) == 20


def test_job_runs_in_its_thread_and_can_be_cancelled(qtbot, backend):
    job = Job(lambda emit, cancelled: jobs.scan_job(backend, backend.home, True, emit, cancelled))
    job.cancel()
    with qtbot.waitSignal(job.ended, timeout=30000) as signal:
        job.start()
    assert signal.args[0].stopped
    job.wait()


def test_a_broken_job_says_so(qtbot):
    job = Job(lambda emit, cancelled: 1 / 0)
    with qtbot.waitSignal(job.failed) as signal:
        job.start()
    assert "division" in signal.args[0]
    job.wait()


def test_stop_and_close_while_busy(qtbot, window, computer):
    import time
    listing = computer.disk.listing
    computer.disk.listing = lambda folder: time.sleep(0.01) or listing(folder)
    window.scan()
    assert window.bars.scan.text() == "Stop"
    window.stop()
    qtbot.waitUntil(lambda: window.job is None, timeout=300000)
    assert window.end.stopped and window.bars.scan.text() == "Scan"
    window.scan()
    job = window.job
    window.close()
    assert job.isFinished()


def test_folders_that_cannot_be_looked_in(backend, computer):
    assert "belongs to Windows" in jobs.folder_problem(backend, "C:\\Windows")
    assert "application data" in jobs.folder_problem(backend, paths.join(computer.home, "AppData", "Local"))
    assert "no folder" in jobs.folder_problem(backend, paths.join(computer.home, "nothing"))
    assert "not a folder" in jobs.folder_problem(backend, "relative\\place")
    assert jobs.folder_problem(backend, paths.join(computer.home, "code")) == ""


def test_the_drive_is_added_up_and_can_be_stopped(backend):
    reports = []
    top = jobs.tree_job(backend, backend.drive_root, reports.append, lambda: False)
    assert top.size > 0 and reports
    assert jobs.tree_job(backend, backend.drive_root, reports.append, lambda: True) is None
