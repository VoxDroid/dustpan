def test_things_that_stay_are_not_listed(scanned):
    where = " ".join(find.path for i in scanned.session.items() for find in i.finds)
    for kept in ("museum-kiosk", "old-ledger", "patched-player", "Pictures\\target", "scratch", "OneDrive"):
        assert kept not in where
