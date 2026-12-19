# peel-probe

Reads lines from standard input and writes, per line, its class as typed, its core after the words of talk are peeled, and its class after peeling. `--bases` writes the base lines of the classes instead. The two modules are the game's own files, included by path.

Build, from the repository root, with the target folder outside the repository:

    pwsh -NoProfile -File scripts/slot.ps1 <absolute target folder> cargo build --release --manifest-path tools/peel-probe/Cargo.toml

Measure: `python tools/peel-probe/measure.py --exe <absolute target folder>/release/peel-probe.exe` prints the table and writes `results.tsv` (`--out` changes the file).
