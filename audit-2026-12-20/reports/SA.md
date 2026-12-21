# SA report (L4 open roles) - written, not compiled, not tested

## crates/town/src/turns.rs
- `Item.open: Vec<OpenRole>` (pub; old `expectation`/`topic` kept; `topic` mirrors first open role). New `Slot {Answer, Quantity}` (deviation: own enum instead of `(event, Role)`; nothing in the code stores the event/role of a quantity request), `OpenRole {topic, slot, expectation}`, `Heard {understood, asks, replies, topic}` with `closes(role, at)`, `QuantityBinding {NoRole, Bound{topic,qty,unit}, Tie(Vec<Option<Concept>>)}`, `WHICH_PRODUCT = "Which product?"`.
- `asked` fills one Answer role. New `asked_quantity` (joins an open pair question as a second Quantity role instead of dropping the first), `bind_quantity(me, speaker, qty, unit, named)` (one role -> bound and closed, no purchase; named good picks its role; two goods and none named -> `Tie`, nothing bound; order = asking order), `heard_line(me, speaker, Heard, now)` (retain_mut; closes only matching roles; item gone when none left; Return copies roles with ReturnUntil). `heard_on_with_understanding` delegates with `replies: false`.
- Close rule: topicless role closed by any understood statement; topic role closed only by equal line topic; a statement with no topic closes no topic role. Deviation: a bare Accept/Refuse (`replies`) closes the OLDEST role only, else "Yes." would stop answering "Do you want bread?".
- Hash: extra bytes only when roles > 1 or any Quantity role, so existing digests do not move. Turns is hashed, not serialized.
- Test `an_answer_settles...` changed to `heard_on(.., false, Some(Bread))` (a topicless statement no longer closes it by rule). New tests: flour/digression/"Five bags.", closes-only-answered, tie, yes/no.

## crates/town/src/speech.rs (~1924)
Call now `heard_line(.., Heard{understood, asks, replies, topic})`, `replies` = Accept|Refuse.

## crates/lingua/src/english/turns.rs (~873-885)
`if` fast path only when exactly one sentence spans the trimmed line; else normal analysis. In the spanning case it still returns `family_question`'s analysis (unchanged). Two tests appended at file end.

## Not done / unverified
- NOT wired: speech never calls `asked_quantity`/`bind_quantity`; where the quantity request is created and "Five bags." is read (qty, unit Bag from the analysis) was not traced, so the "Which product?" reply is a documented method only. Owner of that region should call `bind_quantity` before `heard_line` and say `WHICH_PRODUCT` on `Tie`.
- Unverified: `Role`-free types compile; `Act: Clone` in lingua test; `sentences()` span includes end marks (read from code); test uses Concept::Name as the digression (no Age concept).

## Wiring (second pass) - written, not compiled, not tested
- turns.rs: `Kind::Which`, `Turns::ask_which`, `bound: Vec<BoundQuantity>` (+`bound()`, cleared by `end`, hashed with tag 0x42, counted by `is_empty`); `bind_quantity` records the Bound count (qty, unit) - a fact only, no purchase, no unit conversion. Test extended (bound, ask_which once).
- speech.rs: `turns_asked` -> `asked_quantity` when the plan is an AskWh whose asked role is `Role::Amount` (via `expect::Open::of`), else `asked`; ignores the line "Which product?" so the roles stay open. Hearing (~1927): new `Chat::bare_quantity` reads `[Nu{n}]` or `[En Desc{count:Some}]` (Bag/Basket/Bowl/Cup = unit, else named good); `bind_quantity` runs before `heard_line`; on `Tie` -> `ask_which`, said in the tick via `Kind::Which`. Test `a_bare_count_reads_...` (soft: asserts only if the line reads).
- Unverified: that the NPC's "How many ...?" really reads as AskWh with an Amount role, and that "Five bags." reads as one `Desc{count}` fragment; if not, wiring is inert. The normal reply path (engage) still runs for the bare line; I did not check it cannot start a sale. No answers/*.rs file edited.
