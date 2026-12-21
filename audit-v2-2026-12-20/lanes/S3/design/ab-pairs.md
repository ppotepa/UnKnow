# Mind A/B pairs (design)
Pattern per pair: initial state = same seed, same `--profile full` minus the one flag, same scripted turns (dialogs suite or chat-lab script). One variable only. Logged: `minds decisions` line, chosen intent per resident turn (`--record-choices`), `state hash`, replies.
| pair | variable | causal influence looks like | no influence looks like |
|---|---|---|---|
| will rules vs net | `--will` | different chosen intents on >=1 resident turn where net points exceed margin; hash differs | identical choices; only `Compare` counters differ |
| net vs compare | `--will net` vs `compare` | compare equals rules choices (compare "changes no choice", minds.rs test :1284) | any choice difference = engine bug |
| learn off/bandit | `--learn` | weights drift after `credit`; later choice differs after enough credited outcomes | no change within the horizon (horizon must be stated) |
| weights file (headless) | `--weights` | choice differs from default net | identical |
| affect on/off, memory, nested | one flag each | answers differ for questions touching it | identical text |
Positive control: a pair known to differ (rules vs net with a forced heavy net, `net_max` raised in a copy). Negative control: baseline vs baseline, and a flag that is known observation-only (`--predict-log`). Missing observable: choices are visible only with `--record-choices`/`minds decisions`; `/settings` does not show will/learn, so argv is the proof.
Honest limit: `--weights` untestable in the client (absent from app-game).
