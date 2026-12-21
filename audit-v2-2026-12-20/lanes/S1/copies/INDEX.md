# S1 copy index (F:\ukaudit\S1; every patch is `diff -ruN -x target pristine S1`; each extension was reverted and the copy digest re-checked: world c4ec30862ba436f0, town abfae08a6b5b6ee0)

- ext1.patch: new pack world/packs/ext1, synonym `v purchase (purchased) = buy`. Data only. Before "What?" -> after "You need a coin." (`ext/ext1_before.log`, `ext1_after.log`). Negative "acquire" unchanged (`ext1_negative.log`). Reverted, digest equal.
- ext2.patch: new pack world/packs/ext2, profession ropemaker + activity make_rope (existing rope, hemp). Data only. "Who makes rope" before "Sorry, what do you mean?" -> after "A ropemaker makes a rope." "What do I need to make rope?" stays "Do you want the rope?". Negative "cheese" unchanged. No resident: TRADES (crates/world/src/social.rs:45-48) is Rust, so a resident cannot exist from data. Reverted, digest equal.
- ext3.patch: new pack world/packs/ext3, second sense `v cut (cut) = cut_cloth`. Data only. No change in either "cut cloth" or "cut stone" answers; reader tags cut V V V. Effect not reached; cause not established (legacy reader route). Reverted, digest equal.
- ext4: no world data needed (language side is S2a's). No patch.
- ext5.patch: new pack world/packs/ext5, alternative recipe `v bake rolls (baked) = bake_rolls` (result bread). No change: "bake rolls" stays unknown, the answer is the bake answer. Execution impossible from data (Recipe enum, crates/town/src/ledger.rs:31-92). Reverted, digest equal.
- ext6.patch: core 80-activities.txt line 144 bake material flour -> wheat. Answer "You need flour and you need wood." unchanged (answer comes from Recipe enum, not the data). Reverted, digest equal (rebuild after revert).
- id-order-swap.patch: core 80-activities.txt blocks bake and mill_grain swapped (positions 140/148 -> 140/148 mill first). Replay of the same session gives identical world_hash and town_hash before and after reorder. Reverted, digest equal.
- Diagnostics (no patch kept; each was a deliberately broken pack, removed after its build): logs/diag-D1..D6.log.

Diagnostics (broken datum -> where reported):
- D1 nonexistent role `frobnicator` in frame make -> build fails: world/packs/diagD1/concepts/d1.txt:4 "the frame `make` has no role" (source.rs:1156), build.rs stderr.
- D2 conflicting type `agent: bread` -> build fails: "the frame `make` wants for `agent`: person" (source.rs:1162).
- D3 alias conflict `n bread = rope` (bread already a concept) -> NOT reported: build exit 0, lingua warnings only. Effect on answers not measured.
- D4 inheritance cycle -> build fails: "`cycle_a` is a kind of itself" (source.rs:1033, checked at build); runtime guard data.rs:199 (depth loop). Confirms S4's pointer.
- D5 unknown method (`method: teleport`) -> build fails as a missing role (source.rs:1156); no separate "unknown method" diagnostic exists in data.
- D6 role lost in projection (`result` on frame repair) -> build fails: "the frame `repair` has no role `result`" (source.rs:1156).

Tooling finding: removing a pack directory does not reliably rerun worldgraph's build script (worldgraph/build.rs:31 rerun-if-changed=world). After the ext1 revert the build failed ("couldn't read ext1/en/words.txt"); `touch crates/worldgraph/build.rs` forced the rerun. Done after every revert from ext2 on.

Not staged: Ada. `/cast Ada` -> "nobody matches"; `/people` for seeds 1-10 has no Ada. B cases with Ada cannot be staged in the chat lab on these seeds.

## Follow-up (REF READY stage): the two open extensions, closed

- ext6-origin-route.patch (mechanism that works): core 80-activities.txt line 152 (mill_grain) material wheat -> oats. Route: "Where does flour come from?" -> frames_q.rs from_text (`where does ... come from` -> Work::Origin, frames_q.rs:158-177) -> act_making reads the activity's material role. Before "A miller makes flour from wheat at the mill." After "... from oats ..." (ext6c.chat). Same change, "What do I need to mill grain?" still "You need grain." because Need answers come from the Rust Recipe enum (frames_q.rs:206-210 recipe_of; Recipe::Mill inputs). So the data reaches the Origin answer and not the Need answer or execution. Reverted; digest equal.
- ext6 earlier result "answer ignores the data" was the Needs route for bake only; now explained by recipe_of.
- ext3-who-route.patch (mechanism that works): new pack ext3, `v cut (cut) = cut_cloth` (frame make, agent tailor, material cloth). Route: "Who cuts cloth around here?" -> from_text `who` + verb_at (frames_q.rs:158-159 area) -> act_making. Before "Sorry, what do you mean?" After "The tailor makes a cloth." Old sense in isolation: "Who cuts stone around here?" unchanged in both states. The earlier "no effect" run used the Need route, which does not reach this sense. Reverted; digest equal.
- D3 alias conflict: `n bread = rope` (world/packs/diagD3/en/words.txt) builds with exit 0. Word lines are parsed in crates/worldgraph/src/source.rs (words, ~744-788 per CONTEXT); the duplicate checks at source.rs:1011 and 1065 cover concept ids and keys, not a word bound to two concepts. Behaviour of "bread" after the alias: not measured.

- S1-001 grant-meat (probe.rs, objects.rs): patch kept as S1-001-grant-meat.patch; applied for the T21/M08 client attempt; reverted to pristine (diff -rq vs pristine rc 0; probe.rs sha256 87fc88ef…).

- D3-words.patch: pack diagD3 `n bread = rope` (data only). Builds silently; both sentences unchanged with worldgraph on (observations-d3/). Reverted, pack removed, diff clean.
- ext2-rust-edit.patch: ext2 Rust edit (4 lines in 3 files: crates/world/src/social.rs TRADES 16->17 + "ropemaker"; crates/lingua/src/mcl/codes.rs + "Ropemaker"; crates/genesis/src/folk.rs workshop branch for even workshops -> ropemaker). With ext2 data: 'Who makes rope around here?' -> 'A ropemaker makes a rope.' in seeds 1-3, ropemaker residents 5/4/3 (observations-ext2rust/r3-s*.log). Reverted, diff clean.
- ext5-rust-edit.patch: ext5 Rust edit (22 lines in 1 file: crates/town/src/ledger.rs: Recipe::Rolls, ALL, info(), test a_rolls_recipe_executes passes). Ledger::make runs Rolls; the chat lab does not reach it: 'What do I need to bake rolls?' -> 'You need flour and you need wood.', 'I will bake rolls.' -> 'Say it another way?' (observations-ext5/). Reverted; seed-1 digest equals reference after revert.
