# The world in files

What the game knows about kinds of things is written here by hand: what a boar is, what a baker
does, which word names it. To add to the world, add lines to these files. Code is still needed for
a new behaviour (what a shot from a crossbow does) and for a new picture.

## Where things are

```
world/
  schema.txt                     what may be said at all: dimensions, their values, links, numbers, what an activity gives
  packs/<pack>/concepts/*.txt    one entry per concept
  packs/<pack>/frames.txt        the frames activities follow (a pack may have none)
  packs/<pack>/game.txt          what the game's code calls these concepts (a pack may have none)
  packs/<pack>/schema.txt        dimensions, links and numbers only this pack needs (a pack may have none)
  packs/<pack>/en/words.txt      the English words, each with its part of speech
  packs/<pack>/en/meanings.txt   what a concept means, in a few plain words
  packs/<pack>/en/hints.txt      the words a stranger uses when speaking of it (a pack may have none)
  lex/en/                        how features are worded, and the words that stand for them
  sample/                        an example town for the tests; the game has its own
```

The pack `core` is read first, then the others by name; inside a pack, the files by name. The order
of entries breaks ties (which of two equal candidates is named first), so a new entry is best put
at the end of its group. A pack is a folder: delete it and its concepts are gone. `packs/demo` is a
small pack written to show the format; no code names anything in it.

## A concept

```
boar
  is: beast
  has: size:big 60, danger:dangerous 60, part:tusks, part:hooves 80, colour:brown 60, mood:fierce 60
  lives_in: forest 80
  eats: plant 60, mushroom 60, cabbage 40
```

- The **name** starts at the left edge: small letters, digits and `_`. Two concepts that share a
  word get a prefix and a dot: `chicken` the bird, `meat.chicken` the food.
- `is:` the kind it belongs to. Every concept has one, except `thing`. A parent may be written
  after its child, and in another file or pack.
- `reality:` one of `sim` (it exists where the game is played), `canon` (it exists beyond),
  `belief` (people believe in it), `story`. Left out, it is the same as its kind's.
- `has:` what it is like, as `dimension:value` with a weight from 0 to 100. The weight is 100 when
  left out; 0 takes away what the kind gives (`moves:flies 0` for a bird that does not fly). A
  concept has every feature of its kind unless it says otherwise.
- A line with a whole number, or with yes or no, is a **number** the game counts with: `coins: 12`,
  `opens: yes`. See below.
- Any other line is a **link** to other concepts: `lives_in: forest 80, cave`. `schema.txt` lists
  the links and the kinds each may start from and point to.
  A link declared `mutual` is written in one of the two entries and holds for both: `opposite: sharp`.
- `was:` a name it had before. Saved games find a concept by a number made from its name, so a
  concept that is renamed keeps the old name here. No other change to the files moves a number.

`has:` may be written on several lines. The dimensions are in `schema.txt`: a `scale` has ordered
values (`size: tiny small medium big huge house`), a `choice` has values in no order, a `feature`
takes any word, a `flag` takes none (`magic`). To allow a new dimension, value or link, add it
there.

**A fact is written once.** If the value is a concept, it is a link; if not, a feature: `lives_in:
cave`, but `has: lives:burrow`, since no concept is called burrow. A link describes too (`lives_in:
cave` gives the feature `lives:cave`), so nothing has to be repeated under `has:`. The build refuses
a concept's name under `has:` where a link would do, and a fact written twice.

## A number

```
chest
  is: household
  made_of: wood 80
  coins: 20
  room: 12
  opens: yes
```

| Line | What it is | For |
|---|---|---|
| `coins` | the price before anyone haggles | things, food, materials, plants, animals |
| `room` | how many things go in it, or on it with `surface: yes` | items |
| `opens` | it can be opened and shut | items |
| `stacks` | several are counted, not listed one by one | things, food, materials, plants |
| `attack`, `defence` | what a blow with it adds, and what it takes off one | items |
| `calms`, `heals` | the hundredths of tension it takes off, the health it gives back | items, food |

A concept has the numbers of its kind unless it gives its own, so a group has a price and only what
differs needs a line. `schema.txt` declares them: `number coins: object creature` and `yesno opens:
item` name the number and the kinds that may have it. The numbers are the game's coins and points, so
a thing the game has already keeps the number it has there.

What people say of a number is read from it. The line `band value from coins: cheap 0-1 30, dear
30-499 40, precious 500- 90` makes a thing of 60 coins `value:dear`; nobody writes `value:` by hand.

## What the game's code calls it

```
item Knife = knife
legend Big = size:big
in_code legend Be Have Want
```

The code has lists of names: the legend of its messages, the kinds of things, the trades. One line of
`game.txt` joins one of those names to an entry, or to a feature when the name is a quality. The
names after `in_code` are grammar and play, and no file describes them.

**A new concept needs no line here.** The code knows it by the nearest of its kinds that has a name:
a pie is a food to it, a bakery a place. A line is for when the code itself learns the name.

## A word

A concept and a word are two things. One line of `en/words.txt` is one word:

```
n   wolf (wolves) = wolf
n   flour [mass] = flour
v   bake = bake
v   drink ale (drank, drunk) = drink_ale
v   chop wood [double] = chop_wood
adj hungry = hungry
```

The part of speech comes first: `n` noun, `v` verb, `adj`, `adv`, `phr` (a fixed wording). Then the
word, then `=` and the concept it names.

- Regular forms are made by rule: wolves is written, foxes and ponies are not. In `( )` a noun gives
  its plural; a verb gives its past, or its past and its past participle.
- Marks in `[ ]`: `mass` (no plural, no "a"), `plural` (the word is itself a plural: tongs),
  `double` (the last letter doubles: chopped, chopping), `local`, `old`, `known <where>`.
- In a verb of several words the first one changes (goes fishing); in a noun, the last (tax
  collectors).
- **A verb names an activity.** Nothing is guessed from spelling. "cook" is written twice, as a noun
  for the person and as a verb for the activity; "blacksmith" is a noun only, and what the
  blacksmith does has its own verb, "forge".
- Every concept with no kinds under it needs a word, and every activity a verb.

## An activity, and who does it

```
bake
  is: craft_act
  frame: make
    agent: baker
    material: flour
    place: bakery
    result: bread
```

An activity follows a frame (`frames.txt`), and the deeper lines fill the frame's roles. This is
where a trade meets its verb: `agent: baker` says who bakes.

These lines also speak for the concepts in them. The `gives` lines of `schema.txt` say how: the one
who does it `does` the activity, `makes` its result, `uses` its material and its instrument and
can acquire a `works_at` relation when the occupational rule applies. The instrument and the place are `used_for` it; the result `comes_from` the
doer. So the entry of the baker is two lines, and "Who bakes here?", "What does the baker do?",
"What do you need to bake bread?" and "Where does bread come from?" are all answered from `bake`.

An activity with nothing to ask about (`idle`) has `frame: none`.

An activity can inherit a frame and fixed roles from its canonical ancestors. A closer binding wins; a different frame ends inheritance of the previous role bindings. Short lexical names do not establish ancestry. A generated workplace relation requires both the activity and the participant to meet the canonical kind conditions in the schema. Shopping at a market therefore supplies no evidence of employment there.

Trade frames declare a viewpoint for each activity, for example `view sell seller`. A `requires owns seller theme` edge describes the seller's prerequisite, while `requires consents buyer` describes consent. A `predicts transfer theme seller buyer` edge describes a conditional outcome. Role names resolve within the frame. Querying the contract never records a sale, establishes actual ownership or discloses an inventory.

## A meaning

```
drought = a long time with no rain
baker = someone who gets up early to make loaves in an oven
```

A meaning reads after "is" and does not use the concept's own word. It does two things:

- An activity, an event, a state, an idea and a time are **described** by it. Features say little
  about a drought.
- Everything is **understood** by it: "someone who makes loaves" leads to the baker. Write the words
  people would use that the features do not have.

A creature, a person, a place, an item, a material, a food and a plant are described from their
features, because a single one may differ from its kind: the Fenn boar is huge and has a broken
tusk.

## Hints

```
drought = crops wither thirsty fields cracked
```

`en/hints.txt` holds other words people tell a concept with, in any order and any form. They are only
for understanding; nobody in the game says them, so a word may be loose ("healer" for the sick). A
concept needs none. A new entry is understood from its features and its meaning; add hints when
`--example measure` shows that a description of it goes elsewhere. A word that names the opposite of
the concept counts for nothing.

## Words of the language

`lex/en/same.txt` holds words that come to the same when something is described, one group on a
line: big large huge. One word of a group in a meaning or a hint does for all of them. Forms that no
rule gives belong there too: teeth, gone.

`lex/en/stop.txt` holds the words that say nothing in a description. A cue that is not among them
("serves", "hunts") says something itself as well.

`lex/en/syn.tsv` holds words that stand for a feature or a kind (`furry` is `part:fur`, `somebody`
is a person). `lex/en/cues.tsv` holds the words that tell how the next one is meant: after "lives"
comes a place to live, after "made of" a material, after "before" the day, the season or the hour that
follows.

"Not", "without" and "the opposite of" deny the next word that says something. "Not sharp" leads to
the blunt through the link `opposite: sharp`, or through a meaning that denies the same word.

## Professions and recipes

A `trade` line names a profession; the build gives each trade a code in file order, the core trades first, so a pack's trade appends after them. Four more kinds of line in `game.txt` say where the trades work, what a household is and which recipes a cook makes. They are written as the lines of `game.txt` (`list name = target`), with no space in the name or the value. Their values are not concepts: `source.rs` checks them.

- `trade NAME = CONCEPT`: a profession. The name is the trade's name in the lines below.
  ```
  trade baker = baker
  ```
- `workplace PLACE = FIRST/LATER[,FIRST/LATER ...]`: PLACE is the name of a `place` line (`place Farm = farmstead` gives `Farm`). The nth place of that kind (from 0) takes pair number n modulo the number of pairs. FIRST is the trade of the first shift and LATER the trade of the later one; both are names of `trade` lines.
  ```
  workplace Workshop = smith/smith,carpenter/carpenter
  ```
- `home N = TRADE`: a trade a household may have. N is 1, 2, 3 ... in the order written; TRADE is a `trade` name.
  ```
  home 1 = weaver
  ```
- `recipe ACTIVITY = IN*n,IN*n>OUT*n[;tool=KIND][;minutes=M][;wear=W][;oven]`: ACTIVITY is a concept under `activity`. The items are kinds written in lower case as the `thing` lines name them (`thing Loaf = bread` gives `loaf`). At least one item comes before `>` and at least one follows it, each list holds at most 255 items, a kind is written once in a list and the tool is not an input; a pack has at most 256 trades and 256 recipes. An empty list or a stray comma is an error naming the file and the line (decision 301). `tool` names a kind that is the tool; `minutes` (default 0) and `wear` (default 0) are whole numbers; `oven` is a flag with no value. Each option is written at most once.
  ```
  recipe bake = flour*1,wood*1>loaf*3;minutes=45;oven
  ```
- `cook N = ACTIVITY`: the order in which a cook tries the recipes. N is 1, 2, 3 ... in the order written; ACTIVITY has a `recipe` line.
  ```
  cook 1 = bake
  ```

A recipe is written on its activity: the counts of what goes in and comes out, the tool, the minutes, the wear and whether it needs an oven. The ledger finds a recipe by the activity that is asked about, never by its output, so `bake rolls` and `bake` are two recipes. A new recipe is appended after the others, since a saved game names a recipe by its place in that order. The set of item kinds stays in Rust.

## What the build checks

The build reads every file and stops at a mistake, with the file and the line:

```
world/packs/demo/concepts/glass-and-ferry.txt:5: there is no concept `craft_rol`; did you mean `craft_role`?
world/packs/core/concepts/91-states.txt:42: `heal` is a concept; write `wants:healing` as the link `wants: heal`
world/packs/core/concepts/80-activities.txt:126: the frame `make` wants for `material`: material; `hide` is none of them
```

It checks names (concepts, dimensions, values, links, numbers, frames, roles), that a link, a role
and a number belong to the kinds they are declared for, that no concept and no fact is written twice,
that nothing is a kind of itself, that a verb names an activity, that a meaning and a line of hints do not use the concept's own
word, that no two names have the same saved number, that every line of `game.txt` leads to something
and no name of the code stands there twice, and that nothing is left without a word.

From the folder `CONCEPTS`:

```
cargo run --example lint                   what stops no build but is worth a look
cargo run --example ask -- "Who bakes?"    answers a typed question from the files
cargo run --release --example measure      how well descriptions are understood
cargo run --example golden_dump            records the pinned results after a wanted change
```

## Known limits

- The wording of features and the cues (`lex/en/`) are one set for all packs.
- The twelve kinds at the top (`creature`, `person`, `place` ...) and the grammar of descriptions are
  in the code.
- A new kind of thing is named, described, priced and understood from its files. What it does beyond
  its numbers, and how it looks, is code; until then it behaves as its kind does.
- A single thing (this boar) may only have features the graph has: any value of a scale or a choice,
  any mark, the parts in `lex/en/singular_parts.txt`, and whatever some concept has.
- A description is understood word by word, with little of its grammar: "to give goods for money" and
  "to give money for goods" are the same to it. Near pairs (hat and hood, mint and thyme) are told
  apart only by a word that one of them has and the other has not. `measure` with a file of
  descriptions written by someone else shows how well it does.
- The core pack was first kept in tables (`nodes.tsv`, `feats.txt`, `rels.tsv`, `acts.tsv`). The
  entries were made from them once and replaced them.

All frames use role-indexed rules. Each declared alternative of a role must fall within the predicate domain. A performance can make its audience happy. A requires line tests ownership, consent or a named state of one role. A predicts line describes a transfer, a state or a relation between two roles. The evaluator asks its caller for each premise. A false premise blocks the prediction even when another premise is unknown. A missing premise leaves the result unknown. Predictions alone never authorize a deed.
