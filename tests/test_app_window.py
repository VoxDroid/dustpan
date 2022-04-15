from dustpan import paths


def test_states(window, computer):
    assert window.state == "start"
    for folder, state in ((paths.join(computer.home, "Music"), "empty"), ("", "results")):
        window.folder.setText(folder)
        window.scan()
        assert window.state == state
