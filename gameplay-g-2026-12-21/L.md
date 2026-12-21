# Packet L: Language and proof (the same acts by typed English). Sonnet medium, code only, no builds.

Read first: COMMON.md, CONTRACTS.md (C7), `docs/lingua.md` (the parts on the reader, constructions and the chat; use its index), `docs/chat-english-analysis.md`, the memory rule "organic language": meaning comes from grammar and constructions, never string hacks; mark each fix organic yes/no in the report.
You own: COMMON.md table, L row. You never edit `town/src/{interaction,opportunity,commerce}.rs`, `overmind/**` (S) or `app-game` files other than `game/organic_talk.rs` and `qa_tests/gameplay.rs` (G).
Existing ground (found): the reader has trade pieces already: `lingua/src/english/trade_tests.rs`, `moves/lookup.rs` (`wares`, `lot_bid`, `high_price`, `sleep_tonight`, `route`), `town/src/speech/interpret/exchange.rs`, `phrase::say_trade`, `app-game::shop::trade_words`. Check what they cover before adding anything.

## Wave 1

### L1. Coverage audit of trade and work sentences (measure first)
Files: new `crates/lingua/src/english/tests/gameplay_sentences.rs` (+ one `mod` line), a table file `docs/chat-english-baseline.tsv` is NOT edited; the audit result goes in your report and in the test names.
Do: write the sentences below as a fixed list and, for each, a test that feeds it to the reader the way `trade_tests.rs` does and asserts the intended analysis (the act and the roles: item, count, price, taker). Mark each test that the current reader fails with `#[ignore = "L2"]` after reading the code to judge it (you cannot run it): your report lists, per sentence, "passes / fails / unsure" with the reason.
Trade: "Hi, do you have any spears?", "Can I see them?", "What if I buy two?", "I'll give you eighteen.", "Twenty, and we have a deal." (keeper line), "Fine.", "How much for the bread?", "I'll take three loaves.", "Can you do fifteen?", "I would like to sell this hide.", "Would you trade a knife for the coat?", "Too dear.", "Never mind.".
Work: "Do you have any jobs for me?", "Is anyone looking for help?", "What do you need?", "Three sacks from the mill. I'll pay you twelve coins." (keeper line), "Make it fifteen.", "Deal.", "Where can I find him?", "How much does he pay?", "I heard Edwin needs someone at the mill." (third-party line), "I can do it.", "I will bring the flour before sunset.".
Service: "Can you make me a spear?", "How long will it take?", "Come back tomorrow afternoon." - read-only audit this wave (orders are the next round): classify, do not fix.

### L2. Fill the gaps found in L1 (organic)
Files: `lingua/src/english/**` (constructions, moves, frames), `phrase/src/**` for the replies, with tests beside. Only fix what L1 found failing. Each fix is a construction or frame entry, not a string special-case; no lists of whole sentences. Add the keeper's lines for scenarios 1 and 2 of the review (spontaneous offer; word of a third party who knows no terms: "I heard Edwin needs someone at the mill. You'll have to ask him about pay.") to `phrase` through the existing word tables with deterministic variation by seed.
Tests: remove each `#[ignore]` you cure; add `a_third_party_names_the_issuer_but_not_the_pay`; `a_keeper_who_wants_more_counters_in_one_line`.

## Wave 2

### L3. The bridge: typed line to the shared state (G06, G09)
Files: `crates/app-game/src/game/organic_talk.rs`, `crates/town/src/speech/interpret/*` and `answers/*` as needed.
Do: a typed line that asks for wares sets `conv.trade = true` and `Stage::Wares`; "buy two"/"I'll take three loaves" sets `conv.deal.count`; a price said by the player ("I'll give you eighteen") becomes the offer of the live `Haggle` (G4 holds it in `Conversation`; read G4's field name from the lead) and the keeper's reply is the `Reply` of `Haggle::respond` worded by `phrase::say_trade` (Accept/Counter/Refuse -> acts); "Deal"/"Fine" confirms the current terms, executing through the same path as the window's Buy. For work: "Do you have any jobs for me?" asks the keeper for their open `Opportunity` (from `town::opportunity::listed`, issuer == keeper); the keeper states what, where, the reward; "Make it N" counters through the same rule family as requests (`town::request::weigh_taker`/terms: reuse, no new rule); "Deal" accepts via `opportunity::can_accept` and the existing path. A third party asked "Is anyone looking for help?" names issuers whose opportunity the third party knows (existing claims/hearsay API) and never gives terms they do not know.
Tests (in town/speech tests or `app-game` unit tests): `typed_wares_and_menu_wares_reach_the_same_stage`; `typed_price_moves_the_same_haggle_as_the_window`; `deal_confirms_terms_once`; `a_job_question_gets_the_keepers_open_opportunity`; `a_third_party_gives_a_lead_without_terms`; `a_wrong_item_is_asked_again_not_guessed`.

### L4. Integration tests (G25 subset for this wave)
Files: new `crates/app-game/src/qa_tests/gameplay.rs` + one `mod gameplay;` line in `qa_tests.rs`.
Do: for seeds 1 and 7 (as `qa_tests` does): `the_same_purchase_by_window_and_by_sentence_ends_in_the_same_holdings` (compare `soc.goods` and the purse after both); `a_haggled_sale_by_sentence_and_by_buttons_agree_on_the_price_ceiling` (same floor reached); `a_job_taken_by_sentence_shows_on_the_board_as_taken_by_the_player`; `a_job_taken_by_the_menu_is_answered_by_a_sentence_asking_about_it`; `an_opportunity_has_one_id_on_the_board_and_in_talk`; `a_distrusted_player_is_refused_by_both_routes_with_the_same_reason`; `no_trade_or_job_act_exists_only_in_the_interface` (a table: each `InteractionKind` that is enabled has a typed form, assert via the L1 list). Probe check strings for the lead are in your report (`probe` skill commands `hover`, `click`, `rclick`, `choose`) - do not run them.
