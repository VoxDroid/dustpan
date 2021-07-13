import os
import tempfile
import unittest

from dustpan import settings
from tests.fake import places


class SettingsTest(unittest.TestCase):
    def setUp(self):
        folder = tempfile.TemporaryDirectory()
        self.addCleanup(folder.cleanup)
        self.places = places()
        self.places.local = folder.name

    def leave(self, text):
        os.makedirs(settings.folder(self.places), exist_ok=True)
        with open(os.path.join(settings.folder(self.places), "leave.txt"), "w", encoding="utf-8") as file:
            file.write(text)
        return settings.leave_list(self.places)

    def test_no_file(self):
        self.assertEqual(settings.leave_list(self.places), [])

    def test_lines(self):
        self.assertEqual(self.leave("# mine\nd:/work/old/\n\nC:\\x\n"), ["D:\\work\\old", "C:\\x"])

    def test_a_mistake_is_not_ignored(self):
        with self.assertRaises(ValueError):
            self.leave("work\\old")
