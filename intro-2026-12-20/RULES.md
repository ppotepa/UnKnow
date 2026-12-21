# Rules for the intro wave (cards H1-H10), 2026-12-20

Repository: `E:\Git\uknown-lingua`, branch `main`, shared by 10 workers at once. Code only: NO cargo build, check, test or clippy, no running binaries. The coordinator compiles and tests later.

1. Read first: `docs/lingua.md` section 22.20, `docs/overmind.md` "Facts about a visitor", `docs/FOUNDATION.md` decision 307, `AGENTS.md`. The baseline sample of 300 lines with the replies is `E:\uknown-lingua-evidence\intro-2026-12-20\baseline\gout_table.tsv` (columns: n, group, line, dev-talk listener, act, reply, full listener, act, reply) and `lines.txt`.
2. Tools: CodeGraph MCP `codegraph_explore` with projectPath `E:\Git\uknown-lingua` before reading code; shell through `rtk proxy`.
3. Git: read only (`status`, `diff`, `log`, `show`). NEVER add, commit, checkout, restore, stash, reset, rebase, push. The coordinator commits.
4. Write ONLY the files of your card. A needed change elsewhere (a `mod` line, another crate's file, Cargo.toml) goes in your report with the exact text; do not make it. Scratch files go in `E:\uknown-lingua-evidence\intro-2026-12-20\scratch\H<n>\`, never in the repo.
5. Interfaces fixed by the coordinator (commit cb149dd): `town::player_facts::Kind` has Name, Origin, Trade, Need, Promise, Arrival, State, Purpose, Kin, Friend, Age, Skill, Plan; `player_facts::replaces(kind) -> bool`; `town::answers::visitor::react(a: &own::Ask, told: &[Said], known: &[Fact]) -> Option<SpeechPlan>`; `lingua::english::about_me::read(words: &[&str]) -> Option<Vec<Reading>>`. Do not change these signatures; if one is wrong, say so.
6. Core rules: no floating point, no iteration over hash maps, no clock, no threads, no files in core crates. Random choice only through the existing seeded `draw` helpers. The model never decides: answers come from engine facts, words through `Say`/the composer. English in code and text. No names of existing games.
7. Write the tests your card names, as real Rust tests next to the code, in the style of neighbouring tests (copy their setup helpers). They will be run later; make them correct by reading the code, not by guessing.
8. Keep files under 600 lines where you create them. Match the style of the file you edit.
9. Report at most 150 words: files changed, what each change does, call sites or lines the coordinator must add elsewhere, deviations from the card, doubts. No questions back.
