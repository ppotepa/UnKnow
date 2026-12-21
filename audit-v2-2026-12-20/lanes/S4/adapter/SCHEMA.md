# Raw-trace schema the adapter reads (S4). The base is S2a's `s2_run.py` JSON; S1, S3 and S2b conform to it or are listed in GAPS.md.

**One raw file per kit case id, per profile and seed, in one run directory per (build, profile, seed).** The adapter is run once per run directory (a duplicate id inside one run is refused).

```
{
 "id": "<driver's id>", "kit": "<kit case id: S01.. B13.. T01.. exactly as in kit/cases.json>",   # the ONLY source of the observation id
 "profile": "full|dev-talk|...", "seed": 1, "label_engine_sha256": "<sha256 of the engine binary>",
 "exit_status": 0, "alignment_errors": [], "transcript": "<file>", "transcript_sha256": "<sha256 of the transcript>",
 "turns": [ {                                   # one entry per PLAYER line, in order; the case's observed line is the LAST turn
    "turn": 1, "input": "<line said>", "digest_before": "<the /digest line before the turn>",   # NEW, see GAPS G1
    "replies": [{"who": "Wina", "text": "..."}],
    "why": { "<every /why key as printed>": "<value>" },      # chosen, reader, turn_graph, turns, deeds, change, counterpart, obligations, ...
    "why_duplicate_keys": ["<keys printed twice>"],
    "parse": { "chart": {"construction":..,"verdict":..,"message":..}, "turn_lines": [...] } } ]
}
```
Rules: a key that is missing, empty or the literal `unobserved` is unobserved (the adapter then omits the field and writes the reason to the NA sidecar). A duplicated key is treated as unobserved. Nothing is defaulted.

## Projections (one per structure type; no switch on a case id; `expect` is never read)
| structure | raw source | kit fields produced |
|---|---|---|
| utterance reading | `why.chosen` (MCL text) of the last turn, read with `tools/mclread.py`; `why.turns` | `meaning`, `buyer`, `seller`, `victim`, `theme`, `price_specified`, `search_inferred`, `knowledge_inferred`, `inherited_bread`, `moves_covered` |
| deed trace | `why.deeds` over all turns (`<outcome> <kind> ...`, ` \| `-joined) | `material` (count of applied sell/gift/lend), `binding_offer`, `applied` |
| visitor ledger delta | `why.change` (`coins +n`, `owned|held <kind> +n`) summed over turns | `inventory_change`, `buyer_coins_delta`, `goods_delta`, `owner_change`, `holder_change`, `completed_payment`, `completed_transfer` |
| counterpart delta | `why.counterpart` (`resident|workplace coins +n`) | `recipient_account` (`Person` = resident, `Place` = workplace, `None`) |
| receipt counters | `why.obligations` (`loan +n`, `promise +n`) | `new_duties` (loans and promises added) |

## Kit notation produced for `meaning` (fixed conventions; they are the adapter's, not the engine's)
`Act(Body)` unless the act is Assert or Report (bare body). Body: `Concept(agent, theme, Role=value ...)` with roles in the order agent, theme, then the others in file order and capitalised (`Source=`, `Recipient=`, `Amount=` ...). Wrappers: `Past(...)` for `t:past`, `Future(...)` for `t:fut`, `Not(...)` for `neg`. Operators: `Name(arg,...)` with `If.open` printed `If`. Entities: speaker `P`, addressee `N`, `D Thing` and unknown `Indefinite`, `D X` `X`, `K X` `X`, `name:k` the k-th name, `Nu 3c` `3coin`, unread span `Unread`. Where the kit's string cannot be written in these terms (Contrast, Try, Loan, Exchange, Quote, Repair, Resume, Hypothetical ...), the produced string will differ and the case is judged against `allowed_alternatives` in `manifest/criteria.json`, or is data-gap or kit-stale. The adapter never rewrites a produced string to match the kit.

## Output
`observations.json`: list of flat objects `{id, trace, <fields>}` (extra fields are harmless to `kit/check.py`; missing ones become "missing observation" errors, which is the intended reading of NA). `na.json`: `{id: {field: reason}}`. With `--envelopes`, `traces/<id>.json` = `{id, build, profile, steps[{input,before,after,decision,evidence,verdict}]}` as `kit/evidence.py` requires (evidence.py:33-45); every `verdict` is `UNVERIFIED` until the results writer judges the step.

## Not produced (no raw field at HEAD): accusation, verified_theft, present_bid, reason, feasible, reservations, oven, episodes, bound_role, occupation, commercial_reply, unique_shop, shared_reference, private_leak, invented_conversion, derived_from_sale_stock, flour, wood
Of these `unique_shop`, `shared_reference`, `commercial_reply`, `occupation` have relation-oracle or text evidence in the exchange fixture (they would be judged by `# mcl` directives, not by the adapter); the rest are `MISSING` in `criteria.json`.

## Amendment (T24 finding)
For a line with several moves, `why.chosen` holds only the LAST move (the `Buy` of "Do you sell bread? Do you buy flour?"; the first is in `earlier` and in `why.turns`). The adapter therefore reads `why.turns` (moves separated by ` // `) when it has two or more moves and writes `meaning` as `Seq(move1,move2,...)`; with one move it reads `chosen`. The kit's own joins (`And`, `Contrast`, `Group`) are not produced.
