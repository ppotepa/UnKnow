//! The text of `--help` (moved out of `main.rs`).

pub(crate) fn print() {
        println!("uknown-headless [OPTIONS]\n\
  --seed N                  World seed\n\
  --size N                  World size (32 to 128)\n\
  --people N                Town population (1 to 200)\n\
  --days N                  Days to simulate (1 to 10000)\n\
  --log PATH                Write the chronicle\n\
  --record PATH             Write legacy choice records\n\
  --record-run PATH         Write a strict replayable run record\n\
  --group-conversations     Enable opt-in group conversations\n\
  --will rules|net|compare  Who chooses intents (default rules)\n\
  --learn off|bandit        Whether the minds learn from outcomes (default off)\n\
  --affect off|on           The affect model: appraisal, recovery, effects on talk (default on)\n\
  --scenario town|road|towns The world to generate; towns is two towns with a road between; road is The Road to Somewhere and turns --living on (default town)\n\
  --speech old|organic      Which speech system runs: the old talk paths, or one perceived emission path (default old; recorded in saves)\n\
  --culture off|on          Learned social expectations of each person, slowly moved by what they live (default off; recorded in saves)\n\
  --probe                   With --scenario road and --days D: matched probes of the expectations; --swap-starts swaps the two localities' start values\n\
  --living off|on           Real things, mutable terrain and a ledger with daily work and meals (default off)\n\
  --without LIST            Paired control: remove axe, spade, food and/or wood at day 0 (comma separated; needs a living run)\n\
  --script FILE             Run a chat script with a visitor in the town (turns --living on): HH:MM say|whisper|call [to NAME] TEXT, HH:MM goto PLACE; +N HH:MM is N days after the first day; times must not go back\n\
  --player-script all       A scripted player does every operation each day (turns --living on) and the totals are checked against the ledger each day; exits 1 on a difference\n\
  --save-at DAY:HH:MM PATH  Save the run at that game time (day 0 is the first day, from 06:00) and stop\n\
  --resume PATH             Resume a save (options come from it); --days N runs on to the end of day N\n\
  --predict-log PATH        Write every resolved prediction (pred ...) and a summary per day (pred-day ...), with the Brier term scored before the update; read-only, no hash change\n\
  --lingua-choose           A small integer model chooses among the composer's gated variants of a line (8L1); off by default, off changes nothing\n\
  --pairs PATH              Write the training pairs of each day (composer lines with their reading, typed lines with their reading and repair); read-only, no hash change\n\
  --speech-log PATH         Write the organic speech records (emit and heard lines) at the end of each day; check them with trace speech PATH\n\
  --fixture flour|flour-no-player|flour-far|flour-far-no-player  Start from the Missing Flour fixture (six people, the inn at noon of day 2) instead of a generated town; use with --speech organic\n\
  --speech-metrics          Print measures of speech at the end: lines per resident per day, exact repeats, distinct share, no-motive share, chat answers (per-mille)\n\
  --middle                  Everyone in the generated town has a middle character and middle neuroticism (the town of the seeded tests)\n\
  --state                   Each morning: the town's true state beside the one a reader of the board holds, and the gap (a line on the run and in the chronicle; read-only)\n\
  --profile NAME            A bundle of options, each of which an option given by hand beats: dev (default here: nothing added), full (the complete game, without attention: no player), dev-talk, dev-economy, dev-leader, dev-mind, dev-fast; see docs/profiles.md\n\
  --nested off|on           Belief about belief (5S9): chains noted from tellings, used when asking whom (default off; moves the hash)\n\
  --attention off|on        Levels of cognitive detail (7S1) around the middle of the map, as there is no player (default off; moves the hash)\n\
  --memory off|on           Recall counts, emotional weight, and heavy beliefs kept as rumours after their source (packet 5S8; default off)\n\
  --leader off|calm|neurotic  Each morning the villagers report to a leader who posts tasks, hires and pays wages (packet 6S11; off by default)\n\
  --chain off|on            The leader's chain of 6S8 (reports, tasks, hires, answers, deliveries): on is --leader neurotic unless --leader is given (default off)\n\
  --council N               A council of N people (2 to 9) in place of one leader (packet 8S1; turns the chain on): its members hear different reports, sit every 3 days, and vote the tax and the decrees by majority; its chair has the median character\n\
  --plant-rumour WHO:DAY    On that day (1 is the first) the person WHO is given one rumour, an incident at the square held as hearsay (E-05)\n\
  --plant-false WHO:DAY     On that day the person WHO is given a false belief held as told: that the next person feels contempt for the one after (E-06)\n\
  --newcomer N|TRADE        Before day 1 person N (or the first of that trade) becomes a newcomer: trade newcomer, no relation, belief or memory of them held by others, none of theirs of others (E-14; use with --integration newcomer)\n\
  --remove-person N|TRADE   Person N (or the first person of that trade, e.g. baker) leaves the town at the start: no work, meals or talk of their own, and the leader's chain stops asking them (E-08; needs --living on)\n\
  --no-talk                 Residents do not speak of their own accord, nobody meets and no tidings come from afar (E-09)\n\
  --integration WHO         Each day print the integration of person WHO (a number, or newcomer: the first person with that trade) beside the median villager: trusted_by, known_by, talks (E-14; read-only)\n\
  --memory-cap N            Limit each person to N held beliefs (E-10): at the end of each day the weakest by confidence, then the oldest, are dropped\n\
  --leader-change DAY       On that day the office holder changes, to a leader of the other kind (needs --leader)\n\
  --train-log PATH          With --will net or compare: each weighing's 138 inputs and its day's reward, for mind-train (packet 7S4; read-only)\n\
  --weights FILE            With --will net or compare: the trained readout weights from mind-train (packet 7S8); refused when made for another seed; off by default\n\
  --person-reward           Each morning: the reward of each person for the day before, in thousandths (a line in the chronicle, the first five on the run; read-only)\n\
  --timing                  Print wall-clock latency per game-minute tick and per morning (microseconds)\n\
  --events PATH             Write one row for each happening (PATH) and each line said and heard (PATH.said), with no hash, for scripts/same_run.ps1
  --retain-log              Retain written log lines in memory\n\
  --verify-record PATH      Verify a decision record or run\n\
  --verify-run PATH         Strictly verify and replay a run record\n\
  dialogs ...               The dialogue lab: dialogs --suite FILE [--profile P] [--out DIR] | --compare A B | --sample N --seed S\n\
  --help                    Show this help");
}
