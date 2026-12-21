# S2 run1 (built and tested; no source edits needed)
Logs: logs/S2-check.log, S2-test.log, S2-wg.log, S2-bench.log
- `cargo check -p lingua -p worldgraph --all-targets`: clean, 0 errors (once).
- `cargo test -p lingua`: 720 passed, 0 failed, 42 ignored (+1 doc/other binary passed). present_lexicon_is_covered and Steal tests green.
- `cargo test -p worldgraph --no-fail-fast`: lib 1 ok; golden 8 passed / 4 failed; packs 24 passed. Loader accepts owe/pay/lend.
- `cargo run --release -p lingua-bench -- --check`: exit 0.
All 4 reds are golden/ stale expectations from intended world changes (not recorded).

## Golden moves (old golden -> new actual)
counts: frames 37 -> 40 (pay/lend/owe now own frames) : same/expected. nodes 1101, acts 138 unchanged.
frames.tsv (5 rows; bake and steal unchanged):
- pay: giver/receiver=boar/deer/stag, theme=coin -> payer, payee=people, coin=coin; QA "need a coin" / "Nothing changes hands just from doing that." BETTER (roles), QA text for "get" slightly odd.
- lend: giver=moneylender, receiver=animals -> lender=moneylender borrower=people coin; BETTER.
- borrow: -> lender=people borrower=debtor coin; "you receive a coin". BETTER.
- owe: -> debtor=people coin=coin (one role; QA "Nothing much. Just your hands."). BETTER roles, QA same.
- rob: theme gem/jewel/gold -> hammer/anvil/tongs. WORSE (precious filter lost for rob; arbitrary tools).
describe.tsv (4 lines): coin L1/L2 lose redundant "coins" ("used for paying and buying"): BETTER. moneylender L1 'a greedy person who lends coins' -> 'a greedy person' (WORSE, loses lends); L2 -> 'someone who gives loans and wants more back' (SAME).
likeness (33 lines): moneylender~merchant 437->508, peddler top now moneylender (SAME/ok); feed_animals/plough etc. +-5 (SAME); pay~owe 1000->246, pay~borrow 580->153, pay~lend 448->153 (BETTER: no longer identical frames); but run_inn top=pay (was tell_story), serve_drinks top=feed_animals (was pay) : WORSE/odd, pay-related likeness now mostly noise.
Not checked: python checker tests (H1), other crates.
