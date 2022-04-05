def test_a_scan_lists_what_can_go(window):
    window.scan()
    assert [window.table.item(n).text() for n in range(window.table.count())] == ["C:\\Users\\sam\\code\\kettle\\target"]
