# OP: polish (`idiolect`, `ladder`, `deceit`, `turns`)

All four behind their switches (off: byte for byte as before); `full` has them on.

**1 idiolect.** `town/src/idiolect.rs` `opener_now(seed, line, who, person)`: the resident's filler ("Well,", "Er,") is kept for a line only on a draw (salt `0x1D10_1EC7 ^ 0x0FE2`): 20% talkative, 12% plain, never terse, never on two lines in a row (the draw of the line before is the same draw, so no state). Hook: `speech.rs` `vocab_of` zeroes `Idiom.opener` for the lines without one. `realize.rs`: no filler before a one-word line (greeting, farewell, bare answer have no filler: it is for `Assert` only). Lab `organic-od` host: "Er, the inn is ..." once in five lines (was every statement). Test: `idiolect.rs` `an_opener_comes_on_about_one_line_in_five...`.

**2 ladder.** `answers/fallback.rs` `answer_back`: "Yes." to "Do you want the X?" gives the price when the resident holds X (`held_price`: the price said is the offer; not reached in a lab line, as a host holding the thing is sent to "the owner" first: untested), else who would know (the ladder), else "I don't have Xs."; "No." closes ("Never mind." / "No harm done." / "Oh, it is fine!" by register). Lab `organic-of`: "Yes." "I don't know." -> "I don't have books." Tests: `of_tests.rs`.

**3 deceit.** `deceit.rs` `chance(honesty, held, entrusted, liking, trust)`: honest (60 and up) never; dishonest (below 30) with a scarce thing (one to three held, or kept for another) and an asker it dislikes (liking below 0 or trust below -20): 20%; neutral 8%; plenty or liked, rarely or half. The put-off in sight is now "I don't sell the notebook." (no "tomorrow"). `reply.rs` `bring()` now also asks `deceit::lie` (the way residents ask one another for a thing). Count in a 10-day `--profile full` run, seeds 1 and 2: 0 and 0 in 282 and 275 replies: only about 4 requests for a held thing reach `lie()` in 10 days (residents ask each other for a thing seldom; 24 "bring" requests, most for what is not held), so the chance cannot show; the unit tests count about 1 in 5 (`og_tests`).

**4 turns.** `turns.rs` `destination`, `ERRAND_FOR`, `Turns.gone`; `speech.rs` notes the resident when its leave-taking is said, `Chat::take_gone`; `lib.rs` `chat_tick` ends the player's wait and `Sim::send`s the body (work: its workplace; hunger: the inn, else home; late: home; grudge: stays) for 20 minutes. Test `turns_tests.rs` `a_resident_who_says_it_must_go_is_sent_to_work_and_not_before`.

**Pins.** `golden/profile-full.txt` re-recorded (three seeds); no other pin moved.

**Left.** Lies stay at zero in the headless run because no resident asks another for a held scarce thing often enough; "It is spoken for." has no wording; the filler probability for plain residents cannot be told from talkative ones inside the lab beyond the profile.
