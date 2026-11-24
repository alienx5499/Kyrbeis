# Last tamper-hunt run

| Attack | What verification reported | Result |
| --- | --- | --- |
| edit a row | revision_altered seq=2, digest_mismatch digest_id=3c101556-fdb2-4357-b63d-51f227244d7e | pass |
| delete a row | revision_missing seq=3, digest_mismatch digest_id=3c101556-fdb2-4357-b63d-51f227244d7e, tip_regressed mirrored_size=6 stored_size=5 | pass |
| reorder two rows | revision_altered seq=2, revision_altered seq=3, digest_mismatch digest_id=3c101556-fdb2-4357-b63d-51f227244d7e | pass |
| insert a fake revision | revision_undecodable seq=3, revision_altered seq=4, revision_altered seq=5, revision_altered seq=6, digest_mismatch digest_id=3c101556-fdb2-4357-b63d-51f227244d7e | pass |
| change a digest | digest_mismatch digest_id=3c101556-fdb2-4357-b63d-51f227244d7e expected_root=fb698de39e37bc07ae2cca329f9537c08de04f390a8387c7193ecbfbec1c568b actual_root=cafecafecafecafecafecafecafecafecafecafecafecafecafecafecafecafe | pass |
