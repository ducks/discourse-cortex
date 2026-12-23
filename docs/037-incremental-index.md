# Refresh only affected discovery graph rows

The discovery session already reuses parsed topics. Cache outgoing rows too.
For every edit or deletion invalidate sources that cite or quote the changed
topic or share a tag with its old or new version. Recompute the whole row
for each affected source so a previously fourth-ranked neighbor can enter.
Keep stable ordering. Full viewer and snapshot verification still runs.
