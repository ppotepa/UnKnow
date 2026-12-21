# S2 known set (Phase 1, HEAD 39e1cff)

- `known.tsv`: 7,086 rows (sentence, file, line), file paths relative to E:\Git\uknown-lingua. 3,929 distinct sentences after lower-casing.
- `known.sha256`: sha256 of `known.tsv` as written. Not locked: S4 locks it.
- `_sources.tsv`: rows per source label. Extractor: `scripts/extract_known.py` (python -I; reads repository files only; writes only here).

## Counts per source (rows)
dialogs (docs/dialogs/*.txt input verbs say 1653, t 242, follow 54, tell 23, f 14, ask1 5, whisper 3; campaign.json strings 873); Rust tests (crates/*/tests/** and *test*.rs, 2889); languages/en (examples.tsv 477 = table 235, intents 126, grammar 76, battery 40; chart.tsv 76; battery.txt 40; turns.txt example 188; questions.txt example 42; grammar.txt example 76); docs/lingua-constructions.tsv 235; crates/lingua/src/english/composer_lines.txt 68; crates/lingua/data/intents.txt `e:` rows 126; crates/town/data intentions/infer 2. docs/mcl-examples.txt contributes 0 (it holds MCL and notes, no English input line).

## Limits, stated plainly
- Rust-test rows are a superset: many are UI or game labels, not reader inputs. Kept on purpose (a larger known set only makes the new-input check stricter).
- Dialog markdown (docs/dialogs/*.md, fixes/) not read. `.expect.txt` files not read (expectations, not inputs). Kit (`kit/cases.json`) not read for this set.
- Matching is by regex on string literals; a test sentence that is split over lines or built by concatenation is missed.
