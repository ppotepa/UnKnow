# Interface QA tests (packet QA, part B)

The tests live in `crates/app-game/src/qa_tests.rs` and answer the rows Ratio, Sameness, Keys and Waiting of section 7 of `ui-implementation.md`. They read no file at run time: the digest tables are included when compiled and the swapped layout table is a constant in the test. Run them with `cargo test -p app-game qa_tests`.

## Tests

| Test | What it shows | Result |
|---|---|---|
| `the_world_is_six_tenths_of_the_width_within_a_pixel_at_every_size_and_table` | At 640x480, 960x540, 1280x720, 1920x1080 (and four more sizes) and for the default and the swapped table, the world is 60 percent of the width within one pixel, spans the full height, and the side is the rest. | pass |
| `every_row_of_both_digest_tables_gives_its_line_at_two_sizes_and_with_the_swapped_table` | All 24 rows of `digests-live.csv` (the 21 of `digests.csv` come first) give their recorded line at 960x540 and 640x480 with the default table and at 1280x720 with the swapped table (side parts reordered: chat, book, focus, status). The session digest is the same on all three screens. | pass |
| `a_player_who_presses_only_shown_keys_reaches_every_page_the_board_a_trade_and_a_talk` | From a new game, only keys named by the key strip at that moment are pressed (the window footers are made from the same pairs). It reaches every book page, the board's window and an entry read, the trade window, and a talk, and leaves each by Esc. Run at 960x540, 640x480 and 1920x1080. Keys it wanted and the screen did not show are printed. | pass |
| `no_shown_key_does_nothing` | At each stage of that play, every key of every label shown is pressed on a replay and compared with letting the frames pass. Passes when the only label with no effect is Arrows in the board's list of offers (known fault 2). | pass |
| `a_talk_kept_waiting_follows_the_table_of_wait_rs_for_several_people` | The same talk with 14 people (seeds 1, 2, 127, several warps): a short pause (30 percent of the wait) then a line gets a hearing (mood Attending, reply Tell); a long pause (80 percent) is Restless and the line is refused; an overlong pause ends in leaving at the wait's end, with the player told, and a chronicle line `OP TALK_LEFT ... why:patience waited:N because:#...`. People who wait longer by `wait.rs` stood the pause longer. Two runs of each talk agree, hash included. | pass |
| `strictly_no_shown_label_is_dead` | Same as `no_shown_key_does_nothing` but expects no dead label. | ignored, fault 2 |
| `strictly_every_wanted_key_is_shown_at_every_size` | Expects that the play never needs a key the strip does not show, at four sizes. | ignored, fault 1 |

Totals: 5 pass, 2 ignored on purpose (run them with `-- --include-ignored` to see the faults). Workspace: 948 passed, 0 failed, 10 ignored.

## Faults found

Game code was not changed.

1. **The key strip drops keys at 640x480.** Steps: new game (`--seed 1`), frame 640x480, default table. In the street the strip shows `WASD, E, T, Arrows, H`: the book letters (CIPRJ) are missing. After Tab opens the book, the strip still shows the same five, so neither Esc (back) nor Tab (to the chat) is shown. Expected: the strip keeps the keys that leave a screen (Esc, Tab) and the book letters at the smallest size, or drops lower-priority words first. At 960x540 and 1920x1080 nothing is missing. The test plays on by keys that the screen does not show (Tab, arrows) only after noting the miss. Test: `strictly_every_wanted_key_is_shown_at_every_size`.
2. **Arrows shown where they do nothing.** Steps: walk to the board, press E. The list of offers has one row, yet the strip names Arrows; Up, Down, Left, Right change nothing. Expected: the strip does not name keys that cannot do anything there. Related and lesser: in the trade window and in a talk's composer, Left and Right do nothing while Arrows is shown (Up/Down work), and in the chat Down does nothing at the top of a short list; these label a group of keys of which one half works, so the test does not fail on them. They are printed with `--nocapture`. Test: `strictly_no_shown_label_is_dead`.
