"""Keeps a list of everything that was cleaned."""
import json
import os
import time

from . import paths


class Log:
    def __init__(self, folder):
        self.path = paths.join(folder, "history.jsonl")

    def add(self, how, find, note=""):
        """Write one line. Called before and after, so a crash leaves a trace."""
        os.makedirs(paths.parent(self.path), exist_ok=True)
        line = {"time": time.strftime("%Y-%m-%d %H:%M:%S"), "how": how, "rule": find.rule.key,
                "path": find.path, "size": find.measure.size}
        if note:
            line["note"] = note
        with open(self.path, "a", encoding="utf-8") as file:
            file.write(json.dumps(line, ensure_ascii=False) + "\n")

    def lines(self):
        try:
            with open(self.path, encoding="utf-8") as file:
                return [json.loads(line) for line in file if line.strip()]
        except FileNotFoundError:
            return []
