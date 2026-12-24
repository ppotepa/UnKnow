# Profiles

The headless CLI parses options before selecting an execution mode. Its setup validates weights, output paths and option combinations, then dispatches the prepared request to the ordinary run, probe, saved session or recorded run.


The owner's decision of 2026-12-16 (FOUNDATION section 4, number 51): the game's default is the complete game, `--profile full`. A second profile, `dev`, is the behaviour from before profiles. Further `dev-*` profiles ease the testing of one thing each.

A profile is a bundle of options. It supplies defaults only: an option given by hand (`--will`, `--learn`, `--memory`, `--leader`, `--speech`, `--living`, `--affect`, `--nested`, `--attention`, ...) always wins over the profile, flag by flag, so `--profile full --will rules` is the full game with the rules choosing. The profile is expanded into plain options before either binary reads its arguments (`crates/town/src/profile.rs`: the table `PROFILES`, `expand`), so there is one path through the options. A wrong name ends the run and lists the valid ones: `unknown --profile fast; use full, dev, dev-talk, dev-economy, dev-leader, dev-mind, dev-fast`.

Defaults: `uknown` (the game) starts as `full`, except under `--demo`, a scripted demo, which keeps `dev` (its old speech and plain town). `uknown-headless` (the measuring and test tool, on which every pin and golden stands) starts as `dev` and accepts every profile.

A headless save stores the expanded stateful settings used to build the town, including memory, organic features and leadership. Resume reuses those settings through the same setup as an ordinary run. Older saves without these optional settings retain their previous defaults.

## The profiles and their exact flags

Flags shown are what the profile adds in front of the command line; a flag you give is not added. "G" marks a flag only the game reads, "H" one only the headless tool reads.

| Profile | Adds | For |
|---|---|---|
| `full` | `--living on --speech organic --affect on --will net --learn bandit --memory on --nested on --leader neurotic --organic all`, and in the game `--attention on --lived 60` (G) | the complete game |
| `dev` | nothing | today's behaviour of each binary; the pins, goldens and the 100-day runs |
| `dev-talk` | `--living on --speech organic`, `--speech-metrics` (H) | testing the speech |
| `dev-economy` | `--living on --speech old --leader off` | testing the ledger and food |
| `dev-leader` | `--living on --leader neurotic`, `--state` (H) | testing the chain and the tasks (the leader needs the living world) |
| `dev-mind` | `--will net --learn bandit`, `--state --person-reward` (H) | testing the minds |
| `dev-fast` | `--living on --speech organic --affect on --nested on --leader neurotic --attention on` | quick iteration: full without the net and without memory, attention on |

Off in `full`, as the owner set it: `--lingua-choose`, trained weights (`--weights`), acts (6S2), groups (6S9), and the measurement-only options (`--state`, `--person-reward`, `--collective`, `--train-log`, `--pairs`). The scenario stays the ordinary town.

What `full` turns on, and where each is described: the living world and organic speech (the game's own defaults already), the feelings model, `--will net` with `--learn bandit` (7S4), `--memory on` (5S8), `--nested on` (belief about belief, 5S9, wired by this packet), `--leader neurotic` (6S11 and 7G8) and `--attention on` (7S1). Attention follows the player in the game only: the game calls `Life::set_attention` with the player's tile at the start and `move_focus` with it on each step. The headless tool has no player, so `--profile full` leaves attention off there; `--attention on` by hand (or `dev-fast`) centres it on the middle of the map.

## How to add a profile

Add a `Profile` to `PROFILES` in `crates/town/src/profile.rs` with its flags (mark a flag `game(..)` or `headless(..)` when only one binary reads it), add a row to the table above and to the options section of `README.md`, and make sure the test `names_parse_and_an_unknown_one_lists_the_valid` in that file lists the new name in the error message (the integration test `crates/app-headless/tests/profile.rs` names them too). A profile that moves the state hash must not be `dev`: `dev` adds nothing, and its test (`profile_dev_is_a_run_with_no_option_on_seeds_one_to_three`) fails if it ever does.

## Tests

`town::profile::tests` covers profile parsing, unknown profiles, explicit options and flags a binary does not know. `app-game` covers the Full default and step-by-step player attention. `crates/app-headless/tests/profile.rs` compares Dev with the default command on seeds 1 to 3 over ten days. It runs each of the same three seeds twice under Full, checks ledger reconciliation and independently requires zero median daily hunger before checking `golden/profile-full.txt`. It also covers explicit overrides and the unknown-profile error. The app-game test modules still start without a profile. In the game executable, `launch_args` applies the Full default.

The measures of `full` against `dev` with the same living world and speech are in [measures/profiles.md](measures/profiles.md); what is built and what is not is in [state/profiles.md](state/profiles.md).
