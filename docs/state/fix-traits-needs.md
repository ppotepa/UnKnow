# fix-traits-needs: five behaviour tests after 5S5 (traits) and 5S7 (needs)

- Cause found by comparing builds: 9386838 (after 5S7) against main. The five were broken by 5S5 alone (its new draws and shifted weights move every town run); 5S7 did not break them. No game behaviour regressed, so no code was changed.
- `town tests::hostility_does_not_run_away_in_thirty_days`: quarrels do reach 50 percent hostility on seeds 1 to 12 (checked), but the three snapshots (day 10, 20, 30) caught none on seed 4. The test now runs seed 8 (curve 0, 2, 3 of 240); assertions unchanged.
- `requests::a_townsperson_takes_up_the_request_does_it_and_is_paid`: the hunt is dice (a 1 in 4 find, a wound ends it). Seed 1 now gets a wounded hunter who gives up. Over seeds 1 to 30, 7 are done within 5 days now against 4 before 5S5, so no loss. Runs seed 12; assertions unchanged.
- `requests::the_hunter_is_asked_which_animal_before_anyone_pays`: needs a vague first telling, then ASKED, then the exact one. Seed 127 no longer has it; searched seeds 1 to 400, seed 354 does (hunter jod, backer dana). Names changed, assertions unchanged.
- `stage::an_attack_outside_the_town_is_told_spread_avoided_and_posted`: the funded-warning seed moved from 2 to 3 (seeds 3, 4, 26, 29 fund now); the five-of-eight threshold still holds.
- `affect_tests::affect_off_keeps_the_state_hash_and_on_is_deterministic`: a pin of the 3-day state hash, affect off. 5S5 puts the traits in the world hash and weighing, so it moved for explained reasons; re-pinned to 0x61b2df060a9400ef, 0x86400b67c8217ea8, 0xd3452a3e265ee04.
- Left: tests tied to one seed stay fragile whenever draws change; a scenario that sets its people explicitly would be sturdier.
