def test_a_scan_lists_what_can_go(window):
    assert window.state == "start"
    window.scan()
    assert window.state == "results"
    assert [window.table.item(n).text() for n in range(window.table.count())] == ["C:\\Users\\sam\\code\\kettle\\target"]


def test_a_folder_with_nothing_to_clean(window):
    window.folder.setText("C:\\Users\\sam\\Music")
    window.scan()
    assert window.state == "empty"
