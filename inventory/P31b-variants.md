# P31b variant and wording inventory

Source pin: `lingua-graph` at `614b12cbc3f899a23b674e85ea4ec2c3d32c20c2`. Reviewed merge contribution `eeee68cda36c9913afce32a0664ccd024e50d686`. Source-only audit of all six packet crates. No builds, tests, lints, engine runs or holdout access.

## Merged change and residual catch-alls

- `answers/holdings.rs:80–87` now names all five At variants; rooted containment is flattened. Other holders, rooms outside the resident’s own home/work, and outdoors are omitted explicitly.
- `answers/tasks.rs:51–76,100–106,188–192` now names all seven chain Event and all seven Decree variants. Reported/Postponed do not set a task-record field and only Order is returned by orders(). The comment overstates the “another person” guard: Answered checks who internally, and Counter applies to the matched task without a who field.
- `answers/wellbeing.rs:165–173` names all four world Evidence variants. The wildcards at :89 and :154 are over MCL legend strings. `answers/making.rs:182` is the same kind of string fallback, with Eat explicitly excluded.
- `answers/movement.rs:111–116` names both Option constructors and both errand Goal variants. At :135–138, mixed indoor/outdoor Option cases remain a wildcard. At :160–181, both Node matches enumerate top-level constructors but use Node::En(_) for all other Ent variants. The omission is documented, but new Ent variants do not force review.
- `answers/works.rs:109–116` was already exhaustive over project State. `answers/reach.rs:77–82` was already exhaustive over At, with the rooted In/On fallback explicitly assigned Unknown. `concepts.rs` forward enum maps are exhaustive. Its wildcards at :96, :129 and :173 are matches on numeric legend IDs.
- Outside P31b ownership, residual catch-alls include `reply.rs:395,418` (physical Kind), `answers/own.rs:233` and `answers/requests.rs:128` (Activity), `answers/common.rs:76,87,124` (Progress, Mine, OrderKind), `answers/caring.rs:83` (Task/State), `happen.rs:79` and `board.rs:349` (Happening), `orders.rs:87` (guarded leader Deed), `answers/time.rs:116–120` (Season within weather wording), `answers/sources.rs:67–74` (Evidence plus certainty), and `context.rs:309–313` (At). Named arms should preserve the current scope and outputs. A word mapping does not grant authorization for the corresponding world operation.

## Prioritized gaps and current answers

1. **Spade.** `answers/works.rs:124–128` finds a missing Spade. `answers/common.rs:110–114` loses it through `reply::concept_of`, so when the road needs only a spade, “What does the road still need?” returns “I can't say.” A resident carrying only a spade can answer “I'm not carrying anything” through `answers/owing.rs:133–143`.
2. **Seed.** The farm world contains seed (`living.rs:395`), and the main concept bridge has its word. The same carrying question reaches NothingHeld for a resident carrying only seed. The stock-need path (`answers/exchange.rs:40–49`) cannot name it through that mapping either.
3. **Chest, barrel, shelf and counter.** Each has a physical entity and an English/MCL word. The physical Kind variants are dropped by `reply.rs:395` and all use the same NothingHeld terminal path when alone in the resident's carrying projection. Reach has separate concept grounding. A curated sale list may deliberately exclude furniture, but that is a different decision from spoken possession.
4. **Harvest.** Current harvest can be worded at `answers/caring.rs:77`. `living.rs:815–833` produces grain, but the memory projection has Made, Felled and Eaten without a per-resident harvest record. “What did you make today?” can return NothingMade at `answers/caring.rs:120` when harvest is the only work. This was an existing known gap.
5. **Abandoned road and its reasons.** `answers/works.rs:115` intentionally returns None instead of treating abandonment as progress. The Common path then says “I can't say” at :76. Legacy status may use generic tile progress without the reason. A dedicated outcome question needs an admitted outcome, not another progress label.
6. **Rule and Warn decrees.** They can be read on the board (`treasury.rs:138,143`) but do not reach the orders read, which returns only Order (`tasks.rs:188–192`). With no other order, “Who gave the order?” reaches “I can't say” at `common.rs:131`. Tax, Store and Delegate are also deliberately outside the order projection.
7. **Postponed work, task lapse and wage receipt.** `tasks.rs:76` ignores Postponed, only authors see authoritative Lapsed in known, and paid() at :207 is an unconditional NoRecord. No specific resident question for each state was established. Existing author/deadline answers use “I can't say” when their applicable evidence is absent.
8. **Worship, Social, Home and Errand.** A resident can be in each activity, but `answers/own.rs:228` gives the same Stay in the current-activity answer. For an off-site slot the generic answer is Go at :233. These are generic verbs, without a refusal.
9. **Lamp.** `concepts.rs:38,64` associates it with Lamp, while `reply.rs:391` says Candle and kind_of uses the reverse of the narrower list. General carrying can call the physical lamp a candle.
10. **Person-directed errand.** `movement.rs:113` deliberately refuses to put a person in a place role; it returns None. This is correctly outside a destination-place answer. The separate person-target wording and disclosure route was not established end to end.

## Main world-to-dialogue inventory

File paths are relative to `crates/`. Counts refer to enum constructors. “No direct mapping identified” is a source review result. A value may be represented through another type. Privacy, proof and executability are separate from dictionary coverage.

| Enum | Definition | Variants | Town projection and match coverage |
| --- | --- | ---: | --- |

| Season | `kernel/src/time.rs:5` | 4 | answers/time.rs:53 season_word exhaustive. weather_quality at 113 uses a Season wildcard when Clear and across all other weather, with the intended seasonal distinction for clear summer/winter. drive.rs:208 also groups seasons for cold pressure. |
| Object | `world/src/capabilities.rs:16` | 13 | Capability inputs; no typed town dialogue map found. Physical ThingKind has a separate full bridge. |
| Action | `world/src/capabilities.rs:51` | 11 | Capability actions; no typed town dialogue map found. Spoken intents and executor operations use separate types. |
| Change | `world/src/capabilities.rs:165` | 6 | Capability effects; no typed town dialogue map found. |
| Item | `world/src/items.rs:8` | 10 | concepts.rs:101 mcl_of_item exhaustive and :117 item_of_mcl numeric fallback. reply.rs:415 only bridges physical Loaf into this legacy Item/pricing path. See price() at reply.rs:2008 and organic exceptions. |
| Kind | `world/src/items.rs:23` | 5 | Legacy item classifier, not a town dialogue identity. Its individual Item variants are mapped above. |
| Scenario | `world/src/lib.rs:23` | 3 | Generation/environment selector outside quoted facts. No direct town words identified. |
| Tile | `world/src/lib.rs:60` | 17 | answers/works.rs:102–104 filters finished Path tiles. Terrain distinctions feed work and reach, with no typed direct Tile-to-dialogue match identified. |
| PlaceKind | `world/src/lib.rs:133` | 8 | concepts.rs:134 mcl_of_place_kind and 148 eng_of_place_kind exhaustive. place_kinds_of_mcl at 162 has a numeric fallback. answers/place.rs:214 and answers/combine.rs:132 use closed public-place allowlists. answers/day.rs:152,236,336 intentionally withholds Home and Farm from public accounts. answers/recall.rs:508–516 is a partial legend-string reverse mapping. |
| Expression | `world/src/lib.rs:182` | 5 | Visible body expression. No direct town words identified. |
| Activity | `world/src/lib.rs:237` | 7 | answers/own.rs:225–234 doing uses activity plus whether the resident is at the described place. On-site Home, Social, Worship and Errand all become Stay. The off-site wildcard at :233 gives Go except for the explicit Work case. answers/requests.rs:125–128 selects Work, Sleep and Meal with `_ => None`. presence.rs:45 uses only Work, reply.rs:2389 only Sleep. movement.rs:111 checks Sleep for errand use. |
| Kin | `world/src/lib.rs:293` | 4 | concepts.rs:214 mcl_of_kin exhaustive. answers/own.rs:412–415 filters named relatives and :465–484 words household roles, often only one kind on a general family question. Neither is an exhaustive direct Kin match. |
| Liking | `world/src/lib.rs:304` | 6 | concepts.rs:224 mcl_of_liking and answers/own.rs:312–318 wording exhaustive. |
| Furn | `world/src/rooms.rs:11` | 9 | living.rs:334–403 converts selected furnishings into Things. Structural furnishings are represented by the room/adapters without a direct Furn dialogue match. |
| Attribute | `world/src/sheet.rs:10` | 7 | Engine capability; no typed direct wording mapping identified. |
| Skill | `world/src/sheet.rs:23` | 6 | Engine capability, not a resident self-description through a typed Skill mapping. orders/learning and talk gates use capability separately. |
| Feeling | `world/src/social.rs:62` | 4 | Used as social state. answers/opinion.rs projects selected measures into its separate answer Feeling; no direct exhaustive world Feeling match identified. |
| Evidence | `world/src/social.rs:288` | 4 | answers/wellbeing.rs:165 source_of exhaustive after eeee68c. answers/news.rs certainty and answers/sources.rs:67 own_certainty use confidence-sensitive fallbacks. Sources and claims are worded, not the ordinal. |
| Kind | `world/src/things.rs:23` | 22 | concepts.rs:13 mcl_of_thing and :41 eng_of_thing exhaustive; :69 reverse numeric. reply.rs:377–396 concept_of and :415–418 item_of have `_`; :410 kind_of uses a 16-kind GOODS list plus Wheat alias. answers/exchange.rs:40,95 and answers/caring.rs:69,89,105,126 use the reply mappings. See gap list. |
| Material | `world/src/things.rs:51` | 7 | No direct Material-to-dialogue mapping found. ThingKind mapping names the physical item, not the material metadata. |
| At | `world/src/things.rs:185` | 5 | answers/holdings.rs:80–87 and answers/reach.rs:77–82 exhaustive at the rooted location boundary. context.rs:309–313 has `_ => None` when projecting holder/location entities. motive.rs:963–966 uses `_ => continue` when recording stock locations. The root intentionally flattens In and On for the holdings answer. |
| Owner | `world/src/things.rs:200` | 3 | reply.rs:704–709 and 738–746 apply ownership gates. handle.rs:163–168 gate Take. No direct Owner-to-word mapping found; ownership can be expressed from separately resolved participants. |
| Operation | `world/src/things.rs:701` | 8 | handle.rs routes world mutations and replies invoke specific operations after validation. The operation itself is not a dialogue renderer. |
| Reason | `world/src/things.rs:721` | 13 | answers/reach.rs:85–93 converts all check errors to No via Result; handle.rs translates some errors for manipulation. No direct reason wording match. |
| Goal | `sim/src/errand.rs:28` | 2 | answers/movement.rs:111–114 exhaustive, says only Place; a Person target returns None. Other movement answers require admitted evidence. |
| Call | `sim/src/hold.rs:15` | 2 | Scheduler holds, no direct resident enum words identified. |
| TroubleKind | `sim/src/lib.rs:67` | 1 | Only Boar. Happenings use a beast code, not a direct TroubleKind wording match. town/claims.rs attack_claim uses the world incident helper. |
| Happening | `sim/src/lib.rs:112` | 18 | happen.rs:39–79 has `_ => None` after old Talk, Attacked and memory-enabled Arrived. board.rs:343–350 has a separate partial match for Incident and heated Talk. Several kinds affect state/trace without entering resident event words. |
| StoresWhy | `sim/src/lib.rs:154` | 4 | Feed store simulation and traces; no direct resident enum-to-answer match identified. wellbeing.rs:130 explicitly excludes Stores. |
| GroupKind | `sim/src/lib.rs:174` | 2 | Household/Crew affect social relations; household replies derive kin and home, not a direct GroupKind mapping. |
| ShockKind | `sim/src/lib.rs:190` | 3 | board.rs:266–269 exhaustive, with a special Farm/Fright case for Boar. Routed via numeric incident IDs. |
| Weather | `sim/src/weather.rs:9` | 5 | answers/time.rs:113 weather_quality covers all current Weather variants without a top-level wildcard, groups seasons as documented above. |
| Heard | `know/src/lib.rs:92` | 4 | Belief ingestion outcome; found-out and telling can produce secondary reports. No direct per-variant chat mapping identified. |
| Via | `know/src/other.rs:58` | 3 | Provenance metadata; answered through source/provenance family rather than a direct enum conversion found here. |
| Claim | `know/src/other.rs:62` | 3 | Models another’s Knows/Needs/Likes; receives no direct mapping in the audited answer modules. Held claim dialogue uses MCL knowledge paths. |
| EpistemicStatus | `know/src/recall.rs:14` | 3 | Evidence status for recall, not an event identity. No direct enum wording conversion identified. |
| Retraction | `know/src/withdraw.rs:25` | 3 | Bare withdrawal reply is a dialogue outcome, independent of successful memory change. town/lib.rs:489–490 currently discards the Retraction. No direct enum-to-words match. |
| Task | `town/src/answers/making.rs:29` | 3 | answers/caring.rs:71–83 maps Doing recipe/Fell/Harvest to Make/Cut/Harvest. Wildcard on the resulting task/state pair. |
| State | `town/src/answers/making.rs:40` | 5 | answers/caring.rs:71–83 uses `_ => not_making(a)` for unsupported task/state combinations, with a specific Lacks path. |
| Product | `town/src/answers/making.rs:65` | 2 | answers/caring.rs:110–113 maps Made/Gathered exhaustively. Word availability still uses reply::concept_of. |
| Req | `town/src/answers/requests.rs:34` | 10 | answers/requests.rs identifies typed wants; reply.rs responds to supported requests via the request path and ordinary reply fallbacks. No shared direct Req-to-concept table. |
| Cause | `town/src/answers/requests.rs:89` | 7 | Request reasons map through the cause reply path in requests.rs. Activity source selection at 125–128 has a wildcard. |
| OrderKind | `town/src/answers/tasks.rs:157` | 4 | answers/common.rs:122–125 matches Task and uses `_ => None` for Tax/Rule/Warn. |
| Paid | `town/src/answers/tasks.rs:202` | 2 | answers/tasks.rs:207 returns NoRecord unconditionally. No resident wage answer from this enum found. |
| What | `town/src/answers/wellbeing.rs:97` | 5 | answers/wellbeing.rs:144–154 is a string-to-What projection; caring.rs:138 detects Attacked, with uncertainty, not a complete incident narrator. |
| Mine | `town/src/answers/works.rs:36` | 3 | answers/common.rs:83–87 maps Works/Pledged and uses `_` for Neither/None. |
| Progress | `town/src/answers/works.rs:61` | 4 | answers/common.rs:72–76 maps early/current progress to Build and uses `_ => cannot_say(a)` for Done/None. |
| Section | `town/src/board.rs:38` | 4 | Board organization, with news/work/requests/goods entering existing answers through claims. |
| Source | `town/src/board.rs:66` | 7 | Board source classifications determine what facts the character can report. No direct wording for every Source identified. |
| Reply | `town/src/chain.rs:26` | 5 | orders.rs:108 answer constructs a message then translates it to Reply. The direct message→result match has `_ => Reply::Refuse` at 150. answers/tasks.rs:84 checks acceptance/bargaining, not a full wording map. |
| Event | `town/src/chain.rs:49` | 7 | answers/tasks.rs:51–76 record is exhaustive after eeee68c, explicitly ignores Reported/Postponed and unrelated events. |
| SpokenKind | `town/src/commitment.rs:350` | 2 | Promise or loan; recorded into obligations, then separately projected into debt families. |
| Fate | `town/src/commitment.rs:359` | 3 | Spoken commitment lifecycle. Owing family words separately projected debt evidence; no exhaustive Fate-to-word function identified. |
| GroupEvent | `town/src/conversation.rs:362` | 6 | Records group events. Resident talk acts use separate dialogue structure; no generic word map. |
| Drive | `town/src/drive.rs:21` | 5 | Drive::word exhaustive at drive.rs:38. Internal pressure categories are not directly enumerated in chat. |
| Need | `town/src/drive.rs:144` | 8 | Need::word at drive.rs:164 and Need::plain at :275 are exhaustive. drive.rs:304 produces a UI needs line. Conversation answers select Food/Rest/etc. without an exhaustive Need-to-utterance bridge. |
| Ending | `town/src/episodes.rs:38` | 5 | answers/social.rs:121 selects recent Left, answers/presence.rs:117 examines Left/Refused/Quarrel. No exhaustive Ending-to-word mapping. |
| Deed | `town/src/handle.rs:48` | 6 | Physical interaction executor. No direct resident enum mapping found. |
| Why | `town/src/handle.rs:59` | 6 | Manipulation outcome, outside resident wording. Reach translates broad failure into No or Unknown. |
| Done | `town/src/handle.rs:83` | 4 | Physical action result, not a resident statement. No direct map found. |
| Recipe | `town/src/ledger.rs:31` | 4 | Recipe::info exhaustive at ledger.rs:54; answers/making.rs:88–125 admits the four recipes through specific occupations; caring.rs:72–74 says output kind. No direct recipe-name verb map in this path. |
| Entry | `town/src/ledger.rs:122` | 10 | speech.rs:3243 remember_work matches Made/Felled/Eaten and ignores other ledger entries. Trade memories are recorded at a separate caller; this is intentionally a work-memory allowlist. |
| No | `town/src/ledger.rs:138` | 6 | Transaction errors are engine outcomes. Most reply paths word precondition-based refusal or transaction outcome rather than this internal result. |
| Ending | `town/src/motive.rs:364` | 4 | motive.rs:2084–2097 reaction match exhaustive. Bought thanks, NoStock/Declined have related reactions, Unmet explicitly silent. |
| Kind | `town/src/project.rs:77` | 1 | Road only; used directly by common.rs:59–75 and reply.rs:2309 status through Road wording. |
| State | `town/src/project.rs:83` | 6 | answers/works.rs:109–116 exhaustive; explicitly maps Abandoned to None. common.rs:72–76 and reply.rs:2309–2344 use partial projections. |
| Stall | `town/src/project.rs:94` | 4 | works.rs:124 treats NoWorkers specially. reply.rs:2323–2332 recognizes NoTool, with generic unfinished wording for others. No exact reason renderer. |
| Why | `town/src/project.rs:103` | 3 | All three Abandoned reasons ignored when projecting project progress, works.rs:115; no read path to resident explanation identified. |
| Event | `town/src/project.rs:158` | 11 | Effects feed culture.rs:485–504 with a partial match. Resident road answers read project snapshots, not the full event stream. |
| Deed | `town/src/reply.rs:29` | 5 | speech.rs applies deed and replies carry separate Said plans. No direct generic Deed-to-word conversion. |
| OwedKind | `town/src/speech/obligations.rs:38` | 3 | speech.rs debts_between enumerates Goods/Coins/Return and projects into families::DebtKind. |
| OwedState | `town/src/speech/obligations.rs:49` | 5 | speech.rs debts_between enumerates kept/live states and omits Broken from open-debt list. Further evidence/history paths are separate. |
| Channel | `overmind/src/affect.rs:71` | 16 | Internal affect dimensions; dialogue uses selected health, mood and need observations. |
| Social | `overmind/src/affect.rs:140` | 13 | Affect cause classes; matching events are worded through event/claim paths rather than directly through this classification. |
| Expression | `overmind/src/affect.rs:211` | 8 | Affect prototyping/expression classification outside direct resident word mapping identified. |
| Kind | `overmind/src/collective.rs:31` | 2 | Want/Plenty are internal collective assessments. Their attributed facts use claims, not a direct match in town. |
| Beast | `overmind/src/hunt.rs:15` | 2 | Town hunt execution invokes Boar explicitly (hunt.rs:123). claims.rs and world/social.rs use numeric beast IDs. Squirrel has no demonstrated town attack/hunt dialogue path; do not infer a live missing answer from the variant alone. |
| Blow | `overmind/src/hunt.rs:24` | 3 | hunt.rs:125–129 exhaustively words all three results for the deed trace, with no wildcard. Only Killed supplies the associated claim at :132–135. No equivalent resident narration of the other results was found. |
| Deed | `overmind/src/leader.rs:12` | 5 | leader.rs:22 deed_word, orders.rs:67 order construction and :130 verb helper exhaustive. orders.rs:87 eligibility has guarded exclusions plus `_ => None`. |
| Receiver | `overmind/src/leader.rs:33` | 3 | answers/tasks.rs:148 recipient exhaustive; Anyone and Trade intentionally do not disclose a named target. |
| Lapse | `overmind/src/leader.rs:41` | 3 | No specific resident state/reason line. tasks.rs:114 carries status for author only; other participants see evidence reconstructed from task events. |
| TaskState | `overmind/src/leader.rs:51` | 5 | answers/tasks.rs:114–124 creates limited observed state; Common wording does not report TaskState directly. chain.rs:289 selects Taken with a wildcard for all other cases in the executor (outside word mapping). |
| Act | `overmind/src/leader.rs:105` | 3 | Treasury day uses Publish at treasury.rs:111–115; Lapse/Fail have no direct town resident wording found. |
| Power | `overmind/src/leader.rs:152` | 10 | treasury.rs records uses and associated actions, without a direct Power dialogue match. |
| RuleKind | `overmind/src/leader.rs:171` | 2 | treasury.rs:43 rule_text words both kinds for board notes exhaustively. Notes are not learned claims; no corresponding resident answer. |
| Decree | `overmind/src/leader.rs:178` | 7 | answers/tasks.rs:100–106 known and :188–192 orders exhaustive after eeee68c. treasury.rs:120–148 exhaustive executor and board path. Rule/Warn board wording, no claims; remaining non-order powers intentionally outside this particular task answer. |
| Op | `overmind/src/op.rs:31` | 15 | Internal action notation; speech reaches a separate MCL message/operation. No direct generic town words for each variant. |
| Measure | `overmind/src/picture.rs:14` | 5 | treasury.rs:143 issues warning words using Measure::word from overmind. Task causes and board also carry measurements. No direct town match needed for word. |

### Authoritative non-enum values

| Domain | Declaration | Coverage |
| --- | --- | --- |
| Trades | `world/src/social.rs:45`, 16 strings | `town/src/concepts.rs:177–211` covers all 16 and adds baker. World code 0 denotes newcomer; unknown strings fall back to code 0 in world, while concepts returns None/empty. |
| Incidents | `world/src/social.rs:18–25`, 4 codes | Fright, quarrel, theft and boar field damage enter `town/src/claims.rs:153` through the world MCL helper. The answer subset in `answers/wellbeing.rs:144–154` includes those event meanings plus attack. |
| Beast codes | `world/src/social.rs:29–39`, 2 codes | Boar and squirrel have words. The numeric fallback says beast. A real Squirrel town encounter was not identified. |
| Claim/deed predicates | MCL legend and typed event roles, plus `town/src/memory.rs` work filter | `town/src/answers/day.rs:70` uses an intentional seven-predicate daily-account list. `town/src/answers/people.rs` and `answers/news.rs` project separate known reports. Novel predicates need coverage even where no Rust enum wildcard exists. |

## Other declarations inspected for scope

The lexical inventory includes the following answer types, engine validation, UI/trace, scheduling, relationship and other internal types. Some carry facts represented through the world types above. No standalone per-variant world-to-word conversion was established for these in this pass.

| Enum | Definition | Variants | Constructor names |
| --- | --- | ---: | --- |
| Joint | `world/src/joint.rs:49` | 6 | Alone End Straight Corner Tee Cross |
| Edit | `world/src/terrain.rs:29` | 6 | Fell Clear Road Block Plant Swing |
| Refuse | `world/src/terrain.rs:46` | 5 | OutOfMap NotTree NotClear Occupied Same |
| Refuse | `world/src/things.rs:221` | 9 | Missing Cycle NotContainer NotSurface Closed Full NotStackable TooFew Different |
| Lot | `world/src/things.rs:694` | 2 | Thing Count |
| Facing | `sim/src/lib.rs:87` | 4 | Down Up Left Right |
| Event | `sim/src/lib.rs:197` | 10 | Slot Contact Mood Incident Relief Strain Tidings WorldDay Trouble Prowl |
| Pathfinder | `sim/src/path.rs:61` | 2 | Buffered Reference |
| RefKind | `know/src/context.rs:31` | 4 | Person Thing Place Kind |
| RefFilter | `know/src/context.rs:50` | 5 | Person SpecificThing ThingOrKind Place NonPerson |
| Givenness | `know/src/context.rs:65` | 3 | InFocus Familiar New |
| Resolve | `know/src/context.rs:82` | 3 | One Ambiguous None |
| BroadCategory | `know/src/context.rs:176` | 5 | Person Place Thing Time Quality |
| Reconsider | `know/src/context.rs:717` | 3 | Keep KeepOther Drop |
| Origin | `know/src/evidence.rs:20` | 4 | Observed External Asserted Unattributed |
| Learnt | `know/src/lib.rs:135` | 3 | New Replaced Merged |
| TrustDomain | `know/src/other.rs:37` | 5 | StockReport Promise Price Gossip Directions |
| Stability | `know/src/state.rs:96` | 2 | Stable Mutable |
| StateLearnt | `know/src/state.rs:100` | 7 | New Replaced Refreshed Support NoCredit Rival Older |
| Row | `town/src/acts/mod.rs:22` | 24 | Order Permit Forbid Advise Complain Praise Comfort Confirm Deny Introduce Report Correct Explain Describe Announce Assign Delegate Cancel Suggest Recommend Doubt Verify Recall Retell |
| Holds | `town/src/acts/mod.rs:116` | 3 | True False Unknown |
| Holder | `town/src/admit.rs:38` | 2 | Person Place |
| Motive | `town/src/admit.rs:134` | 4 | Gain Protect Spare Mischief |
| Intent | `town/src/admit.rs:143` | 5 | Sincere Opinion Figurative Inference Deceive |
| Support | `town/src/admit.rs:153` | 4 | NotAssertive Observation Told Inference |
| Reason | `town/src/admit.rs:177` | 6 | NoClaim NoBelief ValueUnknown ContradictsOwnBelief PremiseUnsupported NotDeception |
| Admission | `town/src/admit.rs:194` | 3 | Admitted AdmittedAsDeception Refused |
| TruthStatus | `town/src/admit.rs:262` | 4 | Entailed Contradicted NotCheckable Ambiguous |
| Via | `town/src/answer.rs:39` | 3 | Adapter Passed Text |
| Offered | `town/src/answers/buying.rs:19` | 2 | Unsaid Named |
| Stands | `town/src/answers/claims.rs:18` | 5 | Alone Agreed Disputed Withdrawn Unknown |
| SupplyQueryKind | `town/src/answers/combine.rs:736` | 3 | Who Where PurposeNeed |
| ClashKind | `town/src/answers/conflict.rs:34` | 2 | Quarrel Attack |
| How | `town/src/answers/conflict.rs:41` | 5 | Did Got Saw Heard Told |
| Ended | `town/src/answers/conflict.rs:52` | 4 | Won Fled Parted Unknown |
| Day | `town/src/answers/day.rs:17` | 2 | Today Yesterday |
| Withheld | `town/src/answers/day.rs:117` | 3 | Rule Private Unnamed |
| Standing | `town/src/answers/exchange.rs:17` | 3 | Held Believed Unknown |
| Wares | `town/src/answers/exchange.rs:67` | 4 | Goods Empty Elsewhere NotASeller |
| DebtKind | `town/src/answers/families.rs:26` | 2 | Promise Loan |
| DebtState | `town/src/answers/families.rs:35` | 4 | Open Due Overdue Kept |
| Who | `town/src/answers/families.rs:100` | 8 | Me Asker Person Asked Thing Place Kind Other |
| Outcome | `town/src/answers/families.rs:265` | 4 | Answered Declined Observed Legacy |
| How | `town/src/answers/holdings.rs:28` | 3 | InHand AtHome AtWork |
| Part | `town/src/answers/holdings.rs:51` | 4 | Yes NeedsIt NotMine None |
| Mode | `town/src/answers/modes.rs:16` | 3 | Legacy Observe Selected |
| Family | `town/src/answers/modes.rs:29` | 9 | Going Caring Common Social Quarrels Owing Ways Sources Exchange |
| State | `town/src/answers/movement.rs:18` | 2 | Walking Arrived |
| Seen | `town/src/answers/movement.rs:36` | 4 | Here Walking Remembered Unknown |
| Source | `town/src/answers/movement.rs:51` | 3 | Saw Heard Told |
| Want | `town/src/answers/news.rs:54` | 4 | News Board Help Work |
| Feeling | `town/src/answers/opinion.rs:20` | 4 | Warm Cool Neutral Unknown |
| Strength | `town/src/answers/opinion.rs:70` | 3 | Sure Thinks Doubts |
| Source | `town/src/answers/opinion.rs:80` | 3 | Saw Told Heard |
| Measure | `town/src/answers/opinion.rs:135` | 3 | Liking Trust Familiarity |
| Compared | `town/src/answers/opinion.rs:143` | 4 | First Second Same Unknown |
| Household | `town/src/answers/own.rs:34` | 3 | Spouse Children Family |
| Want | `town/src/answers/own.rs:41` | 16 | Trade Home Sleep Workplace Doing Likes Years IsTrade IsPerson WorksHere Age OtherAge Origin Family Feel Why |
| Feel | `town/src/answers/own.rs:77` | 13 | Hungry WantsFood NeedsFood Tired Sad Angry Happy Afraid Ill Hurt Well Busy SleptWell |
| AgeDecision | `town/src/answers/own.rs:268` | 3 | Withhold Relative Exact |
| Tells | `town/src/answers/people.rs:42` | 3 | Openly Guarded Not |
| Want | `town/src/answers/people.rs:72` | 6 | Who Know KnowTrade Opinion WhoTrade LivesHere |
| Target | `town/src/answers/place.rs:55` | 9 | Here Called TownCalled Kind Trade Person Sleep Eat Distance |
| Sought | `town/src/answers/place.rs:299` | 2 | Place Unsettled |
| Busy | `town/src/answers/presence.rs:29` | 5 | Free InTalk Working Resting Expected |
| Waiting | `town/src/answers/presence.rs:105` | 3 | Nothing Answer Delivery |
| Answer | `town/src/answers/reach.rs:17` | 3 | Yes No Unknown |
| Target | `town/src/answers/reach.rs:25` | 2 | Thing Place |
| Crowd | `town/src/answers/recall.rs:44` | 3 | Saw At Bought |
| Shape | `town/src/answers/recall.rs:52` | 10 | See SeenBy Together Encounter Line Trade Remember Crowd Owe Often |
| Wants | `town/src/answers/recall.rs:77` | 6 | Whether When What Where How Who |
| Named | `town/src/answers/recall.rs:94` | 3 | Today Yesterday Part |
| Named | `town/src/answers/site.rs:16` | 3 | None One Several |
| Meta | `town/src/answers/talk.rs:30` | 4 | Repeat Reword Sure Hear |
| Point | `town/src/answers/telling.rs:19` | 5 | Who Why When Where What |
| Answer | `town/src/answers/telling.rs:29` | 4 | Told NotKept NotTold Gone |
| Target | `town/src/answers/time.rs:33` | 5 | Part Late Day Season Weather |
| Level | `town/src/answers/wellbeing.rs:24` | 6 | Fed Wants Hungry Rested Pressing Unknown |
| Source | `town/src/answers/wellbeing.rs:107` | 5 | Own Seen Board Told Heard |
| NotATime | `town/src/answers/when.rs:33` | 3 | BeforeTheWorld TooFar Vague |
| Part | `town/src/answers/when.rs:57` | 4 | Morning Day Evening Night |
| How | `town/src/answers/works.rs:18` | 5 | TakesPart Made Heard OnTheBoard Saw |
| Level | `town/src/attention.rs:27` | 4 | Talk Near Mid Far |
| Asset | `town/src/commitment.rs:13` | 2 | Coins Goods |
| Condition | `town/src/commitment.rs:27` | 2 | StayThrough Deliver |
| Resolution | `town/src/commitment.rs:55` | 2 | Fulfilled Breached |
| Status | `town/src/commitment.rs:62` | 4 | Accepted Fulfilled Breached Expired |
| Error | `town/src/commitment.rs:85` | 12 | InvalidParticipant InvalidAsset InvalidCondition NoContribution DuplicateId SlotTaken MissingPact NotActive TooEarly TooLate Insufficient Overflow |
| Norm | `town/src/culture.rs:87` | 5 | HelpStrangers Reciprocity Politeness TrustCalibration Cooperation |
| Lived | `town/src/culture.rs:122` | 9 | Helped Refused Returned Kept Broken PoliteTo CurtTo Joined Deserted |
| How | `town/src/deceit.rs:37` | 3 | Deny Understate PutOff |
| Barrier | `town/src/delivery.rs:18` | 4 | None OpenDoor ClosedDoor Wall |
| Span | `town/src/demo.rs:6` | 2 | Evening Week |
| Phase | `town/src/demo.rs:21` | 5 | Open Dinner Overnight Morning Finished |
| Value | `town/src/floor.rs:52` | 3 | Low Normal Urgent |
| Why | `town/src/floor.rs:62` | 5 | Overlap TheirTurn Quiet NoCredit Queue |
| Permit | `town/src/floor.rs:77` | 3 | Allow Interrupt Defer |
| JoinReason | `town/src/floor.rs:86` | 2 | Topic Addressed |
| LeaveReason | `town/src/floor.rs:95` | 3 | TopicOver WorkCalls Walked |
| Role | `town/src/floor.rs:155` | 3 | Addressee Side Bystander |
| Seen | `town/src/handle.rs:38` | 3 | Plain Closed Far |
| Correction | `town/src/hear.rs:455` | 3 | None Replaces Disagrees |
| Route | `town/src/household.rs:15` | 4 | Bread Rent Sponsor Promise |
| Talk | `town/src/idiolect.rs:19` | 3 | Terse Plain Talkative |
| Offer | `town/src/infer.rs:16` | 7 | Sleep Eat Way Work Shelter Help Who |
| Sign | `town/src/infer.rs:35` | 2 | Quality NoCoins |
| Intent | `town/src/intent.rs:25` | 8 | Tell Warn Avoid Ask Post Request Offer Nothing |
| Kind | `town/src/intent.rs:46` | 8 | Tell Warn Avoid Ask Post Request Offer Nothing |
| Who | `town/src/intention.rs:31` | 3 | Speaker Addressee Any |
| Cond | `town/src/intention.rs:39` | 2 | Sells Lends |
| Account | `town/src/ledger.rs:19` | 4 | Person Place Outside Pledged |
| Without | `town/src/living.rs:90` | 4 | Axe Spade Food Wood |
| Kind | `town/src/memory.rs:21` | 7 | Sight Talk Move Trade Deed State Summary |
| Ev | `town/src/memory.rs:56` | 5 | Did Got Saw Heard Told |
| Topic | `town/src/memory.rs:295` | 2 | Thing Person |
| Coins | `town/src/methods/after.rs:16` | 3 | Empty Some Unknown |
| Qty | `town/src/methods/after.rs:24` | 2 | Known Unknown |
| Whereabouts | `town/src/methods/after.rs:30` | 2 | At Unknown |
| Goal | `town/src/methods/mod.rs:34` | 1 | Have |
| Why | `town/src/methods/mod.rs:40` | 11 | NoCoins PriceUnknown NoStock NotAsked NotMyWork NoOven NoSource NoKind Cycle TooDeep OutOfBudget |
| State | `town/src/methods/mod.rs:64` | 3 | Holds Blocked Unknown |
| Source | `town/src/methods/mod.rs:72` | 2 | Person Place |
| What | `town/src/methods/mod.rs:79` | 9 | Holds Stock Buy Ask Receive Make Facility Tool Input |
| Route | `town/src/methods/mod.rs:118` | 4 | Held Bought Given Made |
| LineKind | `town/src/minds.rs:102` | 4 | Greeting Question Request Other |
| Mode | `town/src/minds.rs:171` | 3 | Rules Net Compare |
| Feel | `town/src/minds.rs:1409` | 3 | Off On Afraid |
| Motive | `town/src/motive.rs:88` | 6 | Shortage Hunger Body HeardNeed Question Greeting |
| CandKind | `town/src/motive.rs:150` | 18 | Answer AskMissing Volunteer ExpressNeed Suggest Negotiate Withhold Greet Wait KeepWorking Leave Help Decline Mutter Tell Remark Thank LookingForMe |
| Class | `town/src/motive.rs:290` | 9 | Greeting Request Offer Mutter News Hearsay AskAfter Remark Thanks |
| Answer | `town/src/motive.rs:339` | 4 | Has NoStock Quoted Refused |
| Learn | `town/src/motive.rs:387` | 5 | Told Sold Reported Kept Gift |
| Reason | `town/src/orders.rs:20` | 3 | Absent TooOld NoNerve |
| SpeechMode | `town/src/organic.rs:16` | 2 | Old Organic |
| SpeechTarget | `town/src/organic.rs:49` | 4 | Open Person Group SelfTalk |
| PerceivedSpeaker | `town/src/organic.rs:88` | 3 | Known Seen Unseen |
| PerceivedAddress | `town/src/organic.rs:97` | 4 | ToMe ToOther Open Unknown |
| Kind | `town/src/overhear.rs:48` | 3 | Clear Partial Misheard |
| Kind | `town/src/player_facts.rs:24` | 5 | Name Origin Trade Need Promise |
| Pending | `town/src/player_facts.rs:78` | 3 | Gossip Voice Ask |
| Binary | `town/src/profile.rs:13` | 2 | Game Headless |
| Act | `town/src/project.rs:421` | 3 | Fell Clear Road |
| Fail | `town/src/project.rs:428` | 2 | NoTool Blocked |
| Story | `town/src/recall.rs:16` | 6 | Coat Bowl Loaf Knocks Guide Door |
| Grounding | `town/src/repertoire.rs:30` | 3 | Mentioned Identified Confirmed |
| Gain | `town/src/repertoire.rs:41` | 3 | None Receptive Productive |
| Family | `town/src/reply.rs:39` | 6 | Close Waiting WhyLeft Way Known Matter |
| Known | `town/src/reply.rs:67` | 4 | HowKnow WhoSays SameSay WhoElse |
| Dialogue | `town/src/reply.rs:77` | 42 | Ordinary Take Select Unquoted QuoteSize CheckPrice Payment DeclineItem DeliveryOffer WhichItem WhichPeople CheckWord DropWord StockReason Condition WhichReason WaresReason AbsentKin WhichPlace Route Site Kin Work Residence Notice DayAccount DayMore Story StoryOf Family Withdraw Personal Invite AskedToBuy Challenge RefusalReason Referral All Rephrase UnresolvedRecall WhichQuestion Unclear |
| Role | `town/src/reply.rs:195` | 4 | Main Extra Stock Price |
| LoanGround | `town/src/reply.rs:2266` | 5 | Stated CoinPolicy Stored Needed Trust |
| Cause | `town/src/report.rs:22` | 9 | None Event Mark Source Claim Snap Trouble Board Talk |
| Act | `town/src/report.rs:51` | 13 | Seek Go Avoid Review Asked Offered GaveUp Back TakeUp Answer Accept Done FoundOut |
| Answer | `town/src/report.rs:83` | 6 | Agree Counter Decline Paid Lied Void |
| What | `town/src/report.rs:189` | 17 | Learnt Seen Told Tale Paper Rumour Op Faded Entry Down Deed Read Intent Act Group GroupTold Waited |
| Source | `town/src/said_record.rs:25` | 2 | Reply Own |
| Reason | `town/src/scheduler.rs:22` | 4 | Left Superseded NoLongerRelevant Blocked |
| State | `town/src/scheduler.rs:46` | 6 | Proposed Scheduled Revalidated Emitted Cancelled Replanned |
| Verdict | `town/src/scheduler.rs:96` | 3 | Emit Cancelled Replanned |
| Reader | `town/src/snapshot.rs:20` | 3 | Policy Will Motive |
| LocationTopic | `town/src/speech/interpret.rs:8` | 1 | OwnWork |
| Anchor | `town/src/speech/interpret.rs:44` | 17 | None Price Loan Buyer NoStock NoWares News Place Work Address Family AbsentKin Correction Dispute Referral Offering Words |
| Source | `town/src/speech/interpret.rs:523` | 11 | Direct Competing PastEvent UnresolvedPastEvent PastAskForAddressee PrecedingTopic AmbiguousFollowUp Construction UnresolvedSpeechEvent OpenSlot PredictedWord |
| Source | `town/src/speech/obligations.rs:65` | 2 | Loan Promise |
| Verdict | `town/src/speech/observe.rs:15` | 5 | Same Differs Several Gap Declined |
| Cut | `town/src/speech/thread.rs:19` | 4 | Spoken Left Alarm Busy |
| Why | `town/src/speech/thread.rs:32` | 4 | Changed Left Superseded Asleep |
| Phase | `town/src/speech/thread.rs:45` | 5 | Pending Speaking Delivered CutShort Cancelled |
| Event | `town/src/speech/thread.rs:59` | 3 | PartHeard Cut Cancel |
| Part | `town/src/speech/thread.rs:111` | 5 | Plain Price Stock Place Story |
| How | `town/src/speech/thread.rs:132` | 4 | Anew Again From Drop |
| Moved | `town/src/speech/thread.rs:189` | 3 | Same Other Left |
| Resumption | `town/src/speech/thread.rs:200` | 2 | Interrupted AsideAnswered |
| Dropped | `town/src/speech/thread.rs:209` | 5 | Visitor Moved Late Nothing Once |
| Resumed | `town/src/speech/thread.rs:224` | 3 | Aside AsISaid Drop |
| Called | `town/src/speech/thread.rs:271` | 5 | Work Hunger Late Rest Errand |
| Volume | `town/src/speech.rs:50` | 3 | Whisper Say Call |
| Reach | `town/src/speech.rs:69` | 6 | OutOfRange Heard Understood Attentive Responding Ignored |
| DeedOutcome | `town/src/speech.rs:111` | 3 | Suppressed Rejected Applied |
| Report | `town/src/speech.rs:464` | 4 | None Question Pair Answer |
| Kept | `town/src/speech.rs:644` | 2 | Stored Refused |
| Kind | `town/src/turns.rs:50` | 8 | Prompt Close After Return Leave Woken Decline Parting |
| Parting | `town/src/turns.rs:95` | 3 | Done CanDefer CourtesyOnly |
| Domain | `town/src/variants.rs:15` | 4 | Greeting ItemWord PriceCustom Saying |
| Mood | `town/src/wait.rs:112` | 3 | Attending Restless Leaving |
| Why | `town/src/wait.rs:129` | 4 | Patience Sleep Called Bell |
| Watch | `town/src/wait.rs:156` | 2 | Restless Left |
| Agency | `overmind/src/affect.rs:132` | 3 | Me Other Nobody |
| Note | `overmind/src/apply.rs:77` | 4 | Done Clamped Dropped Heard |
| Bond | `overmind/src/op.rs:14` | 3 | Familiarity Liking Trust |
| Strand | `overmind/src/op.rs:22` | 3 | Anxiety Irritability Suspicion |
| Term | `overmind/src/person_reward.rs:15` | 5 | Health Safety Needs Goals Relations |
| Gap | `overmind/src/picture.rs:63` | 3 | Off Blind Unknown |
| RecordPhase | `overmind/src/record.rs:73` | 2 | Decide React |
| Term | `overmind/src/reward.rs:15` | 5 | Food Economy Safety Wellbeing Information |
| TasteKind | `overmind/src/taste.rs:25` | 8 | Sweets Ale Bread Meat Tonic Flowers Gossip Praise |
| Reason | `overmind/src/taste.rs:67` | 7 | Off Greeting Duplicate Indifferent Warm Disliked SuspectedMotive |

This is not a function-level exhaustiveness claim for arbitrary MCL predicates, every filter over domain enums, flags/integers, or internal enums in the appendix. The explicit mappings and open gaps above are the basis for P31b review. No repository sources were changed.
