"""Lets `python -m dustpan` start the program."""
import sys

from .cli import main

sys.exit(main())
