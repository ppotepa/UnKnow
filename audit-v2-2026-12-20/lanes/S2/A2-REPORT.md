# A2 route map and legacy share (S2, Phase 1)

Scope: Lingua rows of audit §3 (line 96 onward) and "Legacy share, recomputed". HEAD of `E:\Git\uknown-lingua` is 39e1cff. Read-only: nothing built, nothing run (no cargo, no engine, no kit script, no repository script). Tags: [code] read in source, [docs] read in a document or data file, [static] counted by a read-only command (logged), [inferred] my reading, UNKNOWN = not established.

Tool notes: CodeGraph `codegraph_explore` was used for the interpret, port and speech symbols; its output was capped with elided bodies, so the decision lines were read with `sed -n` and `grep -n` (fallback reason: cap). The known-set and held-out design are S2b's and are not in this report.

---

## 0. Corrections to CONTEXT.md §0, settled by call evidence

| # | CONTEXT §0 claim | Verdict | Evidence |
|---|---|---|---|
| 1 | Only three `reader=turn` routes in town: `purchase_inquiry`, `truth_question`, `direct_question` | **Confirmed**, with one nuance | `reader: Some("turn")` is set at interpret.rs:344 (purchase_inquiry), :707 (truth_question return in select_turn), and :823 (`interpret_one`, projected branch, reached from direct_question at :714-717). Composition children that carry a projection also reach :823 with `"turn"`, but a successful `bind_questions` overwrites the reader with `"composition"` (:802), and an unresolved composition returns `"composition"` (:725). So the label `turn` never leaves through the composition route. [code] |
| 2 | `read_direct` is a hard-coded whitelist | **Partly wrong** | The shapes in port.rs:321-390 are Rust matches on words (how old, what do you do, what did you say, do you have a X, where do you X, where is X via a route), but three branches decide the form with `dialogue::construction` (courtesy, route, goods), and that reads the grammar in `languages/en/turns.txt` (dialogue.rs:257, :584). The only production caller of `read_direct` is speech.rs:271. The composition.rs:1155-1226 calls are in the test module (`mod tests` at composition.rs:729). A second admission exists with no shape list: `plain_direct_question` (speech.rs:316) admits any AskIf or AskWh whose MCL survives plan and back-reading unchanged (speech.rs:323). [code] |
| 3 | `declined` is not read in town | **Wrong as stated** | No decision reads `declined`. It is read only by the lab observer: observe.rs:66 returns `Verdict::Declined`, which /why prints in the `turns` field (session.rs:974). So it is read in town, diagnostically only. [code] |
| 4 | `truncated` is read only in `binding` (:248) and `observe` (:65) | **Incomplete** | `TurnReadings::only()` returns None when `truncated` is set (turn.rs:230). Every decision that calls `only()` therefore sees a truncated graph as "no single reading": `purchase_inquiry` (interpret.rs:322), `truth_question` (speech.rs:256), `binding` (interpret.rs:276), `protects_deeds` (turn.rs:234). Effect: purchase_inquiry and truth_question give nothing, and `binding` returns None at :248, so the line becomes information only. [code] |
| 5 | `/parse` uses `everything()` (117); a live resident uses `Concept::every()` | **Confirmed**, with numbers | `everything()` = `Concept::ALL` (115) + Grain + Flour = 117 distinct (english/mod.rs:625-628; concepts.rs:320-322). `Concept::every()` = ALL + MORE = 115 + 151 = 266 (concepts.rs:348-352; MORE length 151 counted from the list). A native resident uses `every()` (speech.rs:394-398); a learner takes `every()` and keeps ordinal `< Concept::Post` before drawing (speech.rs:407-412; the learner pool size is UNKNOWN: it compares enum ordinals, which I did not map). `/parse` calls `graph::view(text, everything())` (inspect.rs:368), a chart reader with no listener and no reader label. [code] |
| 6 | "reader unset -> trace shows legacy" | **Confirmed** | speech.rs:1799 `reader.unwrap_or("legacy")`. It also covers readings where no reader stage ran: interpret.rs:668-682 (not player, grammar or intent off, blurred, or no attention) leave `reader` unset. [code] |
| 7 | (not in CONTEXT) the turn graph is built on the legacy parser | New | turns.rs:949-950 `read_turn_at` starts with `Engine.analyze(text, settings)`, and sentence parts come from `messages_of(&analysis)` (turns.rs:367, :960-...). The "turn" graph therefore depends on the older analysis for every sentence part. [code] |
| 8 | (not in CONTEXT) turns.tsv has a reader column | **Wrong** | check-talk.py:603-625 writes no reader key. Its `reading` column is `fields["read"]`, which is the act and confidence (session.rs:893 `format!("{:?}, confidence {}")`), not the reader. The reader must be read from the `/why` block of each transcript (see §4). [code] |

---

## 1. Reader names that can appear in the output, and what the audit counts

Only the `/why` key `reader` is counted. Its value is `trace.map_or("unobserved", |r| r.reader)` (session.rs:964), and `r.reader` is `reading.reader.unwrap_or("legacy")` (speech.rs:1799).

| Exact string counted | Set at | Meaning | Count? |
|---|---|---|---|
| `turn` | interpret.rs:344 purchase_inquiry; :707 truth_question; :823 projected branch of interpret_one (direct_question) | a turn reader's own reading | yes |
| `composition` | interpret.rs:725 (unclear, incomplete or tied composition); :802 (bound composition child) | composition chart of questions | yes |
| `family` | interpret.rs:829 (family_question reads one question where the older reader is not clear) | family-of-events question reader (speech.rs:289 via questions.rs) | yes |
| `legacy` | interpret.rs:831 (older analysis chosen); speech.rs:1799 (no reader set) | older analysis, or no reader stage ran | yes. This is the string the legacy share counts. |
| `unobserved` | session.rs:964 when no ReadTrace exists for that listener | no trace (e.g. sleeping resident, per LOG.md:1527) | yes, as its own class |
| any other value | none found | would be a new route | counted as UNRECOGNISED |

Not counted, because they are other keys or labels:
- `  stage.read: reader=... readings=...` (speech.rs:2429, staged trace only). Key differs, so the audit's regex `^  reader: ` does not match it.
- `turns:` verdicts `same|unobserved|differs|several|gap|declined` (observe.rs:32-37, lab only, session.rs:974). These are verdicts, not readers.
- `/row` column `reader` = `lingua::english::read::reader_of` (read.rs:467-469): the older parser's own labels (names, recall, class, peel, graph, lead, learned, worldread, reference, be, have, do, like, think, week, weather, rain, plain, respelled, he, him ...). The literal `legacy` does not occur in read.rs (grep count 0, [static]).

---

## 2. Route table (the decision chain in town, in order)

Gate, interpret.rs:668-669: `player && grammar && intent && !blurred && (attention || repair)` goes to `select_turn`. Otherwise the older analysis is used with reader unset (legacy). Visitor only, after selection: interpret.rs:685-691: if `protects_deeds()` (turn.rs:234), `binding` (interpret.rs:242) decides the deed permit, else `information_only`.

| Step | Where | Decision | Reader label | Class |
|---|---|---|---|---|
| D0 | port.rs:402 `read_listener` -> turns.rs:942 `read_turn` | one listener's graph and its older analysis | (none) | active |
| D1 | interpret.rs:698-699 | purchase_inquiry: one Direct move, conf >= 50, span = whole line, AskIf(Wants(addressee, Buy(indefinite Thing))), `buying::asked` Unsaid, profile reads it | `turn` | active |
| D2 | interpret.rs:701-709; speech.rs:252-265 | truth_question: `asks_truth` (turns.rs:645), one AskIf move with no slots, conf >= 50 | `turn` | active |
| D3 | interpret.rs:714-717; speech.rs:268-283 | direct_question: `read_direct` gives exactly one candidate, whole-line span, conf 50-100, no gaps; then `bind_direct_question` (speech.rs:329) or `plain_direct_question` (speech.rs:316) | `turn` (via :823) | active |
| D4 | interpret.rs:719 `composition::parses` (composition.rs:442, MAX_TURNS 64 at :447) | the best-ranked group; incomplete -> unclear (:729) | `composition` | active |
| D5 | interpret.rs:730-745 `bind_questions` (748) then `select_questions` (392) | each question must be readable and a single AskWh/AskIf/Request; attention margin 8 (:393-394); equal questions = same issue; otherwise tie -> unclear | `composition` | active |
| D6 | interpret.rs:812-832 `interpret_one` with no projection | dialogue::candidates (dialogue.rs:540, turns.txt) choose (:614) give a graph name; older analysis `Engine.analyze` is clear (conf >= 50, no unknown, class_only, missing, unsupported) -> `legacy`; not clear and `family_question` reads exactly one question -> `family` | `family` or `legacy` | active (family is a fallback) |
| D7 | interpret.rs:242-296 `binding` | deed permit only for a single Direct move with a whitelisted act/predicate, not truncated, not ambiguous, not unsupported; else information only | (none) | active (decides deeds) |
| D8 | observe.rs:50-78 `observe` via speech.rs:1791-1793 | verdict of the turn reader against the used reading, lab only | (none; `turns` field) | diagnostic |

Turn-graph construction, turns.rs:942-1024 (feeds D0 and D7):
1. Whole-line "if" shortcut (turns.rs:953-969): one sentence spanning the line, starting "if", `family_question` gives an `Op::If` meaning, move scope Supposed, conf 80.
2. `composed_parts` (turns.rs:348, composition-based, cut to MAX_TURNS 16 at :974).
3. Otherwise per sentence `sentence_parts` (turns.rs:834) with led, shared, wrapper, quoted parts, combined as a cross product: MAX_MOVES 8 (turn.rs:15) and MAX_TURNS 16 (turns.rs:1017), MAX_LEADS 2 (turns.rs:947), `stopped_at_limit` 24 words (turns.rs:927).
4. `declined` at turns.rs:1021 = no turns, no gaps, not truncated, and no flat candidates.

---

## 3. The eight files

Each entry: decision points, listener vocabulary, candidate graphs, rule source, conflict handling, selection, class.

### 3.1 crates/lingua/src/english/port.rs
- Decision points: `read_listener` (:402) chooses between `turns::read_turn` on the listener context and, when `listener.here` is None and the context has records, on `English::new(listener).context(context)`. `read_direct` (:321-390) gives the direct-question candidates. `read` (:394) is the flat older reading. `read_turn` (:398).
- Listener vocabulary: `LanguageContext.knows` (receptive) and `.says` (productive) (english/mod.rs:600). Test at :461-471 clears `knows` for a limited listener and checks both projections follow it. Vocabulary sets in town are in §3.12.
- Candidate graphs: one `TurnReadings` plus the older `Analysis` per listener (`read_listener` returns both, :402-407).
- Rule sources: Rust for the word shapes of read_direct; data for the constructions it names (turns.txt via dialogue.rs:257, :584).
- Conflicts: none here; ties are passed up unresolved (turn.rs:195).
- Selection: none here; the town selects (§3.6).
- Class: `read_listener` active (speech.rs:1785 is its only production caller). `read_direct` active (speech.rs:271 only). `read` and `read_turn` are the English overrides of trait methods; `read_turn` is active via read_listener. The trait default `read_turn` (plan/mod.rs:134-136, `TurnReadings::of(read_direct)`) is not on the game path because English overrides it: compat/test only. `read` (port.rs:394): active inside the older analysis (`Engine.analyze`); its callers as a LanguagePort method were not fully enumerated (UNKNOWN).

### 3.2 crates/lingua/src/english/turns.rs
- Decision points: `read_turn` (:942), `read_turn_at` (:949): whole-line "if" shortcut (:953-969), `composed_parts` (:348), `sentence_parts` (:834) with `led_parts` (:663), `shared_parts` (:803), `wrapper_parts` (:587), `quoted_part` (:521), `contrast_children` (:475); `link_clauses` (:99) and `CONNECTIVES` (:57, 12 connectives -> `Bond`); `scope_of` (:180) and `QUESTION_HEADS` (:192, 22 heads); `asks_truth` (:645).
- Listener vocabulary: the listener's `LanguageContext` passed through (port.rs:402); the older analysis is built with it (turns.rs:950).
- Candidate graphs: whole composition, the if-shortcut, or the cross product of sentence parts (§2).
- Rule sources: Rust for connectives, scope, leads, limits; `questions::read` (turns.rs:873, data-backed questions.txt) and `family_question` (turns.rs:960) for questions; composition (`complex.txt` via composition.rs:15) for whole lines; the older analysis for the sentence parts.
- Conflicts: equal-confidence turns are kept side by side (turn.rs:195 "a tie is not settled here"); truncation sets `truncated` (turns.rs:974, :1017); a gap is kept in `gaps` (turns.rs:1015 and elsewhere).
- Selection: none in turns.rs; TurnReadings.only() (turn.rs:227) is the only selection and returns None on tie, truncation or gaps.
- Class: active (the turn graph for D0, D2, D7, D8). Two of its inputs are other readers (composition, family questions), so the "turn" graph is not an independent reader (§0.7). Test-only items: `MAX_*` assertions at turns.rs:1026-1057 and `event_name` at :1117.

### 3.3 crates/lingua/src/english/frame.rs
- Decision points: `conjoin` (:31, joins assertions); `passive_message` (:881, actor Unknown); `adopt_old_message` (in the module, keeps the older message if the composer says it back, `loosely_said` helper); `improve` (:1427) runs the frame reader over an analysis; `set_enabled` (:1358) and `enabled` (:1363).
- Listener vocabulary: `LanguageContext` (`referents` for pronouns, `has_own_binding` for "he/him/she/her/it/there/here" and "flour", frame.rs:~1370-1378).
- Candidate graphs: one message per clause; a reading stands only if the composer says the message back (frame.rs:9-11, "nothing is made up").
- Rule sources: Rust (verb groups, roles from `roles::fill`, valency from frames.rs; the frame file is Rust, 1296 lines per CONTEXT §1.3, not re-counted here).
- Conflicts: a reading the composer does not say back is dropped (no alternative in this module).
- Selection: none; the frame message is adopted into the older analysis.
- Class: `improve` is active: its only caller is read.rs:683, inside the older analysis `Engine.analyze`, so every older-route reading and every turn sentence part that uses the older analysis carries it. `set_enabled` has no production caller: its callers are the tests at frame.rs:1560-1566 (grep of crates/, [static]). The switch is therefore dead at runtime; `enabled()` is still consulted by the chart reader (english/graph/mod.rs:137, :174).

### 3.4 crates/lingua/src/english/questions.rs
- Decision points: `read(text)` (:309) returns the family questions; the grammar is compiled from `languages/en/questions.txt` (:26, include_str). Templates are named by a construction's `means` (the `Template` and `Need` types near the top of the file; exact lines not recorded).
- Listener vocabulary: slots are pronouns, names or nouns with articles (module doc, :10-12); no listener vocabulary is checked here (UNKNOWN whether a restricted listener limits the slots; not read).
- Candidate graphs: one message per matching construction; `speech::family_question` accepts exactly one, with no unsaid phrase (speech.rs:289-293).
- Rule sources: data (questions.txt: 164 non-comment rows, [static]) plus Rust templates (`Template`, `Need`).
- Conflicts: two questions, or an unsaid phrase, give None (speech.rs:291-292).
- Selection: `interpret_one` only where the older reader is not clear (interpret.rs:821-830).
- Class: active (speech.rs:290 and turns.rs:873; the if-shortcut uses family_question at turns.rs:960).

### 3.5 crates/lingua/src/plan/turn.rs
- Decision points: `Turn::validate` (:169-186); `TurnReadings::of` (:212); `only` (:227-231); `protects_deeds` (:234-240); `Scope::of` (:38); `TurnReadings::declined` (:207).
- Listener vocabulary: none (the module "knows nothing of the town"; file header).
- Candidate graphs: `TurnReadings { turns, gaps, declined, truncated }` (:194-203).
- Rule sources: Rust. Constants MAX_MOVES 8 (:15) and MAX_TURNS 16 (:17); CONTRACT_VERSION 2 (:7).
- Conflicts: `only()` returns None for a tie (`turns[1].confidence == best`), truncation or any gap (:228-230).
- Selection: `only()` is the single selector used by purchase_inquiry (interpret.rs:322), truth_question (speech.rs:256), binding (interpret.rs:276) and protects_deeds.
- Class: types and `only`/`protects_deeds` active. `TurnReadings::declined()` (:207) has no caller in crates/ ([static] grep): **dead**. `Turn::validate` has no production caller (only tests at turn.rs:265-325): **dead in production**. `TurnReadings::of` is used by the trait default only (see §3.1) and tests: **compat**.

### 3.6 crates/town/src/speech/interpret.rs (selection)
- Decision points: `interpret` gate (:662-694), `select_turn` (:696-746), `purchase_inquiry` (:320-346), `bind_questions` (:748-810), `interpret_one` (:812-1376), `binding` (:242-296), `select_questions` (:392-405), `readable` (:348-).
- Listener vocabulary: `profile.reads(m)` in purchase_inquiry (interpret.rs:327) and in `readable` (:348; profile.rs:78). The profile is the listener's `Profile` from `native_profile` / `learner_profile` (speech.rs:365-388).
- Candidate graphs: D1 to D6 of §2. The `Choice` carries the analysis, the `Reading` (reader, dialogue, graph, before) and the trace string (interpret.rs:1370-1376).
- Rule sources: Rust for every gate and threshold; data reached through dialogue constructions (turns.txt) and questions (questions.txt).
- Conflicts: attention margin 8 in select_questions (:393-395); equal questions are the same issue (`same_answer_issue`, :~ 760); otherwise unclear -> composition. A deed binding conflict (`truncated`, ambiguous_ref, unsupported) -> no binding (:248).
- Selection: first matching of D1, D2, D3, D4-5, D6, as in §2.
- Class: active. The `trace` string (interpret.rs:1370-1376) is diagnostic, built only when `proposed` is Some, which requires the lab (interpret_one, `self.lab.is_some()`).

### 3.7 crates/town/src/speech/expect.rs (the eighth file, plan/turn.rs, is §3.5, observe.rs is §3.8)
- Decision points: `Open::of` (:36-46: an AskWh with exactly one Asked role); `fits` (:51-60: Person <-> Agent|Patient|Recipient, Time <-> Time, Thing <-> Theme, Place <-> Place); `push` (:63); `bind` (:89: a fragment fills an open question if it fits, else it does not consume the question); `Suspended::after` (:162) and `resumes` (:171).
- Listener vocabulary: none (MCL messages and anchors only).
- Candidate graphs: up to MAX_OPEN 3 open questions per talk (:14).
- Rule sources: Rust.
- Conflicts: two open questions that accept the fragment both remain open for clarification (test at :205-214).
- Selection: `bind` at speech.rs:2811 consumes one; `resumes` at interpret.rs:819 decides what a short answer goes back to.
- Callers: `Open::of` at speech.rs:3639 and :3677; `push` at speech.rs:3679; `bind` at speech.rs:2811; `after` at speech.rs:3542; `resumes` at interpret.rs:819; `trades` at speech.rs:2804.
- Class: active. Not a reader of turns; it is the carry-over of open questions between lines.

### 3.8 crates/town/src/speech/observe.rs
- Decision points: `observe` (:50-62) and `verdict` (:64-78): truncated -> `Several` (:65); declined -> `Declined` (:66); no gaps and turns -> `Gap` (:67); not one turn -> `Several` (:68); no used message -> `Unobserved` (:69); message mismatch -> `Differs` (:70-72); links or slots or non-Direct scope -> `Unobserved` (:74-75); else `Same` (:77).
- Listener vocabulary: none beyond the reader's own.
- Candidate graphs: the turn graph of the listener (`read.turns.first()`, :51).
- Rule sources: Rust.
- Conflicts: the verdict is the observation; it changes nothing.
- Selection: none.
- Caller: speech.rs:1791-1793, inside `if self.lab.is_some()`, only for `player` readings. Output: `turns` in /why (session.rs:974-975).
- Class: **diagnostic**. Its outputs (`declined`, `truncated`) are not inputs to any decision (§0.3, §0.4).

---

## 4. Legacy share, recomputed (definitions; the engine run is not done)

- Numerator: the number of player turns in one check-talk exchange run whose `/why` block has `  reader: legacy` (the exact string, §1).
- Denominator: the number of turn rows in `turns.tsv` (one per player turn; check-talk.py:603-625 and :654-667). Every turn, including unobserved and silent ones, counts in the denominator.
- Reader per turn: from the transcript `<case>.txt` written by check-talk (run(), check-talk.py:549-560). Every `> /why` chunk is one turn (check-talk.py:575-580 requires one /why and one /parse per turn). The script that counts this is `lanes/S2/tools/count_legacy.py` (written, not run).
- Fixture at HEAD (docs/dialogs/exchange-controls.txt), counted by read-only grep [static, lanes/S2/logs/A2-static-1.log]: 38 `scenario` lines, 61 turn lines (60 `say` and one `whisper` or `say-to`), 1 `silence` line. Grammar: check-talk.py cases() (:68-180).
- Historical fixture (LOG.md:27, :1527, e9795c0): 36 scenarios, 57 turns, 315 expectations. HEAD therefore differs by +2 scenarios and +4 turn lines. The historical denominator (57) is not the HEAD denominator. Do not copy it.
- Expected HEAD denominator if every scenario runs: 61 turn rows (not verified; no run).
- Result at HEAD: **UNKNOWN until the engine run** (Phase 2). Static part is only the denominator above.

### 4.1 Reader-tally mapping of the historical figures
LOG.md:1527 says: 34 legacy, 19 turn, 3 composition, 1 unobserved (sum 57). The label set matches §1 exactly, and no `family` appeared in that run. Whether the historical run counted `/why` reader lines or another trace is UNKNOWN: the log does not say how it was counted.

---

## 5. Historical numbers

Source of the list: audit §3 line 58 ("Historyczny punkt odniesienia z Review 08"): 140 activities, 37 frames, 35 with typed rules, 31 direct MCL links, 15 leading to a language view, and LOG.md 57 turns / 34 legacy. Static values are from read-only counting (log: `lanes/S2/logs/A2-static-1.log`, and the awk command in §6). Counting used the kit's logic from `kit/inventory.py` (read, not run).

| Historical number | Computed where (file:line) | HEAD static value | Status |
|---|---|---|---|
| 57 turns (LOG.md:27, :1527, e9795c0, 36 scenarios, 315 expectations) | check-talk.py run() (:540-625) writes one row per player turn; turns.tsv written at :654-667. Not a stored number: it is the output of a run. | 61 turn lines in 38 scenarios in the HEAD fixture [static] | Not reproduced at HEAD. Engine run needed (Phase 2). |
| 34 legacy (LOG.md:35, :1527) | Per turn `reader` in `/why`: session.rs:964 <- speech.rs:1799 (`unwrap_or("legacy")`) <- interpret.rs:1376 (`reading.reader = Some(reader)`). | UNKNOWN (engine-dependent) | Phase 2. |
| 140 activities | kit/inventory.py:33-60 (activities = non-indented keys with a `  frame:` line in `world/packs/core/concepts/80-activities.txt` and `world/packs/demo/concepts/glass-and-ferry.txt`); printed at :104. | **140** = core 138 + demo 2 [static, replicated logic] | Matches the historical number. Note: golden.rs:20 asserts 138 for the core-only load (`worldgraph::load(["core"])`). The two counts differ by scope, not by error. |
| 37 frames | golden.rs:19 asserts `g.frames.len() == 37` for the core-only load. kit/inventory.py:34-38 counts `frame ` lines in world/packs/core/frames.txt. The loader is source.rs:659-700. | **40** `frame ` lines in core frames.txt [static] | Not reconciled: 40 lines in the file versus 37 frames loaded. Cause UNKNOWN (I read the frame loader's first match arms only, not the later filter). |
| 35 with typed rules | UNKNOWN. kit/inventory.py has no typed-rule counter; it keeps frame rows as strings (:43) and checks `requires`/`predicts` roles (:99-104). | Candidates [static]: frames with a `requires` or `predicts` row 38; with `predicts` 37; with `requires` 18; frames with a `role` row 39; rule rows `requires` 29, `predicts` 44, `role` 141. None equals 35. | Definition not reproduced. |
| 31 direct MCL links | kit/inventory.py:73 (activity -> direct legend events, legend kind `event` from docs/mcl-legend.tsv column 2) and :105 printed first number. | **31** activities with a direct legend event (37 legend rows map to an activity) [static, replicated logic] | Matches. |
| 15 leading to a language view | kit/inventory.py:74 (activity views = views of its events, from languages/en/families.txt `view` rows, event = 6th field) and :105 second number. | **16** activities [static, replicated logic]; the 16 legend events with a family view are Talk, Quarrel, Aid, Borrow, Lend, Buy, Sell, Build, Eat, Sleep, Labour, Arrive, Leave, Attack, Fight, Steal. | Differs by one. The kit header says it was written for e861d90, so either HEAD adds one view row for an activity or the historical definition differs. UNKNOWN which. |

Other data counts used above (all [static]): families.txt 8 `family`, 36 `sense`, 76 `attach`, 29 `view`; questions.txt 164 rows; turns.txt 845 rows; complex.txt 46 rows; mcl-legend.tsv 75 `event` rows (header excluded).

---

## 6. Read-only commands used

- Fixture counts (log A2-static-1): `grep -c "^scenario [a-z][0-9][0-9][a-z]\?$" docs/dialogs/exchange-controls.txt` = 38; `grep -c "^say \|^whisper \|^say-to "` = 61; `grep -c "^silence"` = 1.
- Activities, direct links and views (replicated kit logic, one awk over the files, run from `E:\Git\uknown-lingua`): `awk '<program>' world/packs/core/concepts/80-activities.txt world/packs/demo/concepts/glass-and-ferry.txt docs/mcl-legend.tsv world/packs/core/game.txt languages/en/families.txt` printed activities 140, legend rows mapping to an activity 37, direct-event activities 31, view-reaching activities 16. The program and its output are in `lanes/S2/logs/A2-static-1.log` (appended sections).
- Frames: `sed 's/#.*$//' world/packs/core/frames.txt | grep -c "^frame "` = 40.
- Rules: awk over frames.txt counting `requires`, `predicts`, `role` rows and frames holding them (§5).

---

## 7. Not checked

- The engine runs: no reader counts, no legacy share at HEAD, no reading of any case (Phase 2, after "BUILD OK").
- The full callers of `LanguagePort::read` (port.rs:394) and of `Turn::validate` beyond grep of `crates/`.
- The learner pool size of `Concept::every()` filtered by `< Concept::Post` (enum ordinals not mapped).
- Why 40 frame lines load as 37 frames (source.rs:659-700 read only in part).
- Why the view count is 16 here and 15 in the historical note.
- Whether `/parse` runs with the worldgraph thread switch on (CONTEXT §7.2): not checked.
- The LOG.md entry that gives 57 turns with `unobserved` (sleeping resident) is cited, not re-derived.

---

## 8. Objections and open items

1. CONTEXT §0 items 2, 3 and 4 need the corrections in §0 before S2 uses them (declined is read by the lab observer; truncated is read through only(); read_direct is partly data-backed and has a second, shape-free admission).
2. S2.md (Phase 2 A3) says `turns.tsv` gives the reader: it does not (§0.8). The reader comes from `/why`.
3. The historical 15 views is not reproduced; the static 16 needs the owner or S1 to say which definition the 15 used.
4. The 35 typed rules has no definition in the repository that I could find; S1 should define it or drop it.
5. The 37 frames versus 40 lines needs S1's answer (which is the frame count the audit means).

---

## 9. Deliverables

- This file: `E:\uknown-lingua-evidence\audit-v2-2026-12-20\lanes\S2\A2-REPORT.md`.
- Counting script (written, NOT run): `E:\uknown-lingua-evidence\audit-v2-2026-12-20\lanes\S2\tools\count_legacy.py`. Its `--help` text is argparse's (description and example). Reads `turns.tsv` and the `/why` `reader:` line of each `<case>.txt` transcript, and counts the fixture's scenarios and turn lines.
- Static count log: `E:\uknown-lingua-evidence\audit-v2-2026-12-20\lanes\S2\logs\A2-static-1.log`.
- No file in `E:\Git\uknown-lingua` was touched.

---

## Phase 2 setup update (after "GO phase 2")

- `tools/count_legacy.py` has now been run once, on a dev-smoke directory (`smoke/dev-smoke/smoke-4/full-s1`, 3 turns, output: turn 2, legacy 1, share 1/3). It is a driver test, not a measurement.
- The Wina seller scene is seed 1, profile full, `/cast keeper`: resident Wina Drayley (id 27, trade keeper, work Sarner Goods, Store) (`smoke/discovery/disc1.txt`, dev-smoke).
- Driver `tools/s2_run.py` and cases in `fixtures/cases.json` (89 cases, including the mandatory pairs, plus six Wina states = 95 units per profile and seed) are written. Only three non-decisive lines were run (dev-smoke). `smoke/dev-smoke/dry-all` holds the generated scripts for every case (dry run, not run).
- Smoke finding: "Hi." and "Good morning." are read with reader `turn` (courtesy via `read_direct`, D3), "What is your name?" with reader `legacy`.
