# Last tamper-hunt run

| Attack | What verification reported | Result |
| --- | --- | --- |
| edit a row | HTTP 200: revision_altered seq 2, digest_mismatch | pass |
| delete a row | HTTP 200: revision_missing seq 3, digest_mismatch | pass |
| reorder two rows | HTTP 200: revision_altered seq 2, revision_altered seq 3, digest_mismatch | pass |
| insert a fake revision | HTTP 200: revision_undecodable seq 3, revision_altered seq 4, 5, 6, digest_mismatch | pass |
| change a digest | HTTP 200: digest_mismatch | pass |

Note: five passes of the five attacks gave the same result each time. A well-formed row added after the newest digest (a tail insert) stays unnamed: verify cannot tell it from a normal later write, so only the write path detects it.
