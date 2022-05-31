def test_things_that_stay_are_not_listed(scanned):
    where = " ".join(find.path for find in scanned.session.items())
    for kept in ("museum-kiosk", "old-ledger", "patched-player", "Pictures\\target", "scratch", "OneDrive"):
        assert kept not in where
