# Organic speech — contracts

Packet C0 of [the plan](organic-speech-implementation.md). The shared vocabulary every packet builds on. Types named here are the target; a packet that adds one puts it where this table says and keeps the semantics. Change this file before changing a contract.

## 1. The switch

- `town::organic::SpeechMode { Old (default), Organic }` — `Life::set_speech_mode`, `Life::speech_mode`. Hashed only when `Organic` (tag `0x0A`), so `Old` keeps every golden hash.
- Headless: `--speech old|organic`, recorded in saves and run records as the line `speech=organic` (absent means old). Game: `--speech old|organic` (read with the research options).
- Every organic behaviour checks the mode; in `Old` none of it runs.

## 2. Identities and time

| Type | Where | Meaning |
|---|---|---|
| `SpeechId(u64)` | `town::organic` | one emitted utterance; bubble, transcript, journal and probe carry it; assigned in emission order from a counter in `Chat` |
| `PredictionId(u64)` | `mind` (O06) | one prediction issued by one decision |
| `DecisionId(u64)` | `town::minds` (exists as decision records) | one scored choice |
| `GameTime` | `kernel` | logical time; no wall clock anywhere in core |

Emission time: an utterance is emitted atomically at its start; delivery is decided at the same logical instant from the speaker's position and the topology at that instant; its duration only affects turn-taking. Speech emitted at T is perceived at T.

## 3. Speech records (O02)

```text
SpeechIntent   (private to the speaker; never delivered)
  speaker, target: Open | Person(id) | Group(conv) | Self_, motive, act, content (a meaning),
  disclosure, confidence, urgency, volume, source_refs, decision
SpeechEmission (domain record; one per SpeechId)
  id, speaker, target, at, place (tile + room), surface (bounded text), volume, duration
HeardSpeech    (one per listener who perceived anything)
  speech, listener, at, perceived_speaker (Known(id) | Seen(description) | Unseen),
  perceived_address (ToMe | ToOther(perceived) | Open | Unknown),
  perceived_surface (text with lost words as "..."), clarity: Unit, tone (observable only)
```

- A listener gets `HeardSpeech` only. `SpeechIntent`, the `content` meaning and audit tags never reach it.
- Lost words become an explicit gap (`...`), never a substituted word.
- The player's own line appears to the player as sent; everyone else's as perceived.

## 4. Delivery (O02)

`clarity = clamp(volume_strength - distance_loss - wall_loss - noise + sensitivity, 0, ONE)`, fixed point.

- Starting reach (open tiles): whisper 1–2, say 3–6, call 7–12; monotonic in distance; a closed door or wall subtracts; another room behind an open door is reachable with loss.
- Hearing a signal (clarity > 0) and recognising words are separate: word loss is drawn per word with `kernel::rng` keyed by `(seed, SpeechId, listener, word index)`.
- Attention can lower what is interpreted, never let a blocked listener hear.

## 5. Knowledge (O01)

- A belief carries the time of the observed event, the time it was observed or received, its source chain (bounded) and its root witnesses (auditor-side). Two retellings of one root are not independent.
- Semantic mode of a meaning: `Fact`, `Not`, `Maybe`, `Wants`, `Asks`, `AsksIf` (existing `lingua::Frame` modes) plus, if needed, `Opinion`, `Offer`, `Promise`, `Figurative`. Only `Fact`/`Not`/`Maybe` assertions update factual belief.
- Admission (runtime, speaker-side): a plan asserting a fact must be supported by the speaker's own belief view at the claimed time, be a licensed inference with recorded premises, or be an explicit `Deceive` act with a motive.
- Audit (research only, never fed back): independent tags `unsupported_assertion`, `honest_error`, `stale_belief`, `intentional_deception`, `truth_status ∈ {entailed, contradicted, not_checkable, ambiguous}`.

## 6. Decisions (O03, O06)

- A candidate: `{ id, kind, target, evidence, expected_cost, constraints }`; kinds include answer, ask_missing, volunteer, express_need, suggest, negotiate, withhold, greet, wait, keep_working, leave, help, decline. `Wait` (silence) is always present.
- Heads score candidates from a shared per-resident state plus candidate features. Every feature has an entry in the feature registry: name, range, producer, unknown bit, consumer.
- Heads rank; checked operations decide. A head never creates a resource, a belief or a permission.
- Pending speech: `Proposed → Scheduled → Revalidated → Emitted | Cancelled(reason) | Replanned`.

## 7. Learning (O06)

- A prediction resolves as `ObservedSuccess`, `ObservedFailure`, `Censored` (never observed) or `Cancelled`. Only the first two are labels.
- Prequential: score (Brier) before the update.
- One update per outcome id per predictor; replay and resume cannot repeat it.
- Deltas are per resident; shared priors are read-only.

## 8. Events (O02, trace)

`SpeechProposed`, `SpeechScheduled`, `SpeechCancelled`, `SpeechEmitted`, `SpeechDelivery`, `Interpreted`, `Repair`, `BeliefRevised`, `ConversationTurn`, `Join`, `Leave`, `ActionProposed`, `ActionCommitted`, `ActionRejected`, `PredictionIssued`, `PredictionResolved`, `WeightUpdated`, `UtteranceAudit` (research only). The validator checks: one emission per id, one delivery per listener per emission, no transcript line without an emission, causal order of evidence, one update per outcome.

## 9. Views

Bubble, transcript, journal and probe lines are projections of `SpeechEmission` (own lines) and `HeardSpeech` (others). Turning a view on or off changes no domain hash. The research view may show internals and is labelled.
