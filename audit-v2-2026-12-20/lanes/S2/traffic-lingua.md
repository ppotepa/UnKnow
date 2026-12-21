# Traffic-weighted Lingua measures from the S3 campaign (ref, 39e1cff)

Source: `lanes/S3/campaign/run-ref-39e1cff/<session>/frames.jsonl` (read only), manifest `lanes/S3/campaign/manifest.json`. Script: `lanes/S2/tools/traffic_from_campaign.py` (stdlib, `python -I`). Raw summary: `lanes/S2/traffic-campaign-ref.json`. Log: `lanes/S2/logs/S2a-traffic-3.log`.

Sessions: 1000 in manifest, 1000 with frames, 0 missing, 0 unreadable. Manifest lines 9386; recorded player turns 9251 (gap 135 lines not recorded; not analysed).

Reply classes are keyword rules on the `say` rows (`I see.` exact; asked back = ends with `?` or starts with a clarification; refusal = starts with `I won't`/`No,`/`Go away`/`Not`; silence = no `say` row; otherwise answered). Reader label = the `reader:` row of the `/why` record that follows the player line; missing = `unobserved`.

## Per scenario group

| group (manifest) | turns | legacy | legacy share | unobserved | answered | asked back | I see. | refusal | silence |
|---|---|---|---|---|---|---|---|---|---|
| adaptive | 400 | 316 | 0.79 | 0 | 220 | 129 | 29 | 19 | 3 |
| core | 4030 | 3630 | 0.9007 | 0 | 2730 | 695 | 96 | 354 | 155 |
| group | 800 | 700 | 0.875 | 60 | 277 | 317 | 85 | 60 | 61 |
| language | 1209 | 1122 | 0.928 | 0 | 752 | 286 | 47 | 91 | 33 |
| long | 2000 | 1364 | 0.682 | 560 | 520 | 512 | 80 | 105 | 783 |
| noise | 609 | 538 | 0.8834 | 0 | 395 | 111 | 12 | 66 | 25 |
| repeat | 203 | 178 | 0.8768 | 0 | 133 | 36 | 4 | 22 | 8 |

## Traffic-weighted over all recorded player turns

| measure | count / denominator 9251 | share |
|---|---|---|
| reply class: I see. | 353 | 0.0382 |
| reply class: answered | 5027 | 0.5434 |
| reply class: asked back | 2086 | 0.2255 |
| reply class: refusal | 717 | 0.0775 |
| reply class: silence | 1068 | 0.1154 |
| reader label: composition | 21 | 0.0023 |
| reader label: legacy | 7848 | 0.8483 |
| reader label: turn | 762 | 0.0824 |
| reader label: unobserved | 620 | 0.067 |
| legacy share (all turns) | 7848 / 9251 | 0.8483 |
| reader label unavailable (`unobserved`) | 620 / 9251 | 0.067 |

## Against report/traffic-weights.json (S4)

- The file classifies 5492/9386 lines (0.5851) as unclassified by keyword. Its categories: Care 0.023369, Exchange 0.165383, Handling 0.11171, Movement 0.048536, Owing 0.089625, Perception 0.083975, Production 0.102209, Speech 0.334617, Transfer 0.040575. `Conflict` has no entry (weight 0).
- Conflict keywords (steal, fight, attack, quarrel, threat, hit, kill, argue, rob, hurt) occur in 0 of 9386 manifest lines. So the zero matches this campaign; it is a missing scenario in the campaign, not a measured zero of the game's traffic.
- The campaign outputs carry no traffic category per turn, so the category weights cannot be checked from them. The unclassified share (58.5%) can neither be confirmed nor replaced from these outputs.
- Reader labels are present in every session: a weighted legacy share can be given for the campaign's own traffic (above). It is a share of the campaign mix, not of the real player population.

## Not checked
- The replay-e9795c0 folder (partial, still being written) and the e9795c0 comparison.
- Whether the campaign mix matches the expected player traffic: that weight is not in any file read here.
- The `unobserved` turns (long group, 560) were not examined: they are likely lines with no `/why` probe, not a reader outcome.
