"""Holds Ctrl+C back while something must not be cut in half."""
import signal
import threading


class Held:
    """Inside `with Held() as held`, Ctrl+C only sets `held.stopped`."""

    def __init__(self):
        self.stopped, self._before = False, None

    def _stop(self, *_):
        self.stopped = True

    def __enter__(self):
        # Only the main thread is ever interrupted by Ctrl+C.
        if threading.current_thread() is threading.main_thread():
            self._before = signal.signal(signal.SIGINT, self._stop)
        return self

    def __exit__(self, *_):
        if self._before is not None:
            signal.signal(signal.SIGINT, self._before)
