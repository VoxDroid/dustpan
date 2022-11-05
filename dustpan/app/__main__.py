"""`python -m dustpan.app`"""
import argparse
import os
import sys


def parse(argv):
    parser = argparse.ArgumentParser(prog="python -m dustpan.app", description="Dustpan in a window.")
    parser.add_argument("--demo", action="store_true", help="work on a made-up computer; the real one is not touched")
    parser.add_argument("--shot", metavar="FILE", help="render one state of the demo window to a PNG and leave")
    parser.add_argument("--state", default="results", help="which state --shot renders")
    parser.add_argument("--scale", type=float, default=1.0, help="display scale for --shot, like 1.5")
    return parser.parse_args(argv)


def main(argv=None):
    args = parse(argv)
    if args.shot:
        # Set before Qt starts: the picture must not depend on this computer's display.
        os.environ["QT_ENABLE_HIGHDPI_SCALING"] = "0"
        os.environ["QT_SCALE_FACTOR"] = str(args.scale)
        os.environ["QT_FONT_DPI"] = "96"

    from PyQt5.QtCore import Qt
    from PyQt5.QtWidgets import QApplication, QMessageBox

    from . import theme
    from .icon import app_icon

    if not args.shot:
        QApplication.setAttribute(Qt.AA_EnableHighDpiScaling)
        QApplication.setHighDpiScaleFactorRoundingPolicy(Qt.HighDpiScaleFactorRoundingPolicy.PassThrough)
    QApplication.setAttribute(Qt.AA_UseHighDpiPixmaps)
    app = QApplication(sys.argv[:1])
    theme.apply(app)
    app.setWindowIcon(app_icon())

    if args.shot:
        from .shots import STATES, take
        if args.state not in STATES:
            raise SystemExit("--state is one of: " + ", ".join(STATES))
        take(args.state, args.shot)
        return 0

    from . import backend
    from .window import Window
    try:
        chosen = backend.demo() if args.demo else backend.real()
    except Exception as error:      # no window yet, so say it in a box
        QMessageBox.critical(None, "Dustpan", f"Dustpan cannot start: {error}")
        return 1
    window = Window(chosen)
    window.show()
    return app.exec_()


if __name__ == "__main__":
    sys.exit(main())
