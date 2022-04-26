from dustpan import paths
from dustpan.app import jobs


def scan(backend, root=""):
    return jobs.scan_job(backend, root or backend.home, not root)


def test_the_job_returns_what_it_found(backend):
    assert len(scan(backend)) > 1000


def test_only_the_given_folder(backend, computer):
    finds = scan(backend, root=paths.join(computer.home, "code"))
    assert finds and all("\\code\\" in f.path for f in finds)
