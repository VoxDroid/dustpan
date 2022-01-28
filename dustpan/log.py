"""Keeps a list of everything that was cleaned."""
import json
import os
import time

from . import paths


class Log:
    def __init__(self, folder):
        self.path = paths.join(folder, "history.jsonl")

    def add(self, how, finds, note=""):
        """Write a line for each find. Called before and after, so a crash leaves a trace."""
        os.makedirs(paths.parent(self.path), exist_ok=True)
        now = time.strftime("%Y-%m-%d %H:%M:%S")
        with open(self.path, "a", encoding="utf-8") as file:
            for find in finds:
                line = {"time": now, "how": how, "rule": find.rule.key, "path": find.path, "size": find.measure.size}
                if note:
                    line["note"] = note
                file.write(json.dumps(line, ensure_ascii=False) + "\n")
