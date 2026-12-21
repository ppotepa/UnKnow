# S2 limits (constants read from source at E:\Git\uknown-lingua, HEAD 39e1cff; read with CodeGraph then grep)

Reading path: `codegraph_explore` returned the constants only partly (its output is capped); the rest read with grep at the lines below. Values are from source, not measured.

| limit | value | file:line | what happens past it (source) |
|---|---|---|---|
| words per line (MAX_WORDS, graph) | 24 | crates/lingua/src/english/graph/mod.rs:32 | composition.rs:449 returns no parse when words > MAX_WORDS+1; turns.rs:927 `stopped_at_limit` marks truncated |
| words per line (peel) | 24 | crates/lingua/src/english/peel.rs:102 | second word cap, same number |
| vocative words | 5 | crates/lingua/src/english/vocative.rs:14 | vocative not read beyond 5 words |
| moves per turn (MAX_MOVES) | 8 | crates/lingua/src/plan/turn.rs:15 | truncated, Gap::Unsupported (context S2 section 2e) |
| turns per line (MAX_TURNS, plan) | 16 | crates/lingua/src/plan/turn.rs:17 | truncate, truncated (context section 2e) |
| parses per call (MAX_TURNS, composition) | 64 | crates/lingua/src/english/composition.rs:447 | a second constant with the same name: outer alternatives cap in `parses_with` |
| leads ("No, but ...") | 2 | crates/lingua/src/english/turns.rs:947 (MAX_LEADS) | read_turn_at stops reading leads |
| variants per clause (MAX_VARIANTS) | 4 | crates/lingua/src/english/attach.rs:57 | readings beyond 4 dropped |
| chart states (MAX_STATES, segment) | 48 | crates/lingua/src/english/segment.rs:1066 | segment_checked counts as stopped |
| MCL nodes / depth / names | 32 / 6 / 4 | crates/lingua/src/mcl/mod.rs:67, 69, 71 | message invalid |
| MCL context records (MAX_RECORDS) | 64 | crates/lingua/src/mcl/context.rs:13 | oldest dropped |
| reference mentions KEEP (pronoun distance) | 12 | crates/lingua/src/english/reference.rs:49 | mention list length, not turns; an antecedent older than 12 mentions is gone |
| open slots expected (MAX_OPEN) | 3 | crates/town/src/speech/expect.rs:14 | expectation not kept |
| methods search depth / expansions | 3 / 32 | crates/town/src/methods/mod.rs:26, 28 (ways 4 per context section 2e) | search says a limit ended it (docs lingua.md 22.8, context) |
| floor: group minimum | 3 | crates/town/src/floor.rs:28 (GROUP_MIN) | below 3 the floor is not governed |
| floor: quiet after a turn | 5 min | crates/town/src/floor.rs:32 (QUIET) | small talk waits |
| floor: credits | 3 | crates/town/src/floor.rs:34 (CREDIT_MAX) | a member holds at most 3 |
| floor: credit refill | 20 min | crates/town/src/floor.rs:36 (REFILL) | one credit back by itself |
| floor: queue forgetting | 5 min | crates/town/src/floor.rs:40 (QUEUE_FOR) | queued resident forgotten |
| floor: interruption gap | 10 min | crates/town/src/floor.rs:42 (INTERRUPT_GAP) | same voice may break the floor once in this long |
| floor: queue size | 8 | crates/town/src/floor.rs:47 (QUEUE_MAX) | held back (Why enum) |
| floor: group members | 12; groups 32 | crates/town/src/floor.rs:46 (MEMBERS_MAX), :45 (GROUPS_MAX) | not admitted |
| conversation turns (town) | 12 | crates/town/src/conversation.rs:12 (MAX_TURNS) | a different constant from the lingua 16 and 64 above |
| knowledge states / nesting | 128 / 4 | crates/know/src/state.rs:40; crates/know/src/nested.rs:18 | other subsystem, not on the reading path |

Constants with the same name in different modules (MAX_TURNS 16, 64, 12; MAX_WORDS 24 twice): the probe must say which one a result hits. Not measured here.
Deterministic cut: sorting by confidence (context section 2e). No default action: `binding` returns None on truncated (interpret.rs, context section 2e), but the reply comes from the older analysis (context section 2e, contradicts docs 22.3).
