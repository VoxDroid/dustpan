from dustpan import paths
from dustpan.app import jobs
from dustpan.app.worker import Job


def scan(backend, root=""):
    reports = []
    jobs.scan_job(backend, root or backend.home, not root, reports.append)
    return [find for finds in reports for find in finds]


def test_finds_arrive_through_the_callback(backend):
    assert len(scan(backend)) > 1000


def test_only_the_given_folder(backend, computer):
    finds = scan(backend, root=paths.join(computer.home, "code"))
    assert finds and all("\\code\\" in f.path for f in finds)


def test_job_runs_in_its_thread(qtbot, backend):
    job = Job(lambda emit: jobs.scan_job(backend, backend.home, True, emit))
    with qtbot.waitSignal(job.ended, timeout=30000):
        job.start()
    job.wait()


def test_a_broken_job_says_so(qtbot):
    job = Job(lambda emit: 1 / 0)
    with qtbot.waitSignal(job.failed) as signal:
        job.start()
    assert "division" in signal.args[0]
    job.wait()


def test_folders_that_cannot_be_looked_in(backend, computer):
    assert "belongs to Windows" in jobs.folder_problem(backend, "C:\\Windows")
    assert "application data" in jobs.folder_problem(backend, paths.join(computer.home, "AppData", "Local"))
    assert "no folder" in jobs.folder_problem(backend, paths.join(computer.home, "nothing"))
    assert "not a folder" in jobs.folder_problem(backend, "relative\\place")
    assert jobs.folder_problem(backend, paths.join(computer.home, "code")) == ""
