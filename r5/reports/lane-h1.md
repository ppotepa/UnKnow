## B02E-fix · PATCHED_PENDING_VALIDATION
files: `scripts/rules_kit/commands.py` (`tests_command`: ok = file exists with ≥1 matched test, or planned `new`; an empty selection gets a `note`), `scripts/rules_kit/core.py` (`discover`: a non-UTF-8 manifest becomes problem `<name>/manifest.txt: not valid UTF-8`, rule skipped, nothing written), `scripts/test_rules_cli.py` (both `@expectedFailure` removed, tests renamed as plain sentences, assert ok, exit 1, empty matches, note, exact problem string). `scripts/test_rules.py`: unchanged by me.
tests (not run): empty selection fails `tests` (old: exit 0); non-UTF-8 manifest is a JSON problem, exit 1 (old: UnicodeDecodeError).
deviations: none. Other output is byte-identical.
interface changes: none. golden/hash moves: none.
organic: n/a (tooling).
risks: `read_text` in mod.rs, candidates.rs, index and `tests_info` is still unguarded for non-UTF-8 files. The patch also carries the earlier uncommitted B02E test content of the two test files. Owner must run `python -I -B scripts/test_rules_cli.py` and `scripts/test_rules.py`.
