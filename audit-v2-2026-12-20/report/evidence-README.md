# Evidence README (audit v2, 2026-12-20)

Root: `E:\uknown-lingua-evidence\audit-v2-2026-12-20\`. Rules: `COMMON.md`; packets: `PHASE2-GO.md`, `S1.md`…`S4.md`; reference binaries: `REF-READY.md`. The repository under audit is `E:\Git\uknown-lingua` (SHA_ref `39e1cff`); no lane edited it.

## Directory layout

| Path | Contents |
|---|---|
| `kit\` | the audit kit, byte-exact (`kit.sha256`) |
| `manifest\` | `manifest-static.json` (static facts, build hashes), `criteria.json` (fixed criteria, hashed), `heldout-lock*.json`, `p0-results.md` |
| `lanes\S1..S4\` | one folder per lane: `results\*.jsonl` (records), `observations-raw\`, `observations-*\` and `logs\` (traces), `scripts\` (drivers, runners), `copies\` (patches), `ext\` (extension logs), reports as `*.md` |
| `report\` | lead's outputs: this README, `evidence-manifest.tsv`, `broken-links.tsv`, `tools\make_manifest.py` |

Kinds used in `report\evidence-manifest.tsv`: `results` (record files, with the record count), `trace` (observation output of a run), `log` (build, test or client log), `script` (drivers, runners, tools), `patch` (kept copy patches), `doc`, `kit`, `manifest`, `human-study`, `binary` (files over 50 MB and the build binaries of REF-READY.md), `data` (tables and campaign outputs), `backup` (`.bak` of a file a lane repaired, and removed-line files). `lead` in the `lane` column marks files outside `lanes\`.

## From a record to its evidence

1. Pick a line of `lanes\<lane>\results\<file>.jsonl`. Its fields: `id` (case), `profile`, `seed`, `binary` (sha256 of the binary that ran; for cargo tests, of the test executable), `status` (PASS / FAIL / PARTIAL / UNVERIFIED), `cause` (engine, data-gap, kit-stale, no-observable, harness), `reason`, `trace`, `sha256`, `provenance`, `critical_errors`.
2. `trace` is relative to the lane folder (for example `observations-raw/T08/full-s1.log`). It is resolved as `lanes\<lane>\<trace>`, and if that is missing, as `<root>\<trace>`.
3. `sha256` is the SHA-256 of that trace file. Recompute it with `certutil -hashfile <file> SHA256` or `python -I -c "import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())" <file>`, and compare it with `report\evidence-manifest.tsv` (column `sha256`).
4. `binary` is compared with the build list in `report\evidence-manifest.tsv` (kind `binary`), which states whether it matches `REF-READY.md` and `manifest-static.json`.

`report\broken-links.tsv` lists every record whose trace is missing (`trace-missing`), empty, has no trace field (`no-trace-field`), or whose `sha256` does not match the trace (`sha256-mismatch`). Re-generate it with `report\tools\make_manifest.py`.

## What is missing on purpose

- The copies `F:\ukaudit\S1`, `…\S2`, `…\S3`, `…\S4` (and `F:\ukaudit\pristine`) are not in this tree. They are removed at the end of the audit. Their changes survive as patches in `lanes\<lane>\copies\` and each lane's `copies\INDEX.md`.
- Compiled outputs are on `F:\Build\uknown-lingua\audit-v2\…`, not here. Only the hashes are recorded in the manifest.
- Excluded from the manifest by rule: `report\evidence-manifest.*` itself.

## How to re-run a case

Binaries (release, SHA_ref `39e1cff`; see `REF-READY.md`):

- headless: `F:\Build\uknown-lingua\audit-v2\ref\release\uknown-headless.exe` (sha256 `0a05dc6c…4483f`)
- historical: `F:\Build\uknown-lingua\audit-v2\ref-e9795c0\release\uknown-headless.exe` (sha256 `a2241e58…3aed4`)
- client with probe: `F:\Build\uknown-lingua\audit-v2\ref\release\uknown.exe` (sha256 `e0f91db9…30a4e`)

Chat lab (one case = one driver file):

```
uknown-headless.exe chat --script <file>.chat
```

The driver starts with `/profile full` (or `dev-talk`) and `/seed N`, then the lines of the case (see `lanes\S1\scripts\drivers\*.chat`). The runners are `lanes\S1\scripts\run_chat_cases.sh`, `run_ada_subst.sh`, `run_quote_cases.sh` and `run_e9795c0.sh` (compare); run them with `bash`, not directly. Their outputs go to `lanes\S1\observations-raw\<case>\<profile>-s<seed>.log`.

Client probe (for meat and queued deeds, T21/M08):

```
uknown.exe --probe-port <N> --no-window --seed <N> --profile <P>
pwsh -NoProfile -File E:\Git\uknown-lingua\scripts\probe.ps1 -Port <N> -File <commands>.txt -TimeoutSec <S>
```

Always end with `quit` and check that no `uknown.exe` remains. Commands are listed in `docs\probe.md` of the repository.

Cargo tests (test profile, one test):

```
set CARGO_TARGET_DIR=F:\Build\uknown-lingua\audit-v2\<lane>\target
set CARGO_BUILD_JOBS=2
cargo test -p town <test_name>
```

Logs of such runs are in `lanes\S1\logs\` (for example `test-town-meat-receipt-1.log`).

## Limits

- Records state their own limits in `reason`. Cases with `kit-stale`, `data-gap` or `no-observable` are not PASS.
- Records of the lab are headless runs; queued deeds are settled only in the client.
- The baseline `e9795c0` is a historical binary and is labelled as such everywhere.
