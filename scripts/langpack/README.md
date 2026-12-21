# Langpack scripts

The RON package in `languages/en/` is the only source of English. The older text files it was made from are
deleted; their last copy is the git tag `langpack-B01`. Edit the RON files directly. Do not regenerate
`languages/en` from the converters.

## The scripts

- `convert_lines.py`: the line tables (lexicon, verbs, valency, function words, families, peel, paraphrase) to RON.
- `convert_grammar.py`: the grammar texts and dialogue recipes to RON constructions.
- `parity.py`: compares the texts the compiler emits with the older texts.
- `sources.py`: reads a source from the working folder, or from a commit with `--rev`.

## Carrying a change of the older texts from another branch

1. Pick the commit `REV` on that branch that holds the older files.
2. Convert into a scratch folder, grammar first (the line converter reads its `constructions` folder):

   ```
   python -I -B scripts/langpack/convert_grammar.py --root . --out F:/Build/uknown-lingua/langpack/work/JOB/out --rev REV
   python -I -B scripts/langpack/convert_lines.py --root . --out F:/Build/uknown-lingua/langpack/work/JOB/out --rev REV
   ```

3. Compare with the older texts, exported under their names (for example `git show REV:PATH`):

   ```
   python -I -B scripts/langpack/parity.py OLD_DIR NEW_DIR
   ```

   Exit 0 means the same, 1 a difference, 2 a missing text.
4. Copy the changed parts into `languages/en` by hand, editing the RON files.

Without `--rev` the converters read the working folder, so they run only where the older files still exist.

## Tests

Run `python -I -B test_langpack_lines.py` and `python -I -B test_langpack_grammar.py` from this folder. Both read
the older texts at `langpack-B01`. Set `LANGPACK_WORK` to a folder outside the repository.
