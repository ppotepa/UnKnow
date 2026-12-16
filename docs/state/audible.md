# Sound in the game: the two buttons, and when the music plays

State on 2026-12-16. The owner's brief: the sound track was pushy and should be background; a button to turn the music off and one to turn the sound off, top left.

## The player's setting

- `crates/app-game/src/audible.rs`: `Audible { music, effects, volume }`, held by `Game::audible`. Both on and the volume at 100 by default. It is the player's, not the world's: in no hash, save or chronicle.
- Options: `--music 0|1`, `--effects 0|1`, `--volume 0..100` (percent of the music's usual level; steps and speech keep theirs). `--mute 1` still opens no sound device at all. The launcher has a row for each.
- Two buttons, "music" and "sound", in the top-left corner of the world, 2 px from its edges, below the status bar of the full layout. `audible_rects(g)` gives them; there are none under a window, the register or the research panel. Off: darker paper, faint text and a line through the word, so it reads without colour.
- `side::click` asks `audible::click` first: a left click on a button flips its setting and is taken, so the player does not walk there.
- The probe's `state` has `audible music=on effects=off volume=100` (docs/probe.md).
- Not built: a hover look, a key for the buttons, a volume control inside the game, the setting remembered between runs (the launcher remembers its rows).

## When the music plays (`crates/app-game/src/music.rs`, `Sound::cues` in main.rs)

- Themes in play: Day, Night (21:00 to 05:00), Tavern (inside one), Tension (the town's mood at 40000 or more) and Fear (a fright; six seconds, with its stinger). A calmer theme must be wished for three seconds before it replaces the current one; Fear comes and goes at once.
- A talk changes no theme. Before, every talk switched at once to Friend or Stranger, each in another key and tempo. Now the music keeps its theme and steps back to half its level (`TALK_DUCK`) while the talk lasts.
- A run starts on the theme of its place and hour. Before, it played Hearth for four seconds and then switched.
- Friend, Stranger and Hearth are no longer asked for by anything. Their scores stay in the audio crate (tuned with the rest), and Hearth's stinger is still the dinner bell. Where they should play is an open question for the owner (Hearth inside a home is one candidate).
- Day is calm by default: level 1 (bed, bass and the tune). The light percussion comes at mood 20000, the second tune at 30000.
- The music rests (`Breath`): after 75 seconds of music, at the next end of the theme's loop, it fades out for 40 to 80 seconds (drawn from the seed and the count of rests), then the theme comes back from its first bar. Tension and Fear end a rest and take none.
- The speech blip sounds only for a line of the player's own talk (`Music::blip`, in the key of the playing theme). Before, every bubble of the town's chatter gave a blip at a random pitch.
- With the music off no stinger sounds; with the effects off no step and no blip.

## Tests

- audible.rs: the buttons lie in the world, clear of each other and of the bar, at 960x540 and 640x480 in every layout; a click flips one setting and the player stays; a click beside them reaches the world; drawing changes pixels only inside the buttons; off differs from on; the options parse.
- main.rs: with the music off the output is near silence; with the effects off a step adds no note.
- music.rs: the director's themes and levels; a rest starts only after its time and at the end of a pass, lasts 40 to 80 seconds, and repeats for a seed; Fear and Tension end a rest.
- crates/audio music.rs: the volume, the duck and the rest change the level as said; after a rest the theme starts from its first bar.

## Not checked

- Listening. No one has heard the rests, the duck or the buttons in the running game yet: the checks above are tests and one picture of the buttons.
