# OC: turns (`--organic turns`)

What exists: `crates/town/src/turns.rs` keeps what a resident owes in turns (prompt, closing, afterthought, return, leave-taking, woken answer), `Chat.turns` (hashed only with the switch on). Hooks in `speech.rs`: `say_with` and `speak` (a resident's question is owed an answer), `follow_up` (the player's line settles it; a question back cuts it off; a line to a sleeper is owed a curt answer), `tick` (`turn_lines`, through `line_in_the_way`, so no two talk at once), `speak` (walked-on residents do not answer for 5 min; quotes restored), `due`/`waiting`. Words: `lingua/english/lead.rs` (round-trip tested). Episodes (`episodes.rs`): `Ending::Left` when the resident ended the talk; `heard()` keeps a talk the resident never spoke in; open quotes kept in the episode and restored when the talk reopens within the day. Tests: `turns.rs`, `turns_tests.rs`, `episodes.rs`, `lead.rs`.

Lab (`docs/dialogs/organic-oc.txt`, seed 1; before `dev-talk+episodes`, after `+turns`):
- "Can I have some?": "Which one do you mean?"  ->  + "Well?" 28 s later, "Never mind." about 55 s after that (patience from traits and mood).
- "How much is the bread?" (gossip 100): "The bread costs 2 coins."  ->  + "Oh, and I have eight loaves." 5 s later; none at gossip 0.
- Six "Where is ...?" in a row (host at work): all answered  ->  after the fourth "I should get back to work.", then no answer for 5 min; hunger 95: "I must get something to eat."; the episode ends as Left.
- "Can I have some?" then "Where is the shrine?": ... "The shrine is Shrine of Aelur."  ->  + "Anyway, which one do you mean?" (once).
- 23:30 "Hello." / "Hello?": silence twice  ->  "Go away, I'm sleeping." then silence.
- bread, flour, wait 15 min, "I will take the cheaper one.": OB: "The bread costs 2 coins." (no sale)  ->  "Here you are." (the quotes came back).
The lab's `wait` now lists what the resident said unprompted.

Left: "walks on" is speech only (the body is not sent anywhere; `motive.rs` has no new candidate kind); the afterthought is the stock after a price; the lab's `say` runs to the next minute mark, so waits of 10/30/90 s read from the "after N s" of the transcript.
