# REF READY (2026-12-20)

Measurement binaries of `SHA_ref` = `39e1cff` (clean `git archive` export, no local changes, no goldens re-recorded):

- headless: `F:\Build\uknown-lingua\audit-v2\ref\release\uknown-headless.exe`, sha256 `0a05dc6cece669b47f00b49f2a85284f0152fd6d2ee895c259e0e64dc054483f`
- game client with the dev probe: `F:\Build\uknown-lingua\audit-v2\ref\release\uknown.exe`, sha256 `e0f91db9e7dcdf2390a068e0ca68850779f02598af5b5ac29fda62280bd30a4e` (built with `--features probe`; the shipped game has no probe)
- both are release builds (`opt-level z`, fat LTO, `panic abort`).

The debug smoke binary gives byte-identical output on `lanes\S3\sessions\digest-eq.chat` (stdout sha256 prefix `9d0ce01bdd00ce92`), so drivers tested on it carry over. Real runs use the release files above and the records name the binary sha256.

Test status of this SHA (observation, not a repair): `manifest\p0-results.md` (3429 passed, 8 failed). The historical reference `e9795c0` headless binary will follow in `F:\Build\uknown-lingua\audit-v2\ref-e9795c0\release\` (message follows).

Held-out set: still NOT locked. S2b is adding `expected_roles`; S4 locks after it. Nobody runs a held-out sentence before `manifest\heldout-lock.json` exists.

Criteria: `manifest\criteria.json`, sha256 `6b647f07e1426233051753eb70e4f717c536d692e4aaa681c1ec838572eff31f`. Lanes S1-S3 may now read it.

Order of work now: run your decisive cases once per profile and seed (1, 2, 3), save logs and records per COMMON.md §5 and PHASE2-GO.md, keep first attempts, report per node (at most 150 words). `CARGO_BUILD_JOBS=2` still applies to anything you build; running the release binaries needs no build.

## Historical reference (added 10:50)

`e9795c0` headless, release: `F:\Build\uknown-lingua\audit-v2\ref-e9795c0\release\uknown-headless.exe`, sha256 `a2241e58a4e6796ea758c8459c2273afd285da2ae5a37dce47c3fd4bd3f2aed4` (source: `F:\ukaudit\ref-e9795c0`, a `git archive` export). Use it only where a packet asks for a before/after against the historical state (S3 paired campaign baseline, S2 legacy share trend); label every such result `e9795c0`.
