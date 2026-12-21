# F-C · R5.1 round 8 · HEAD aceeee20 · static, nothing compiled · diff: diffs\F-C.patch
Organic: yes for all (no string matching added; typed anchors/quotes only).

| # | Finding | Status |
|---|---|---|
| 1 | variant_domains Bread -> Wood | done |
| 2 | variant_domains `chosen` counter | done (removed) |
| 3 | Arrival::outstanding unwired | not wired: resume uses floor `take_rest` plans with no PartId; doc comment now says "not called by production" (O03.05 stays unserved) |
| 4 | learning_order_tests F220 | not mine (learning*, F-D) |
| 5 | long_line F221 control | done (unpadded order must draw reply/deed; weaker than `sales>=1`, unknown if the inn sells) |
| 6 | long_line Bound | done (asserts Bound and opens empty) |
| 7 | memory.rs ended string match | not mine (F-D) |
| 8 | partial_path Lend | not changed: production `borrow` asks to come; needs lead confirmation. Lost arm is not re-said |
| 9 | recall_tests dead loop | done |
| 10 | idiolect identities | done (two removed) |
| 11 | weigh F255 | none, per review |
| 12 | basis/features | none, per review |
| 13 | exchange offer survives clarification | done: pure `quote_stands` extracted (no behaviour change); test in interpret/tests.rs. `Anchor::Words` is only set by Act::Clarify, so non-clarification Words does not exist |
| 14 | turn_talk resume risk | lead: run -Full |
| 15 | paid_tests leader | unverifiable statically |
