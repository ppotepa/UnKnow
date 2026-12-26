---
name: probe
description: Drive and check the game through its development probe (text over TCP) instead of screenshots. Use to see what the game does after a change to rules, dialogue, the world or the simulation, and whenever asked what the game state is. Pictures only for layout changes.
---

# probe: drive and check the game as text

Use the probe to check game behaviour. Send commands, read the text back, compare. Do not take screenshots to find out what happened in the game; a picture costs more to read and cannot be diffed. Use pictures (ui-shot) only for a change to layout or to how a screen looks.

The protocol and every command are in [docs/probe.md](../../../docs/probe.md). The client is [scripts/probe.ps1](../../../scripts/probe.ps1).

## Commands

Build and start a headless game, run a file of commands, and stop it (the script always stops a game it started when `-Stop` is given):

```
pwsh -NoProfile -File scripts/probe.ps1 -Start -NoWindow -GameArgs "--seed 1 --living on" -File session.txt -Stop
pwsh -NoProfile -File scripts/probe.ps1 -Start -NoWindow -Command state -Stop
pwsh -NoProfile -File scripts/probe.ps1 -Command state look          # a game already running on the port
pwsh -NoProfile -File scripts/probe.ps1 -Stop
```

Run from the repository root. Build output goes to `<drive of the checkout>\Build\unknow\<checkout>\probe` (`-Target` changes it); the script refuses a target on C: and one inside the repository. Several commands: use `-File` (one command per line, `#` for comments) or PowerShell's array form. `pwsh -File` does not bind several `-Command` values reliably.

## Reading the result

- Responses are printed as the game sent them. A line starting with `err` is an error; the script exits 1 on one, on a timeout, and when no game answers.
- Check the words of the answer, not whether something ran: `state` lines for the facts (`player`, `person`, `thing`, `line`, `toast`, `card`), `examine` for what is on a table, `wait` for time passing.
- Check the same run twice when a result matters: with `-NoWindow` the same seed and commands give the same answers, so a difference is a real change.
- To check a rule, state what it should say before the commands run, then compare the lines to that.

## Traps

- Do not use `-Start` without `-Stop` unless the task needs the game left running; then tell the user the port and that it is running (`-Stop` ends it).
- The probe is built only with the `probe` feature. A "no game answers" error with `-Start` means the build or the start failed; read the message.
- `wait minutes=1440` advances a full game day in one command; a long wait may need `-TimeoutSec 300`.
- Do not start the game by hand in the shell (a GUI exe does not wait); use the script.
- Never build on C:; use the script's target, or `-Target` on the build drive.
- A headless game paints a frame only at `shot`; `step` moves the game alone. A talk on the street takes the colours of the people from the last frame painted: take a `shot` on the street before `key E`, or the first picture of the talk shows them in the colours of walls and ground and only the second in their own. A `shot` waits until the picture is whole, the picture through the eyes of a talk included.
