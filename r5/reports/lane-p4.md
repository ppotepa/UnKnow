# P4 wave 7 · all PATCHED_PENDING_VALIDATION · nothing compiled or run · diff: diffs/P4-wave7.patch

**1 · D-R5-4** · g7_tests.rs, g7_tests/trial.rs. `Spec::new` is `dev-talk` again; `Spec::wide` = `dev-talk+wide-memory`. The 7 tests read both arms: narrow `assert_refused_narrow` (delivered, read Assert, `kept == Refused("concept")`, first loss `claim/refused:concept`, nothing from the visitor held, cause not Told); wide keeps the old assertions. The profile test now demands exactly one admit and the narrow loss `Refused("concept")`.
"concept" is **not a B01B bug**: `Have` is not a narrow verb (`codes::verb_info`), and `hear.rs is_stock` catches only counted stock, so `Gist::of` refuses it. To name it `stock` instead, widen `is_stock` to a Have/Cost Theme with no count, then change the four `"concept"` expectations. Not recommended.

**2 · B01D** · chain/tests/delivery.rs: `refused_wage` asserts no tax entry on the refusing morning; retry test asserts the one wage equals the owed amount.

**3 · B06B** · tasks.rs: a lapsed task (never taken) was worded "could not bring"; now `NotStarted` (+2 tests). Other paths read only the asker's own facts.

**4 · causes** (static): favour, emoji greeting, lapsed "Who asked you?": `engine_impl::repair` returns None when `readings` is empty (the refused hints-only analysis), so no word question; fix: return `UnknownWord`/`ClassWord` from the hints (P1). Grain haggle, of_tests line_4: Refused instead of PassedOn; F-C should clear. cuts x2: not determined; the panic now names the missing moment per seed. pre_steal: golden re-record.
