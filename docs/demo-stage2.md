# Demo, stage 2: a shop, an inventory, a past

Stage 1 ([demo-stage1.md](demo-stage1.md)) gave a town and a talk. This stage gives the player things to own and buy, and gives the town a past that lies before today. The rules for all packets in the stage 1 file apply unchanged, with these build folders: `target-I`, `target-T`, `target-Q`.

**Cost target:** at most 8 coordinator turns; measured at the commit.

## Packet I, items and trade: `crates/world/src/items.rs` (new file plus its `pub mod` line), `crates/overmind`, `crates/app-game`

- **Items:** a closed list of about ten, each with exact effects as numbers and a base value: weapons (knife, spear, bow), armour (leather jerkin, padded coat), potions (a calming draught that lowers the drinker's tension, a tonic that restores health), food (bread, meat), a hide.
- **Holdings:** the player and every person can hold items and coins. A keeper starts with stock that fits their trade.
- **The inventory screen** (Tab): the list, coins, what is worn and wielded; use or equip with Z.
- **Trade:** a keeper offers Trade next to Talk in the target's menu. A stall or the store with its keeper present is a target too. Buying and selling go through the same machinery as talk: moves (Offer, Accept, Refuse), a decision by the keeper's mind, operations. Add the operations you need, for example `GIVE a b item n` and `PAY a b n`; the whole set stays at 16 or fewer.
- **Price** is never a fixed number on a tag: base value, scaled by the keeper's stock and need, by how the keeper stands toward the buyer, and by the town's mood. A keeper who distrusts someone enough refuses to sell.
- **The player has tension of their own.** A tense talk raises it, it fades with time, a calming draught lowers it, and it weakens the player's moves through `Sheet::effective`. Show it (a face in the talk screen or the inventory).
- **Skills grow with use** (`Sheet::practise`) for the player and for people.
- **The past lies in the past:** date the generated deeds on days before the start. Packet T moves the calendar's start to day 60.
- **Tune the talk** so that a stranger is hard but not hopeless: a fitting, specific, honest move should get a partial answer from most people. Change the weights in `crates/talk` if that is where the fault is, and keep its tests green.
- Words for trade come from `phrase::say_trade` (packet Q; code against its signature below).
- Tests: a scripted purchase moves coins and the item and is the same twice; a distrusted buyer is refused; the price differs between a friend and a stranger; a draught lowers tension. Look at your own screenshots (the trade menu, the inventory).

## Packet T, the calendar and the keepers: `crates/sim`, `crates/genesis`

- **The calendar starts on day 60 at 06:00**, not day 0, so that deeds can be dated before the start. Everything else behaves as before.
- **Keepers keep their posts:** in a small town at least one person stands by a stall on the square from 09:00 to 17:00, and the store's keeper is at the store in opening hours. Say in your report how the game can find them (which field or place kind).
- Tests for both over seeds 1 to 20. Keep the existing tests green; report any bound you move.

## Packet Q, better sentences: `crates/phrase`

- **At most one opener and one closer in a sentence.** No pile-up of tone prefix, hedge and vocative.
- **No word that points at nothing:** "this", "that" and "here" only when the frame holds what they point at.
- **When:** a day before today reads "yesterday", "three days ago", "some weeks ago", or "long ago" beyond 30 days.
- **Every act uses a claim when one is given**, for example praise for a deed: "It was good of you to save Alta."
- **Trade:**

```rust
pub struct Thing<'a> { pub name: &'a str, pub count: u16, pub price: Option<u32> }
pub fn say_trade(act: talk::Act, tone: talk::Tone, thing: &Thing, speaker: &Speaker, seed: u64) -> String;
```

  For Offer, Request, Accept, Refuse, Give, Thank and Promise, with plural forms and the price in coins, shaped by the speaker's Wits like everything else.
- Keep `say`, `Frame`, `Names` and `Speaker` as they are. Tests for each point above; print 30 sample lines and read them.
