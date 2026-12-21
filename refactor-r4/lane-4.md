## Lane 4 — Apps, platform and grammar (12 cards)

**4.1 Memory export keeps foreign files — H41**
- Write: `crates/app-headless/src/chatlab/session/memexport.rs` and its tests.
- Do: new names are reserved without replacing foreign files. A missing index is told apart from an unreadable one. The last complete index and the retry/cleanup list are kept until the operation ends. Only confirmed own files are deleted. No sweep of `*.mem`.
- Tests: resume the `:98` case after removing the cause; a taken name with foreign content; an unreadable index; a delete error; /undo, /reset and /seed kept.

**4.2 A save is published whole even without hard links — H42**
- Write: `crates/app-headless/src/save/publish.rs`, `save/tests/guards.rs`, new `save/tests/publish.rs` (mod line in the `save/tests` module file).
- Do: a narrow injectable `trait Link { fn link(&self, from: &Path, to: &Path) -> io::Result<()> }`, with the real hard-link implementation. `Unsupported` → an explicit `NoSafePublish` error. No plain rename, and no target created before its content exists.
- Tests: forced unsupported, access denied, failure before publishing. A read at the moment of publishing sees no target or a complete Save that decodes and resumes. A foreign target stays untouched.

**4.3 Script lines exact and overflow-safe — H43, H44 (C-SHIFT)**
- Write: `crates/app-headless/src/chat_script.rs`, `crates/app-headless/src/save/cli.rs` (the `shifted` caller only).
- H43: match the addressee on word boundaries of the original. Compare normalised copies. Tie the longest matching name to the end position in the original.
- H44: guard before multiplying, `checked_add` for both shifts, the whole script validated before the first command, with line numbers kept.
- Tests: `lines_are_read_with_or_without_an_addressee` with 1 and 4 × İ, a multi-word name, `TO`, combining marks, a non-BMP character; `+213503982334601 07:01`, hour `u64::MAX`, `+2 08:30`, a bad second line after a good one (readable error, nothing executed, no file); the two existing time tests kept.

**4.4 A wait's end is computed once and checked — H45 (C-WAIT)**
- Write: `dialogs/scenario.rs`, `chatlab/command.rs`, `chatlab/session/speech.rs`, `dialogs/play/lab.rs`, `chatlab/session/commands.rs`.
- Do: the parser and both labs use `wait_end`. In ChatLab a refusal is an `Err` event, so the log rule in `commands.rs:25–31,70` holds.
- Tests: the boundary of each unit, `/wait 18446744073709551615s`, crossing midnight, `/wait next day`; state, clock and log after a refusal.

**4.5 /why tests tell one candidate from a full choice — H46 (after SP4)**
- Write: `chatlab/session/why_facts.rs` (tests), `chatlab/inspect/tests.rs`.
- Cases: no trace → `none`; one complete turn; a real tie; one candidate with a gap; truncation; an over-limit refused turn → `unspecified`. Confirm the player-only observation (`route.rs:134–153`) first. Check `used_moves` and `observer_moves` and a stable order.

**4.6 Keyboard: the first letter after T; W released by what was pressed — U41, U42**
- Write: `crates/app-game/src/main.rs` (event loop extraction only), new `crates/app-game/src/input_batch.rs` (mod line in `main.rs`), `side/say.rs`, `side/say/letter_tests.rs`; `crates/platform-win32/src/{lib,state,keymap,focus_tests}.rs`.
- U41: a testable `fn apply_batch(...)` used by `run`. Only the character that came from the opening `PressLetter(Talk,'t')` is dropped. No timer.
- U42: release by the key actually delivered as held, whatever the modifiers are at key-up. After a lost focus there is no second Release. No `WindowState` borrow across re-entrant WinAPI calls.
- Tests: `PressLetter(Talk,'t')`, `Press(WalkUp)`, `Char('t')`, `Char('w')` → the draft is exactly `w`; `t` then `ż`; poll boundaries; T and Shift+T; paste; close and reopen; "tt"; AltGr+Z; Enter; Esc. W → AltGr → release W; AltGr+W with no movement; W → focus lost → late key-up; press again. One release per held key.

**4.7 Output files reserved together; the probe never blocks a frame — U43, U44**
- Write: `crates/app-game/src/{main,main_session,journal,journal_tests}.rs`, `probe/{protocol,machine,transport,tests}.rs`.
- U43: check every active output (log, record, chronicle, probe-log) before the first open. Default names check every reservation at each suffix. Path errors are told apart from collisions.
- U44: keep the unsent tail of a reply and its position between polls. Take no new command before the reply is settled. Write readiness is kept apart from `busy`. On quit, "bye" and "end" are finished, or a transport error is reported.
- Tests: three pairs of outputs plus the suffixed version, relative paths; explicit-name conflict leaves content untouched; `b.log` taken and `b-2.log` reserved → `b-3.log`. A test writer giving partial → WouldBlock → ok: poll returns without sleeping, identical bytes, one execution, no extra headless step.

**4.8 Split qa_tests.rs — U46 (pure move)**
- Write: `crates/app-game/src/qa_tests.rs` (facade: shared setup, sizes, tables), new `qa_tests/{keys,waiting,mouse,vocabulary}.rs`.
- Cut by declarations and attributes. Both CSV paths and `live_tests.rs:210–218` are kept. No re-recording. Report the meaning of the two identical `dead_labels` assertions at 960×540; nothing is removed. Every file ≤600 lines, with the 10 tests unchanged.

**4.9 Construction cost cannot overflow — L44**
- Write: `crates/grammar/src/{spec,chart,chart/alternatives}.rs`, `grammar/src/tests/search.rs`.
- Decision (K): the spec penalty stays `u32`. Internal sums use `u64` (in `best_roots` and `alternatives.rs:104–113`, `chart.rs:288–301`). The tie rule for valid data is unchanged.
- Tests: two constructions `seq N`, penalties 4294967295 and 0, one N token with penalty 1 → the 0 one first, for `parse` and `parse_alternatives`; the exact `u32::MAX` sum.

