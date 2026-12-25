# V1c: the reading side outside the chart (decision 486)

Kept or indexed, what each step reads, and why its key is whole:

- `lexicon::lookup`, `general::table_hit`: an index of the static tables, made once; tests compare each with the scan.
- `intents::has_word`: a set of the words of the paraphrase file, one for each of its two forms (`data`, chosen by `classes::filled`).
- `token::tokenize`: the text and static word lists. Key: the text.
- `segment::segment_checked`: the words, the composer's static tables, and `morph::analyse`, which reads the words of entries when the graph of the world is on. Key: the words and that switch.
- `read/respell` ranks of a word: the lexicon, the world's words, every grammar a thread reads with. None changes during a reading. Key: the call's number and the word.
- `read/respell`: the look for a single strange word, and `read::with_names_written`'s look in the lexicon, are made only where their answer is used.

Left: a town run is mostly the chart, the binding of its parses (`graph/**`) and the composer's readback. `constructions::introduced::by_clauses` is left as it is: no argument was found that a test of the words before it keeps every reading, since a name can come from the chart, the older parser, a construction or a rule a person has learnt. No step that takes the listener was kept across calls.
