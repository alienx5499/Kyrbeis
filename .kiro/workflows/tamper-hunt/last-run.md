# Last tamper-hunt run

| Attack | What verification reported | Result |
| --- | --- | --- |
| edit a row | revision_altered at seq 2 and digest_mismatch | pass |
| delete a row | revision_missing at seq 3, digest_mismatch and tip_regressed (mirrored size 6, stored size 5) | pass |
| reorder two rows | revision_altered at seq 2 and seq 3, and digest_mismatch | pass |
| insert a fake revision | first try, a row whose document id is not a valid id: verify returned an internal error and no tamper finding. Second try, a well-formed row at seq 6: revision_altered at seq 6 | fail |
| change a digest | digest_mismatch, twice for the same digest | pass |
