# One More Bowl

Director's proposal, second pass, 2026-12-14. The [play guide](demo-play.md) describes the first playable implementation and the differences from this design. The recorded cases at the end of this document are the pre-change baseline.

The [implementation graph](demo-implementation.md#1-build-order) maps the proposed mechanics to modules, dependencies, regression tests and a first playable evening.

**You have six nights paid at the inn. On the seventh evening, whose table will have a place for you?**

When the first snow falls, the town stops heating the upstairs rooms. People move into a few warm rooms for the winter. On arrival the keeper hands you a chipped blue bowl. On the last evening you see that bowl again. Where it sits, who put it there and who is missing from the table tell the story of your week.

**The other question is what people will say about you when you leave the room.** The player arrives in the middle of stories about strangers. By the last evening, a stranger may be telling one about the player. A place to stay gives this demo a finish. A story taking on a life of its own gives it a reason to be played again.

### What every playthrough needs

Give people limited time, goods, relationships, imperfect knowledge and the ability to change their minds. Someone can decide to help, take a risk, keep quiet or tell a story for the pleasure of telling it. Let a player see an effect and respond while there is still time. The deadline runs even in a quiet week.

Employment, physical fatigue, drinking, hangovers, hunting, a particular legend and a living dragon are all optional. Waiting until morning is a time control and works without a fatigue system. Test a complete path with all of these examples absent. A neighbour might need a share of food and have room to spare. Another can arrange an introduction after the player keeps a confidence. Both routes require someone able and willing to honour the agreement.

## What the player can finish

Start at noon on day one with the bowl and the terms of your six nights known. You can walk straight into the square. A resident is doing something that reveals a need. Two people disagree about something nearby. Choose both situations from the town's actual state and give each a different contact. In one opening, a delivery is too large for one person while two neighbours disagree about whether the short road is safe. If you walk away someone else can split the load, take the long road or arrive late.

By **20:00 on the seventh day**, secure one winter place. A person with authority over a heated space offers specific terms. There must be a free place, a portion of the winter provision and a reason to take you in. That reason might be a prepaid stay, a continuing work agreement or someone's decision to share their own food on your behalf. A household may have a spare bed and still be short of food. A friend can promise support without owning a spare bed.

The player sees the terms and can accept, decline or negotiate. Accepting reserves a real place and provision. A paid-up bed is safe. A conditional offer names the obligation, deadline and consequence before acceptance. A rumour can prompt a conversation or change a future offer. It cannot silently cancel a settled deal. A replacement agreement releases the previous reservation in the same transaction. Let the player settle early and explicitly advance to the dinner, stopping for any unresolved condition.

At the bell, close the ledger exactly once, even during sleep, waiting or recovery. A valid accepted place means success. Without one you spend the first night on the public bench with no arrangement for winter. The demo ends either way. Show the common room, then a short scene the following morning. Let the player see who wakes them and what became of one person their choices affected. If someone present knows a story about them, let that person tell the version they actually hold. If there is no such listener or teller, leave the moment quiet. If the player never learnt a secret, the ending keeps it. The developer's chronicle can explain more.

The town's condition is a second outcome. You can have a secure bed while the fields stand empty. You can save the harvest and still be a stranger. There is no final town-wide vote.

## A story that changes who works

Win is afraid to return to the farm. Alta needs the harvest brought in. She offers you Win's shift and explains that she can afford only one winter hand. You see the unused hook for Win's coat. On the way home Win asks whether you could walk to the field together tomorrow.

| What you do | Who acts next | What changes for you |
|---|---|---|
| Take the shift and leave Win alone | Alta sees the delivery arrive. Win starts asking elsewhere. | You can negotiate winter work. Another household may hire Win ahead of you. |
| Help Win return safely | Win resumes work. Alta no longer needs a substitute. | Your wage disappears. Win can offer a reference or a place at home if the family has room. |
| Put both of you on the same load | Alta will only pay once. Win can refuse the split. | A faster delivery may free the afternoon for another employer. You need to agree who gets paid. |
| Pass on a warning about the field | A second worker may stay away. A relative may go and check. | Fear can keep you employed while the farm loses the surplus needed to house you. |
| Arrive after someone else has helped | The replacement has already claimed the wage. | The delivery has created stock at the inn. Ask who needs it unloaded or sold. |

These are thought experiments. Win and Alta come from seed 1. The proposed rules must work when the names, trades and relationships change. Win should be able to get home safely without ever inviting you. That makes a later invitation mean something.

## How one promise creates the next decision

1. **A shortage has an owner.** A lost shift, an undelivered load or an occupied place changes someone's plans. The person who bears the cost can work, ask, offer terms, find a substitute or give up. A board notice points to that person. There is also work to be found by looking at a queue or asking why a door is shut.
2. **Trying out is real work.** A small paid delivery is the first test. The customer needs it even if no one wants a permanent job. A successful shift establishes what someone saw you do. A different employer can ask that witness. A first failure may mean supervised work, lower responsibility or a replacement. A repeated failure with no cover can cost the next shift. Earned wages stay earned.
3. **Time and goods have competing uses.** Give an hour to a neighbour and the shop may shut. Take the only cart and someone else must make two trips. The same sack cannot feed a household and be sold again. A substitute gives up their own time. Pay from a named purse and reserve goods against one owner. A small number of dated deliveries and winter portions is enough for the demo.
4. **Separate what happened, what was seen and what was decided.** Record the deed once. A witness can know only part of it. Someone else may repeat it, doubt it, seek confirmation or consciously misrepresent it for a reason. A retelling from the same source adds no independent witness. An employer may care about punctuality while a host values discretion.
5. **Leave a way to respond.** Give the player a concrete sign within three exchanges. A change of shift, a named source or a demand for a guarantor is playable information. Asking who said it, bringing evidence, accepting responsibility, making restitution and arranging cover have different effects. An apology cannot put a missing load back in the store.
6. **Let consequences run out.** Open a new need only when a real shortage or obligation changes. Merge duplicate requests for the same slot. A household with no unmet need can simply go home. Close an offer when its reason disappears. Keep valid debts and evidence after the notice comes down.

## How a local legend lives

An ordinary memory can become a story when someone has a reason to recall it. There are also stories whose only surviving source is a household tradition. Generate the remembered telling in the town's past. A resident can truthfully remember hearing it while doubting its contents. A true event can go unnoticed. A false tale can change the price of a delivery. A favourite joke may have no practical effect at all.

Keep four questions separate.

| Question | Example | What the engine needs to preserve |
|---|---|---|
| What is physically there? | A loose shutter at the disused kiln. | The cause exists before anyone discusses it. Hearing a tale cannot spawn a creature. |
| What did somebody perceive? | Nela heard three knocks at dawn. | Place, time and the sound. She did not see the cause. |
| What do people make of it? | A family says three knocks mean a stranger needs shelter. A merchant suspects something dangerous. | Who heard each version from whom, their own conviction and why they might repeat it. |
| What did somebody do about it? | A household sets an extra bowl. A carrier changes roads. | A real decision, its reason, the person who bears its cost and when to reconsider it. |

Let a place, object, season, familiar phrase or new incident bring back an old account. A person chooses whether to share it according to company, trust, interest, privacy and habit. Someone may entertain a friend, honour a relative, discourage a competitor or warn a neighbour. Someone else may laugh, ask, check, repeat, dismiss it or say nothing. Retellings can lose details. A new interpretation, an honest error and a deliberate invention need distinct sources. A repeated version can become familiar without becoming independent evidence.

### Three knocks, one evening

Nela hears a sound. Iwo connects her account to the custom of setting another bowl. Miron sells fuel and would rather people stayed away from the kiln. Any of them might keep quiet. The following are possible consequences of household decisions.

| Intervention | Immediate decision | What remains tomorrow |
|---|---|---|
| Ignore the talk | A carrier chooses the longer road. | A baker may need a second pair of hands. Someone else may already have helped. |
| Tell a host about the custom | She sets a bowl for a stranger. | The gesture can start a conversation. A winter place still requires room, food and agreement. |
| Reproduce the sound for the carrier | He may try the short road again. | The morning's missed delivery stays missed. His sister may still take the long road. |
| Publicly mock the custom | A host stops discussing family matters with you. | A sceptical neighbour might trust your judgement. The host can keep the custom. |
| Visit the kiln together and share a meal there | The group has a new memory with several witnesses. | Someone can later describe the player as the stranger who answered the three knocks. |

Showing how a shutter sounds establishes one possible cause. Only people who hear the demonstration or receive a report can update their plans. A person may stop fearing the kiln and keep setting a bowl every winter.

### Stories can overlap or pass unnoticed

| Story heard in town | Why it comes up today | What can survive it |
|---|---|---|
| The baker leaves a loaf on the old wall for a ghost. | A missing loaf matters when a delivery comes up short. | A neighbour may be collecting it in private. The player can account for the bread without naming the recipient. |
| A family never takes in a stranger. | A guest is turned away in the rain. | The household might already be supporting someone out of sight. A quiet introduction can be more useful than a public defence. |
| An animal guides lost walkers home. | Two people remember the same path differently. | A walking companion, a local nickname or just an enjoyable conversation. Nobody owes the player a solution. |
| A newcomer walked into the cold for a neighbour. | Somebody recognises a borrowed coat at supper. | One listener repeats the kindness. Another remembers the delivery the player missed that night. Both versions may be true. |

Do not link every story to one hidden cause. Let unrelated stories share a person, a road or a scarce loaf when circumstances allow. A secret may be private, a mystery may remain open and a legend can be worth repeating after its literal explanation is known. Allow an entire week with no supernatural event.

### The fifth beer is one optional example

Try the same dawn delivery after staying up with a neighbour, taking a detour, accepting a second promise or spending the evening drinking. The common questions are who saw what, who expected the delivery and who covered it. Seeing one cup cannot establish a count of five. A regular might remember a stagger and the buyer can truthfully report an on-time delivery. If a substitute helps, they may need your afternoon. If the player blames an innocent carrier, a receipt can clear them. The story still works if no drink or bodily penalty exists in the game.

## What belongs in the valley

Start with one town, sixteen residents, the existing wild edge and a week. No outside arrivals, emergency money, imported rumours or supplies. The calendar provides a known deadline. A seed varies family ties, who has spare food, who owns a cart, who is willing to share a room, and which two people have a reason to distrust one another. Keep at least two viable opening opportunities with different owners. The inn's preparations and a household's delivery work even in a quiet town.

| Place | What a newcomer can try | What changes elsewhere |
|---|---|---|
| Farm | Cover a hand or accompany someone back to work | A real delivery supports one more place or a sale. The same worker cannot cover two jobs. |
| Inn | Receive a delivery, take the late shift or host a meeting | A tired stranger can meet a witness who works nights. A missing delivery may change what the keeper can promise. |
| Workshop | Return a borrowed cart on time, then take responsibility for another order | The cart can be bought, hired, borrowed against a guarantee or earned through work. Its absence affects the next user. |
| Wild edge | Investigate the danger, bring back evidence, arrange help or let someone else handle it | The fields can recover while a dispute over credit and payment continues. |

Keep winter places local. Rent should require earnings beyond the player's starting purse. A guest can bring provisions instead of money. Someone can share their own allocation, which makes the sacrifice visible at dinner. Paying for a room, earning a place through work and being invited by a household all lead to different obligations the next morning.

**If a dragon exists, it has the same problem as the player.** It needs somewhere to winter. A tale about it may circulate in a valley with no dragon. A real creature might be present where nobody has heard the tale. Decide the physical cause and the history of the account separately when creating a world, respecting any genuine observations. A later prototype could let a creature heat another room while consuming food and frightening workers. The calendar and ending work with or without the kiln.

## Production order

| Order | Playable result | Test before expanding |
|---|---|---|
| 1. One playable evening | Two households, one decision to avoid a place, a conversation that can change it, a real place to offer and a closing meal. Compress the week for testing. | Reach either table or the bench on the same seed. Ignore the story and still finish. Catch a repeated rumour returning to its original source. |
| 2. Make changing your mind visible | Let a person explain a decision, hear a competing account and keep, revise or withdraw the plan for a stated reason. | Reproduce seeds 1 and 127 as regression cases. A lost detail never invents a person. A corrected reason changes only the relevant pending action. |
| 3. Give the town a past worth retelling | Seed a family custom and a private memory. A current cue can bring either back. Let players ask for a source, verify, confide or pass it on. | Run a true, a mistaken and an unverified version. A story may stay within one household. Two retellings from one source confer no new evidence. |
| 4. Spend the week | Restore seven days. Add time controls, competing offers, an optional paid shift and a replacement. A resident may retell a player deed at dinner. | Finish without working, drinking, hunting or investigating. Also play after losing work. Test an early secure place and a missed deadline. |
| 5. Decide what earns more depth | Trial one extra rule at a time, such as a loan, physical tiredness or heat from the kiln. | Keep a rule when it creates a materially different decision in more than one situation. No particular example is a release dependency. |

Budget **25 to 40 minutes** for a first playtest. This is a target. At the current default pace the 152 game hours from noon on day one to 20:00 on day seven take about 152 real minutes of unpaused walking. Keep reading free. Let committed actions consume stated time. Stop a skip at a decision the player can perceive. Sleeping through an event gives no knowledge of it.

Use the existing [timeline](../crates/town/src/timeline.rs) for work, sleep and the deadline. Extend the [request terms](../crates/town/src/request.rs) with a performer, deliverable, due time, reserved payment and agreed substitute. Track actual fulfilment separately from who believes it. Connect [vacancies](../crates/town/src/board.rs) to [lost farm output](../crates/sim/src/errand.rs) without charging the loss twice. The local household owns its reservations. A [visit](../crates/app-game/src/room.rs) is distinct from a winter agreement. Record sources and consequences in the chronicle. The journal only shows what the player learnt.

The [generated past](../crates/overmind/src/past.rs) already provides deeds and relationships. [Casual exchanges](../crates/town/src/talk.rs) favour a recently acquired [deed](../crates/world/src/social.rs), with a one-day window and limits on relays. Preserve that fast path. Add a separate opportunity to recall a relevant older account when a cue is present. Retain the original evidence dates and link each retelling to its parent. A teller can know a custom without asserting it as fact. Make the same moves available to the player and residents. The voice can only express what the teller knows or chooses to claim.

For each pending action record the belief or obligation it depends on. When related evidence changes, [reweigh](../crates/town/src/weigh.rs) only the affected person's open decision. Retain separate reasons for [avoiding a place](../crates/sim/src/errand.rs). Clearing one may leave another. Do not equate similar names, places or dates with proof that two stories refer to the same event. Keep the engine's exact history private. Someone can seek more evidence or simply trust their first source. Update future notices and schedules after a decision changes. Leave completed transfers, elapsed time and other people's memories intact.

For the first human test, ask players who gave them a place, what it cost someone else and what they would do differently tomorrow. A player who can answer those questions has seen the simulation. Record time to first meaningful choice and time spent waiting. Run the bulk tools with scripted player choices once the new rules exist. Count distinct hosts, terms, displaced workers and unresolved debts, grouping together endings that differ only in names or wording.

## What the current town did without a player

On 2026-12-14 one local Windows bulk run covered seeds 1–128, 44 × 44 tiles, 16 residents, seven days, four workers. Each seed had a complete log check and a decision replay. The offline batch check also passed. The run starts on calendar day 60 at 06:00. Each column counts worlds where the event had occurred **before 20:00** on the given day, including the initial six hours before player arrival. These are cumulative observations, not probabilities for future play.

| Worlds out of 128 | Day 1 | Day 3 | Day 5 | Day 7 |
|---|---:|---:|---:|---:|
| Board request for the boar | 128 | 128 | 128 | 128 |
| Published vacancy due to an absence, matching `Hands wanted at` | 0 | 57 | 76 | 84 |
| At least one loss of stores due to an unworked field | 6 | 45 | 54 | 65 |
| A resident agreed to take a request | 0 | 89 | 106 | 113 |
| The boar trouble ended | 0 | 5 | 16 | 24 |
| A request was recognised as done | 0 | 5 | 16 | 23 |

The minimum recorded stock across the full runs was 83. The [low-stock rule](../crates/sim/src/lib.rs) triggers below 60. A shared famine would need different tuning. Missing hands and disputes over credit already happen. The first-day vacancy count excludes offers of help and goods notices. At 06:00 the following morning the cumulative vacancy count was 88.

**Seed 1.** At 18:30 Win Haskley was hurt and avoided the farm. At 06:00 Alta advertised for help. Follow events #299 → #300 → #302 → #303 → #469. On day five Fana resolved the danger and four residents paid. The player would still need somewhere to live.

**Seed 127.** At 17:11 on day seven Gavin Sarnley killed the boar. At 17:21 his report to Gavin Dray lost the animal detail. At 19:51 Orlin posted that Gavin had killed someone. The request was still unsettled at the end of the run. Follow #3089 → #3102 → #3103 → #3138 → #3185 → #3191. The current [loss of detail](../crates/lingua/src/blur.rs) can turn a required beast role into `Someone`. [Threat assessment](../crates/town/src/weigh.rs) then treats it as a non-beast killing. Preserve the difference between an unidentified animal, an unknown victim and a person. Require a separate sourced act for a deliberate accusation.

### Second reading of the same 128 chronicles

Count each published `Hands wanted at` notice before 20:00 on calendar day 66. Follow the first recorded cause three times from the notice through the avoidance action and intention to the person's source. Across 84 towns there were 156 notices. They trace to 60 direct attacks on the worker, 3 witnessed events, 52 spoken accounts and 41 board entries. Of the 93 reports by speech or board, 51 explicitly date the incident before calendar day 60. These count publications, which can repeat an absence. They measure neither unique jobs nor falsehoods. The final morning after the proposed ending is excluded.

**Seed 1, two versions of one hunt.** On day six at 08:40 Alta told Kana that Fana had killed someone. Kana left the farm. At 12:45 Wiric passed on a board account naming the boar. The second account produced no action. Alta still advertised for a replacement at 06:00 on day seven. Trace #2343 and #2158 separately. Both lines of transmission lead to #1791. The log shows what reached Kana and what she did. It does not show a conscious choice to reject a correction. The current avoidance rule stores a place and an expiry day.

To reproduce with the same build, use a fresh output directory.

```powershell
rtk proxy cargo build --profile bulk --offline --locked -p app-headless -p app-trace
rtk proxy python -B scripts/bulk.py --exe target/bulk/uknown-headless.exe --out target/bowl-repro --first 1 --count 128 --days 7 --size 44 --people 16 --jobs 4 --logs --records
rtk proxy python -B scripts/bulk.py --check target/bowl-repro
rtk proxy target/bulk/trace.exe why target/bowl-repro/data/seed-1.log '#469'
rtk proxy target/bulk/trace.exe why target/bowl-repro/data/seed-1.log '#2343'
rtk proxy target/bulk/trace.exe why target/bowl-repro/data/seed-1.log '#2158'
rtk proxy target/bulk/trace.exe why target/bowl-repro/data/seed-127.log '#3191'
```

These runs tested the existing town. No player session, winter ending, employment trial, alcohol effect or dragon was simulated.
