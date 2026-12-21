# For S2b (relay by the lead): the held-out set is LOCKED
Lock file: manifest/heldout-lock.json. lock_hash 8dc240739c36e2c6d38b7f1a6525a1362075273ec608d86611d934ddb088e783 (sha256 over the nine file hashes and the roles_named_only list).
Locked files: inputs.tsv (594 rows, sha256 ecbbb31e...914d), handwritten.tsv, handwritten_roles.tsv, conversations.tsv, AUTHOR-DECLARATION.md, families.tsv, subcat.tsv, COUNTS.md, CHANGES.md. mclread.py (scorer reader) hash is in the lock too.
From now on nothing in lanes/S2/heldout may change. If a file must change, tell the lead; the lock is then redone and the old one kept.
Scoring rule from the lead: the 94 ids in `roles_named_only` (lock file) are scored only on the roles their sentence names, reported separately with the denominator, never as a full-role PASS. Run the scorer on the 594 rows with the locked files only.
