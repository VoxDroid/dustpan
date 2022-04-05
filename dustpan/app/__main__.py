"""`python -m dustpan.app`"""
import sys


def main():
    from PyQt5.QtWidgets import QApplication

    app = QApplication(sys.argv[:1])

    from .. import places, windows
    from ..disk import Disk
    from .window import Window
    windows.show_cloud_files()
    window = Window(Disk(), places.from_system())
    window.show()
    return app.exec_()


if __name__ == "__main__":
    sys.exit(main())
