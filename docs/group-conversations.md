# Group conversations

14 December 2026 · [Foundation](FOUNDATION.md#19-decisions)

```mermaid
flowchart LR
    A[Conversation at a place] --> B[One utterance with a speaker and an addressee]
    B --> C[Hearing and memory for each listener]
    C --> D[Candidates for the next turn]
    D --> B
    B --> E[Chronicle and player transcript]
    A --> F[Join, leave or continue without the player]
```

The first playable case is a public exchange that a third resident can answer. A question about a report can draw a correction from a firsthand witness. The same process can begin between residents and continue when the player walks away. A resident may stay silent or leave. The player may listen, speak to a particular resident or leave. Ordinary talks and deals keep their existing entry points.

The town owns the lifetime of a group conversation. Each utterance has one speaker, one primary addressee and an audience determined at that turn. Participation grants a chance to speak. Hearing depends on reach. Private claims go only to the intended recipient. A turn carries the information available to that speaker, with its source. Several ears on one utterance do not create independent evidence. A missed detail stays unknown.

Resolve a bounded number of turns per scheduled action and order ties by stable person ID. The first implementation caps active membership at six. Resolve later turns on the game clock so people can leave for other commitments. The player chooses at their own pace and committed actions advance game time. The transcript orders only what the player could hear. The town retains enough state to resume and replay, while the chronicle retains the causal chain.

The player's committed turn advances one game minute using the regular timeline. A resident's scheduled reply becomes due after two game minutes. This leaves an opportunity to walk away before the reply. The winter bell can interrupt the advance.

An autonomous start can invite up to three nearby people in addition to the two initiators, leaving a seat for the player. A nearby passerby can still hear a public turn from outside the group.

The game supplies measured distances from the player to residents in the same room or on the same side of the door. Membership alone provides no hearing. A public line by the player can reach a nearby nonmember, just like a resident's line.

An eligible resident can also corroborate a concrete report they witnessed independently. Each resident can contribute the same claim only once in the same conversation. A correction takes priority over agreement. An audience member who learnt the report from another teller cannot use that account as firsthand corroboration.

After two or more turns, a member may bring up one different report about somebody involved in the current account. A correction or independent confirmation keeps priority. The new report must already qualify for ordinary public conversation, and its own evidence is retained.

Acceptance covers a witness correcting a public account, a silent listener retaining a fragment, a private account reaching only its addressee, an absent witness leaving the report unresolved, and a conversation continuing after the player leaves. Replay must match for identical seeds and inputs. The dinner deadline and both demo lengths still work without joining a group. Changes of topic, splitting groups and connecting conversations to jobs or legends can build on these rules.

## Headless reproduction

```powershell
cargo build --locked --offline -p app-headless -p app-trace
target/debug/uknown-headless.exe --seed 127 --size 44 --people 16 --days 7 --group-conversations --log target/groups-127.log --record-run target/groups-127.run
target/debug/trace.exe complete target/groups-127.log
target/debug/uknown-headless.exe --verify-run target/groups-127.run
```

The run envelope records the opt-in rule set. The trace checker reads each start, turn and listener in chronological order. Omit the option to reproduce a town run from before group conversations.

## Code and playback

| Responsibility | Module |
|---|---|
| Membership, turn cap and repeated questions | [talk](../crates/talk/src/lib.rs) |
| Hearing by distance, transfer of accounts and firsthand corrections | [overmind](../crates/overmind/src/group.rs) |
| Conversation scheduling, audience and related topics | [town](../crates/town/src/conversation.rs) |
| Input, transcript and player distance | [game](../crates/app-game/src/group_conversation.rs) |
| Chronicle validation | [trace](../crates/app-trace/src/semantic.rs) |
| Replaying the same simulation rules | [headless](../crates/app-headless/src/verify.rs) |

This Windows script goes to the notice board in seed 122, reads the first entry, joins the group, addresses a resident, retells the entry publicly and leaves.

```powershell
target/release/uknown.exe --group-conversations --seed 122 --warp 70 --at board --keys 'Z,Z,Z,X,Z,Down,Z,Down,Z,Down,Z,Z,Z,Z,X' --log target/board-group.log --shot target/board-group.bmp
target/release/trace.exe complete target/board-group.log
```

For the same passage in private, replace the final `Z,X` with `Down,Z,X`.

The Windows walkthrough launcher feeds only the board reading and conversation opening keys before the first frame. The group menu then waits for input. This keeps the short-lived conversation available while the player reads the screen.

## Boundaries of this build

- The town can keep one active group per place and side of the door. Splitting a conversation into several threads at one table needs independent group selection and more precise indoor acoustics.
- A group turn can share a held claim, correct it, corroborate it or bring up a related claim. The job and legend examples still use their own existing interactions. The group model does not generate offers or retell private tales.
- Closed groups can still be examined in the chronicle. The player panel displays heard lines from the current group. Saving open groups across sessions will require game save support.

## Boundaries of this build

- The town can keep one active group per place and side of the door. Splitting a conversation into several threads at one table needs independent group selection and more precise indoor acoustics.
- A group turn can share a held claim, correct it, corroborate it or bring up a related claim. The job and legend examples still use their own existing interactions. The group model does not generate offers or retell private tales.
- Closed groups can still be examined in the chronicle. The player panel displays heard lines from the current group. Saving open groups across sessions will require game save support.
