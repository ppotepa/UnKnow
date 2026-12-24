# Development probe

The probe lets an agent or a developer drive the game as text: send a command over TCP, read back what the game says, and check the result. It is built only with the `probe` feature, so the shipped game has no listener. The client is [scripts/probe.ps1](../scripts/probe.ps1); this page is the protocol the game must follow.

## Why text, not pictures

A picture of the game shows one frame, costs many tokens to read, and cannot be compared exactly. The probe answers the same questions as text: where the player stands, who is near, what was said, what a toast or card says, what the research panel holds. Text can be diffed between two runs, and with `--no-window` the same seed and the same commands give the same answers. Pictures are for layout changes only (see [ui-shot](../.claude/skills/ui-shot/SKILL.md)).

## Build and start

```
pwsh -NoProfile -File scripts/probe.ps1 -Start -NoWindow -GameArgs "--scenario road"
```

`-Start` builds the game with `cargo build --release -p app-game --features probe --target-dir <build folder>` (`<drive of the checkout>\Build\unknow\<checkout>\probe`, or `-Target`) and starts `<build folder>\release\uknown.exe --probe-port 47110 --no-window --scenario road`. The build refuses a target on C: or inside the repository. Without `-Start`, the script attaches to a game already listening on the port.

By hand, the same game is `uknown.exe --probe-port N` (default port in the script: 47110). The server listens on `127.0.0.1:N` only.

Game options pass through `-GameArgs`: `--living on|off`, `--scenario road`, `--research`, `--speech old|organic`, `--affect on`, `--will net`, `--learn bandit`, `--seed N`, `--probe-log PATH`.

The player's defaults are `--profile full` (docs/profiles.md): organic speech, the living world, net minds, memory, a leader and attention. A flagless game therefore runs the typed chat (`key T` opens the box, `type` writes into it). `--profile dev` gives the game as it was before profiles (`--speech old --living off` the old speech), and `--demo` keeps the old speech with the living world off, as before.

## Client

| Parameter | Meaning |
|---|---|
| `-Start` | Build (if needed) and start the game with the probe. Without `-Stop` the game stays running. |
| `-Port N` | The port (default 47110). |
| `-NoWindow` | Pass `--no-window`: no window, and game time moves only inside commands. |
| `-GameArgs "..."` | Options passed to the game as they are. |
| `-Command c1 c2 ...` | Commands, sent in order; each response is printed as it arrives. |
| `-File PATH` | A file of commands, one per line; `#` starts a comment, blank lines are skipped. |
| `-Stop` | Send `quit`, wait up to 20 s, kill the process if it still runs. Without `-Start` it stops the game listening on the port (only a process named `uknown` is touched). |
| `-TimeoutSec N` | Per command (default 120). A command that waits for a long time, such as `wait minutes=1440`, may need more. |

Exit codes: `0` every response is ok; `1` an `err` response, a timeout, or no game answers; `2` bad use. Diagnostics go to stderr; responses go to stdout unchanged.

Multiple commands: a PowerShell session takes them as an array, `-Command 'state','look'`. Under `pwsh -File` one `-Command` value does not reliably take several values, so put several commands in a file and use `-File`, or call the script from PowerShell.

Each command opens its own connection, so a crashed exchange never blocks the next one.

## Protocol

- Request: one line of UTF-8, ended by a newline.
- Response: zero or more lines, then exactly one line `end`.
- Error: a line `err <reason>`, then `end`. The client treats a line that starts with `err` followed by a space (or alone) as an error.
- Values with spaces are in double quotes. Lines of a state read use the form `key k=v k=v`.

### Commands

| Command | Does | Example response |
|---|---|---|
| `help` | Lists the commands, one per line, for an agent that does not remember them. | `help walk n\|s\|e\|w [tiles=N]     walk; reports moved or blocked` |
| `ping` | Checks that the game answers. | `pong` then `end` |
| `state` | Reports the game as text (below). | see below |
| `look` | Lists what the player can see from here: people and things. | `person id=9 desc="a broad middle-aged balding stranger in orange" x=2 y=1 dist=11 activity=work expression=neutral` |
| `inventory` (`inv`) | What the player carries: old holdings, the town's things in hand with their owner, and the money. | `held id=83 kind=loaf qty=1 owner=Person(PersonId(16))` then `coins coins=40 purse=38` |
| `walk n\|s\|e\|w [tiles=N]` | Walks N tiles (default 1) in a direction. | `moved tiles=2 x=8 y=8`, or `blocked x= y= moved=K` |
| `goto <place\|kind word\|x,y>` | Walks a planned path to a place, a kind word (inn, tavern, workshop, store, farm, square, well, shrine, home), the board (`goto board`, to its side) or a tile. | `arrived x=6 y=8 place="The Ember Plow"` |
| `face DIR` | Turns the player without moving. | `face s` |
| `act` | Acts on what is in front of the player (the game's `E`). | `act ok` |
| `act NAME` | Does an action of the object in reach (a thing faced or beside the player, or the door at hand; or of the list that `act` opened): `look`, `fell`, `pick`, `open`, `close`, `sleep`, `sit`, `drink`, `warm`, `put`, `take`. The rule of `world::capabilities` decides; the answer is `acted done|refused OBJECT ACTION` and the `toast`. `err` when nothing in reach offers it. | `acted done tree fell` |
| `grant axe` | A probe aid: an axe in the player's hands (the town gives the player none), to try felling. The ledger is not told, so a day-end balance of that run need not hold. | `granted axe` |
| `close` | Presses Escape until the world has the keys again (at most 4 presses). Use it when `act` opened a talk menu and commands answer `err busy`. | `closed focus=world` |
| `examine` | Lists everything on the tables, counters and shelves within four tiles in front (and within one tile) (needs `--living on`); never the hidden owner. | `examined text="On the table: bowl x2, notebook."` |
| `requests` | The book's requests page, one row each, with the leader's tasks the player knows of (needs `--leader`, packet 7G8). | `request n=1 text="Keep watch over the town (by day 68, 18 coins) Done. You were paid 18 coins by ..."` |
| `journal` | Lists the journal page, newest first, one entry per line; the first purchase and the first gift are written there. | `entry n=1 text="You gave Mara a loaf."` |
| `key NAME [frames=N]` | Presses a game key (`Up`, `Down`, `Z`, `X`, `Tab` …) for N frames. With the living world on (the default), `key T` opens the box to type in (`focus part=line`), `Z` sends and closes it, `X` cancels it. | `key Z ok` |
| `type TEXT` | Types text into the open composer, as a keyboard would. | `type ok` |
| `say TEXT` | Types the text into the chat line and sends it. A line starting with `/` goes through the same parser as the typed line, so `/to NAME`, `/w NAME`, `/c` and `/s` work; an unknown command or a name nobody near answers to gives `err ...` and sends nothing. Returns at once; the reply comes later (use `wait reply`). | `said text="How much is it?"` |
| `call TEXT` | Calls out to the room (the louder form of `say`). | `line player "Hello!"` |
| `whisper NAME TEXT` | Whispers to one person near, by the name the player knows or what can be seen of them (`cook`); quote a name with spaces. Only that person within one tile hears it. `err` when nobody near answers to NAME. | `whispered to=cook text="psst"` |
| `wait minutes=N` / `wait frames=N` / `wait reply secs=N` | Advances game time by N minutes or frames, or until a new line from someone else arrives or N game seconds pass. | `line t=12:03 who="a broad middle-aged balding stranger in orange" text="Good day." src=heard`, or `timeout secs=10` |
| `step frames=N` | Runs N frames of the game loop. | `time ...` |
| `research id=N` | Reports research item N as the research panel shows it. Needs `--research`. | `card ...` |
| `speech [n=N]` | Lists the last N (default 10, at most 256) organic records the player perceived, as the `speech` lines of `state` (see above). Needs organic speech (the default outside `--demo`); `err` with `--speech old`. | `speech id=14 at=08:02 from="You" to=open volume=say text="Good day"` |
| `hover tile=X,Y` / `hover at=PX,PY` | Moves the mouse pointer to a world tile (its middle) or to a pixel of the screen, and says what is under it. `hover none` on bare ground. | `hover person "a broad middle-aged balding stranger in orange"` |
| `click tile=X,Y` / `click at=PX,PY` | A left click there, as the window's click does. Says the walk it began (`walk to X,Y then <act>`), or the act it did at once (`act <act>`, `act none`; `list` opens the list of offers, `climb` takes the stairs or the ladder, `through` goes through a door that is open to all). A click that lands in a window, a talk or an open list says `act none`; read `state` for what it did. | `walk to 12,8 then look` |
| `rclick tile=X,Y` / `rclick at=PX,PY` | A right click there: opens the menu of what is there (an open menu is put away first). One `menu <kind> <name>` line, then one `row <n> <label> <ok\|dimmed: reason>` line per row, numbered from 1. `err` when nothing there offers anything. | `row 1 Talk ok` |
| `drag item=NAME to=figure` / `drag item=NAME to=world` | Presses on the row of an item on the open page of the book (things or gear, keys `I` and `G`), carries the pointer to the character's figure on the side's card or to the middle of the world, and lets go, as the window's mouse does; the same checks as the key, so a refusal is the same toast. Says `drag NAME to figure` or `to world`; `state` and `inventory` say what came of it. `err` when the item is not on the open page. | `drag bread to world` |
| `choose N` | Chooses row N of the open menu, as a click on that row does: a walk up first when the act needs one. Answers as `click` does. `err no menu` when no menu is open. | `walk to 12,8 then talk` |
| `shot PATH` | Writes a picture of the screen to PATH (a last resort); the picture of the world is drawn to its end first. | `shot "D:\Temp\x.bmp"` |
| `quit` | Ends the game. | `end` |

The examples in the table are illustrative; the field names of a response are the game's, and `state` is the place to look for them.

### `state`

`state` prints one line for each kind of fact, in this order:

- `time` - the clock: `time day=1 clock=08:00 frame=1200`. The day is the player's: the days the town lived before the game are not counted.
- `player` - where the player is and what it holds: `player x=4 y=7 place="The Inn" inside=1 facing=s health=well coins=38`. With `--living on` the line also has `purse=N`, the balance the town's ledger holds for the player. With the living world on, `coins` is the same number as `purse` (the ledger is what the game spends; `purse` is the truth); without it `coins` is the old holdings.
- `focus` - who has the keys: `focus part=world` (`world`, `book`, `chat` or `line`). A talk menu or a window shows as `world`; send `close` to leave it.
- `where` - the place in the solid world and the camera of the picture: `where building="The Ember Plow" level=0 room=taproom:0 camera=2/4 camera_room=0`. `room` is what the room is for and its number on the level (`doorway` between two); `camera` is the number of the camera in use of how many the level has. Out of doors `where building=none camera=follows`.
- `hover` - what the mouse pointer is over: `hover person "..."`, `hover thing "a well"`, `hover fixture "a table"`, `hover way "a door"` (between two rooms), `hover exit "the way out"`, or `hover none`.
- `pointer` - the pixel the pointer is at and what a click there is for, bare floor too: `pointer x=310 y=220 on=floor at=2656,3104`, the place in units (256 a tile); `on=nothing` on a wall, on a roof and where nobody can stand.
- `menu` - while the right-click menu is open: `menu <kind> <name>`, then one `row <n> <label> <ok|dimmed: reason>` line for each row, as `rclick` answers.
- `object` and `action` - with an object in reach (a tree, a well, a chest, a bed, a chair, a fire, a table, a gate, the door at hand): `object tree`, then `action <n> <label> <ok|dimmed: reason>` for the look and each action it offers now.
- `board` and `paper` - while the notice board is open: `board tab=requests papers=1 cursor=0 paper=open|shut`, then one `paper n=K id=N category=.. date=".." by=".." new=0|1 read=0|1 noted=0|1 text=".."` line for each paper of the open tab. On the board, `key Z` or `E` reads (opens the paper; again puts it back), `key J` notes it in the journal, `key T` accepts a job or request, `key Left`/`Right` change tab, `key Esc` closes.
- `terrain rev=N` - with `--living on`: the revision of the town's terrain, which rises when a road tile or a felled tree changes it.
- `project id=N kind=road state=Working tiles=K/M day=D` - with `--living on`: one line per shared project; `state` is `Proposed`, `Gathering`, `Working`, `Stalled(..)`, `Done` or `Abandoned(..)`; `tiles` is the tiles done of the plan; `day` is the day the project last changed state.
- `person …` - one line per person in view: `person id=3 desc="..." x=2 y=1 dist=3 activity=work expression=neutral` (as `look`).
- `thing …` - one line per visible thing: `thing id=12 kind=table qty=1 x=5 y=7`. `x` and `y` are the tile of the map it is on or, in a building, over; a thing in a building also has `room=<place name> level=N at=X,Y`, its place in units.
- `line …` - the last chat lines, oldest first: `line t=12:03 who="Ilse" text="Good day." src=heard`.
- `toast text="..."` - a message on screen, if any.
- `audible music=on effects=off volume=100` - the player's sound setting (`--music`, `--effects`, `--volume`, the two buttons in the world's top-left corner); always present, after the toast and the card.
- `card title=".." offers=".." text=".."` - the card of what is in the ring.
- `input text="How much" cursor=8` - the free line, if it is on.
- With organic speech only (the default outside `--demo`; `--speech old` prints none of these):
  - `speech id=N at=HH:MM from="..." to=ADDR volume=say text="..."` - the last 12 organic records the player perceived, oldest first. `id` is the record's speech id (the same number the research view gives). `from` is the speaker as the player took them to be: `You` for the player's own line, a name the player knows, the description of someone seen, or `someone unseen`. `to` is `me`, `other`, `open` or `unknown`: for a heard line, whom the player took it to be for; for the player's own line, whom it was sent to (`other` for a person, `open` otherwise). `volume` is `whisper`, `say` or `call`. `text` is the words the player perceived, with `...` for each lost word; the player's own line is the words as sent.
  - `bubble id=N over="..." kind=text|marker|whisper` - each bubble standing over a head: `text` shows words, `marker` shows only that someone is talking, `whisper` is a quiet line. `over` is the perceived speaker, as in `speech`.
  - With `--research` as well, every record in the game, whether or not the player perceived it, and every delivery: `emit id=N speaker=PERSON target=... place=X,Y text="..."` (the original words, as said) and `delivery id=N listener=PERSON clarity=K`. These two kinds never appear without `--research`.

The player view never prints the original words of a line the player did not perceive, nor a person's internal id; the research view is labelled by its `emit` and `delivery` lines.

Every line of `state` is one `key k=v` group; the values in quotes may contain spaces.

## Determinism

With `--no-window`, game time advances only inside commands (`wait`, `step`, `walk`, `goto`, `act`, and the rest that take time). Nothing moves between two commands. The same seed (`--seed N`), the same options and the same commands give the same responses. Use this to compare two builds, or two code paths: run the same file with `-File` on each and diff the output.

Without `--no-window`, the game runs in real time and a session is not repeatable. Use it only to look at the game with a person.

## The log

`--probe-log PATH` makes the game append every input command it accepts to PATH, one per line, in the order they were applied. A log file is a session in the form the game reads back: a run can be repeated by starting the game with the same options and sending the same lines. The log records inputs only, never the answers.

## Sessions

These three sessions assume `--seed 1`, `--no-window`, and the inn of the start town. Replies from the townspeople depend on the seed, so the words will differ on another seed; the checks stay the same.

### 1. Walk into the inn, greet, ask a price, buy bread

Save this as `D:\Temp\inn.txt`:

```
# walk into the inn, greet, ask, buy
state
goto inn
state
say Good day.
say How much is bread?
say I will buy a loaf of bread.
state
```

Then run `pwsh -NoProfile -File scripts/probe.ps1 -Start -NoWindow -GameArgs "--seed 1 --living on --speech old" -File D:\Temp\inn.txt -Stop`. The checks below were written for the old speech, so the run names it; the player's default would give organic speech.

What to check: after `goto inn` the `player` line says `at=inn`; the reply to the greeting is a `line` naming the person who answers; the price answer is in a `line`; after the purchase `player` shows bread in `held` and fewer coins, and a `line` says the sale went through. If it did not go through, the reply says why. Buying goes through the chat: the game has no separate buy command.

### 2. Examine the inn table

```
goto table
examine
state
```

What to check: `examine` names what is on the table, in the same words as the chronicle; `thing` lines for the table list the same items with ids; a table with nothing on it says so.

### 3. Waiting a road project along, in `--scenario road`

Save this as `D:\Temp\road.txt`:

```
state
wait minutes=1440
state
wait minutes=1440
state
wait minutes=1440
state
research id=1
```

Then run `pwsh -NoProfile -File scripts/probe.ps1 -Start -NoWindow -GameArgs "--scenario road --research" -File D:\Temp\road.txt -TimeoutSec 300 -Stop`. A long wait may need the higher `-TimeoutSec`.

What to check: after each wait, the project lines in `state` give its stage and how many road tiles are done; compare them with the previous day. `research id=1` shows the research panel's first entry, if the panel exposes it under `--research`; if it does not, the `state` lines are the check.

### 4. A fact told to a villager comes back when asked (lingua.md 13.7, step 3S8e)

The player tells the inn's stranger a fact in the first person; the stranger keeps it (`hear_held`) and answers a yes-or-no question about it from memory. The fact uses only the words the reader reads plainly: "I gave you the bread yesterday", not a theft (the reader does not know "steal"). Names are used only where the player has learnt them: the stranger introduces himself to a question ("What is your name?"), and `/to` takes one word, so the stranger is addressed by first name.

Save this as `D:\Temp\told.txt`:

```
goto inn
state
say What is your name?
wait reply secs=10
say /to Lemon Hello.
wait reply secs=10
say /to Lemon I gave you the bread yesterday.
wait reply secs=10
say /to Lemon Did I give you the bread yesterday?
wait reply secs=10
say /to Lemon Did I give you the bread?
wait reply secs=10
wait minutes=1440
say /to Lemon Did I give you the bread?
wait reply secs=10
say /to Lemon Did I give Mira the bread?
wait reply secs=10
state
```

Then run `pwsh -NoProfile -File scripts/probe.ps1 -Start -NoWindow -GameArgs "--seed 1 --living on" -File D:\Temp\told.txt -Stop`.

The run that wrote these lines (seed 1, the inn of the start town; the player stands at the inn's counter, the stranger is "Lemon Marler") gave, in order:

- `What is your name?` gets `My name is Lemon Marler.`, and the player learns the name.
- `I gave you the bread yesterday.` gets `Yes of course.` (the telling is not held in the reply; the reply is an acknowledgement, which A4 will make a rule).
- `Did I give you the bread yesterday?` gets `I think you gave me the bread yesterday.`: the question is covered by the held telling; the answer is said from the villager's side (the player is "you", the villager "me") in the past, with the sureness of the confidence (Think, 70 percent).
- `Did I give you the bread?` gets `I think you gave me the bread yesterday.`: the question with no day is covered too, and the answer gives the day the telling had.
- After `wait minutes=1440` the stranger has left the inn, so the two questions asked the next day get `err Nobody near answers to that.` and a timeout. The day-later check is not reached by this session; it is covered in-process by the test `hear::tests::a_fact_told_to_a_villager_comes_back`, which brings the stranger back to the counter a day later and gets a recalled answer on seeds 1 to 3.
- A question about `Mira`, a person never told of, was not reached in this run (the day-later lines were refused), so the control "I don't know" is not shown by this session; the test checks it for the same stranger.

The control on `main` (the same file, before 3S8d) was not run in this step: the expected line there is `I don't know` at the first two questions, and that is what the test `nothing_held_is_still_dont_know` checks at the unit level.

### 5. Objects used through their actions (packet 6G3)

Save this as `D:\Temp\objects.txt`:

```
# Packet 6G3: objects used by their actions. A tree, a well, a door, a bed.
goto 22,4
face n
state
act fell
grant axe
state
act fell
goto well
state
act drink
goto 13,21
state
act close
state
act open
wait minutes=470
goto 23,9
act
key e
goto 1,2
face n
state
act sleep
state
```

Then run `pwsh -NoProfile -File scripts/probe.ps1 -Start -NoWindow -GameArgs "--seed 1" -File D:\Temp\objects.txt -TimeoutSec 300 -Stop`. The run on seed 1 gave, among its lines:

```
object tree
action 1 Look ok
action 2 Fell dimmed: You need an axe to fell a tree.
terrain rev=0
acted refused tree fell
toast text="You need an axe to fell a tree."
granted axe
object tree
action 1 Look ok
action 2 Fell ok
terrain rev=0
toast text="You need an axe to fell a tree."
acted done tree fell
toast text="You fell the tree and take 8 wood. It is 12:25."
object well
action 1 Look ok
action 2 Drink ok
terrain rev=1
acted done well drink
toast text="You drink the cold water. It is 12:31."
object door
action 1 Look ok
action 2 Close ok
terrain rev=1
toast text="You drink the cold water. It is 12:31."
acted done door close
toast text="You close the door."
object door
action 1 Look ok
action 2 Open ok
terrain rev=1
toast text="You close the door."
acted done door open
toast text="You open the door."
acted
object bed
action 1 Look ok
action 2 Sleep ok
terrain rev=1
acted done bed sleep
toast text="You sleep until morning. It is 06:00."
object bed
action 1 Look ok
action 2 Sleep dimmed: It is not your bed.
terrain rev=1
toast text="You sleep until morning. It is 06:00."
```

A tree refuses without an axe and falls with one (twenty minutes, eight wood, `terrain rev` 0 to 1); the well and the inn door act at once; a bed in an empty home at night passes the night to 06:00 of the next day, and the last `state`, at 06:00 with the household home again, shows the row dimmed: "It is not your bed." (the same refusal by day). The coordinates are seed 1 of the 44-tile town: the tree at 22,3 stands north of 22,4, the inn door is at 13,20, the home with no one in it at 20:30 is the one whose door is at 23,8.

## Action rows (6G1)

`person` and `player` rows carry `action=` (idle, walk, run, talk, listen, hammer, dig, tend, chop), taken from the same function that draws the figure (`figures::action_of`). The `player` row also carries `carrying=` when wood, planks, grain or flour are in hand.

Further `action` values (6G2): attack, defend, hit, stunned, sleep, death. `look` also lists beasts: `beast id=.. kind=boar|squirrel x=.. y=.. dist=.. action=idle|attack|hit|stunned|sleep|dead`.

Sources of the fight poses (6G4), the same in the picture and the probe: `death` for any person with health 0; `stunned` for a standing person with 8 health or less; `defend` for the player in the throw-back after a goring while armour is worn (`hit` bare); a beast shows `hit` for the 14 frames of the player's swing that kills it or makes it flee, then `dead` or `stunned`. Test: `a person at health 0 shows death` is `figures::tests::defend_stunned_and_death_follow_health_and_armour`.

### 6. A task of the leader, taken and paid (packet 7G8)

`--leader neurotic` turns the leader on (off by default); `state` then has `task id=N state=open|taken-by-you|done ... budget=B` lines. Start with `--seed 1 --leader neurotic`, wait days until a task with a wage is open, then:

```
goto board
face n
act
key Z
key Right
key Down
key Z
requests
key T
requests
close
wait minutes=1440
wait minutes=1440
wait minutes=1440
requests
state
```

What to check: the paper reads `category=job`; `requests` says "Posted by ..." then "You took it up ... N coins when it is done" after `key T`; after three days it says "Done. You were paid N coins" and `purse` has risen by N. `key Delete` on the board gives a taken task back. The test `tasks::probe_tests` runs this.
