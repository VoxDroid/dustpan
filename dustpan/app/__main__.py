"""`python -m dustpan.app`"""
import sys


def main():
    from PyQt5.QtWidgets import QApplication

    app = QApplication(sys.argv[:1])

    from . import backend
    from .window import Window
    window = Window(backend.real())
    window.show()
    return app.exec_()


if __name__ == "__main__":
    sys.exit(main())
