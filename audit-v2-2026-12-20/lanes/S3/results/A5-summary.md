# S3 A5 results (mind pairs and Overmind variants). Provenance: reproduced. Raw: runs/A5/seed{1,2,3}/*.{a,a2,b}.txt, *.v2.json (diff); runs/A5/headless/*.
Engines: pair rigs ran on the S3 copy, bulk profile (opt 3, no LTO), `F:\Build\uknown-lingua\audit-v2\S3\target-bulk\bulk\uknown-headless.exe` (sha 1f0c835b40...), because they need the `/inject` and `/chainwatch` patch (copies/S3-001..004). On the unmodified scenario digest-eq.chat its output equals ref release byte for byte (stdout sha 9d0ce01bdd00ce92 for both; runs/A5/bulk-digest-*.json). Headless flag pairs ran on ref release (sha 0a05dc6c...). Seeds 1 2 3, profile full, one run per half plus a control (baseline run twice): 45 of 45 pair controls identical (determinism holds). v1 json files had a block-alignment bug (pairdiff.py); the v2 files (scripts/rediff.py) are used; v1 kept.
## Mind pairs
| pair | changed variable | observed (3 seeds) | verdict |
|---|---|---|---|
| will rules vs net (headless, 5 days) | `--will` | state hash differs on all 3 seeds; decisions where net differs from rules 487/8764, 85/8064, 557/7587 (speech_motive, topic, recipient, floor, inhibit all >0 on seed 1) | causal on choice (headless run) |
| rules vs compare | `--will` | hash differs from rules on all 3 seeds (d9ac... vs 63c8..., bfeb... vs e32e..., de77... vs 950f...) | not "observer only": compare moves the hash; reason not examined |
| learn off vs bandit | `--learn` | hash differs on 3 seeds (7a02 vs 9422, 90b4 vs 4942, 2b65 vs 74c7) | causal (run-level) |
| trusted vs known liar (chat) | trust +40 vs planted lie | the told text "The mill is closed." was refused in both ("kept: refused: concept"): no difference | UNVERIFIED, cause data-gap/harness (text outside the vocabulary); redo with an accepted text |
| module Social masked (chat) | `/inject mask Social` | no output difference seeds 1-2; 1 changed block on seed 3 (not examined) | no effect in this scenario |
| honesty 90 vs 10 (chat, "Do you have bread?") | trait | identical replies and /why on 3 seeds | no effect in this scenario |
| hunger 10 vs 90 | `/hunger` | reply identical; only the attention number in `/why choice` moves (42 vs 40) | no effect on the choice; an observer-level difference |
| say vs whisper, bystander | | M5 script lines refused (names), both halves | UNVERIFIED, harness |
| asleep vs awake (02:30 vs 14:00) | `/time` | reply "Go away, I'm sleeping." vs "Hello." | causal (positive control) |
Gate "influence on choice in at least three situations": met only inside the headless run (five decision kinds differ under net); not shown in any chat-lab situation except sleep.
## Overmind variants (leader on, neurotic; direct-injection rows are labelled "injected")
| variant | pair | leader picture/board difference | verdict |
|---|---|---|---|
| A hidden shortage | one resident hunger 95, stores full | none, 0 of 3 seeds (invisible: hunger share <20%) | no path; shortage hidden on 3 of 3 seeds |
| A positive control | stores lowered to 0 | leader sees Food 0 next morning, posts a Bring task, 3 of 3 seeds | real channel works: Sim stores -> board notice -> picture -> task |
| B shortage + typed message | message to the resident | no leader difference on 3 seeds; only later chatter words differ (randomness shift) | broken at the edge talk -> leader (no code path) |
| C route cut | stores lowered then restored | task absent vs present on 3 seeds | the stores notice is the only live channel |
| D false message, no shortage | message only | no leader difference | same broken edge |
| E two tellers vs one | `/knows ... from` | script refused (second teller was the cast itself) | UNVERIFIED, harness |
| F newer contrary report [injected] | Report food 10 then 95 | picture takes the injection on day 0; next morning the board's full-stores notice replaces it (value 100) | downstream half only; correction works, later overridden |
| G store refilled | lowered, then refilled | task state differs (4 chainwatch blocks differ, 3 seeds); lapse detail not read | partial, not examined |
| H leader off vs on | `/leader none` | chain absent: no picture, tasks | module off works |
Gate (two separate situations with a causally confirmed path from a typed line to a collective decision): 0 of 2 (the typed line is heard; nothing passes to the chain). The downstream half (injected Report or lowered stores -> board task) works on 3 of 3 seeds. Take-up, delivery and a later "What happened?" answer were not examined in this pass (chainwatch shows tasks and errands; the later-answer step not run).
## Added pairs (runs/A5b, seeds 1-3, copy bulk binary, controls identical 9 of 9; v2 diffs)
- Trusted vs known liar (`/inject trust keeper smith 40` vs `/inject liar smith keeper`, then `/knows "The keeper usually sells bread." from smith`, "Do you sell bread?"): the only differing block is `/who` (the stored relation numbers, set by the patch itself) on seeds 1-2; the reply to "Do you sell bread?" and `/why` are identical on 3 of 3. Verdict: no visible effect on the later answer (the earlier text "The mill is closed." was refused by the lab: refused: concept; accepted text used now).
- Two tellers vs one: the second teller's `/knows ... from farmer` was refused ("kept: refused: name") on seed 1, so the pair is not staged there; later chatter differs on seeds 2-3 (draw shift) with no `/mem`/`/who` difference. UNVERIFIED, cause no-observable (no command shows a belief's source count; tried `/mem`, `/who`, `/memory`).
- Say vs whisper (bystanders smith at 3 and farmer at 4): the reply, `/mem` of cast, smith, farmer and `/memory` are identical for say and whisper (seeds 1-3; M5m on seed 1 via `/memory`). The statement is not stored as an episode or a held claim in either case. no-observable: no command shows who heard.
- Restoration after save (headless): `--save-at 2:12:00` then `--resume --days 5` gives the unbroken run's final state hash on seeds 1 and 2 (9422027c7a5c344b, 4942e2680061d0e7; runs/A5/save/, runs/A5/headless/full-s*.out): 2 of 2.
- G6 reading (criteria: >=3 situations): will rules vs net differs in 5 decision kinds on seed 1 and in decisions on seeds 2-3; knowledge isolation not measured (no-observable above).
