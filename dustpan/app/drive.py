"""The drive as a tree of folders with their sizes, the largest first."""
from PyQt6.QtCore import Qt
from PyQt6.QtWidgets import QHeaderView, QTreeWidget, QTreeWidgetItem

from .. import report, sizes

NODE = Qt.ItemDataRole.UserRole


class DriveTree(QTreeWidget):
    def __init__(self, parent=None):
        super().__init__(parent)
        self.setAccessibleName("What fills the drive")
        self.setHeaderLabels(("Name", "Size"))
        self.header().setStretchLastSection(False)
        self.header().setSectionResizeMode(0, QHeaderView.ResizeMode.Stretch)
        self.itemExpanded.connect(self._fill)

    def show_tree(self, top):
        """`top` is the engine's tree of the drive, or None to empty the view."""
        self.clear()
        if top:
            self._item(self.invisibleRootItem(), top).setExpanded(True)

    def _item(self, parent, node):
        item = QTreeWidgetItem(parent, [report.visible(node.name), sizes.show(node.size)])
        item.setTextAlignment(1, Qt.AlignmentFlag.AlignRight | Qt.AlignmentFlag.AlignVCenter)
        item.setData(0, NODE, node)
        if node.below:
            item.setChildIndicatorPolicy(QTreeWidgetItem.ChildIndicatorPolicy.ShowIndicator)
        return item

    def _fill(self, item):
        """A folder gets its lines when it is first opened: a real drive has far too many to make at once."""
        if not item.childCount():
            for node in sorted(item.data(0, NODE).below, key=lambda n: (-n.size, n.name.lower())):
                self._item(item, node)
