## Dodatek H. Odtworzenie (skrypty i polecenia)

Wszystkie ścieżki wyjścia na `F:`; w każdym poleceniu `TEMP`/`TMP` na `F:`. Źródło: czysty eksport `git archive 39e1cff` do `F:\ukaudit\pristine` (nie edytować).

```powershell
# P0: obserwacja stanu zastanego (bez naprawy)
$env:CARGO_TARGET_DIR = "F:\Build\uknown-lingua\audit-v2\p0"
$env:TEMP = $env:TMP = "F:\Build\uknown-lingua\audit-v2\tmp"
cargo check --workspace --all-targets                  # exit 0, 25 s
cargo test  --workspace --no-fail-fast                 # exit 101: 3429 passed, 8 failed, 67 ignored
# logi: F:\Build\uknown-lingua\audit-v2\logs\p0-check-1.log, p0-test-1.log
```

```powershell
# Binarki pomiarowe i ich hashe (porównanie z manifest\manifest-static.json)
Get-FileHash F:\Build\uknown-lingua\audit-v2\ref\release\uknown-headless.exe        # 0a05dc6c...483f
Get-FileHash F:\Build\uknown-lingua\audit-v2\ref\release\uknown.exe                 # e0f91db9...a4e (z --features probe)
Get-FileHash F:\Build\uknown-lingua\audit-v2\ref-e9795c0\release\uknown-headless.exe # a2241e58...aed4
```

```bash
# Laboratorium czatu: jeden skrypt, jedna rozmowa (ziarno i profil w pliku .chat lub opcjach lanes\S2\tools\s2_run.py)
B=F:/Build/uknown-lingua/audit-v2/ref/release/uknown-headless.exe
$B chat --script lanes/S3/sessions/digest-eq.chat          # stdout sha256 prefiks 9d0ce01bdd00ce92

# Zbiór odłożony (odmawia, jeśli brak manifest\heldout-lock.json lub zła suma inputs.tsv)
python -I lanes/S2/heldout/run_heldout.py --heldout ...      # zob. lanes/S2/heldout/README.md, sekcja Driver
python -I lanes/S2/tools/score_heldout.py ...                # score-v1 (v2 wycofane = v1)

# Przypadki kitu: kitrun + adapter (S4)
python -I lanes/S4/tools/kitrun.py ...                      # zob. lanes/S4/A1-REPORT.md
python -I lanes/S4/tools/s2_judge.py ...                    # ocena grafu relacjami MCL

# Intake i bramki
python -I lanes/S4/tools/intake.py lanes/S1/results/A3.jsonl lanes/S2/results/*.jsonl lanes/S3/results/*.jsonl lanes/S4/results/*.jsonl
python -I lanes/S4/tools/gates.py ...                       # filtr binarki 0a05dc6c + counts_for_ref
python -I lanes/S4/tools/gate_table_final.py                # => report/gate-table.md
python -I report/tools/make_manifest.py                      # => report/evidence-manifest.tsv, broken-links.tsv
```

```bash
# Najkrótsza reprodukcja najpoważniejszego błędu (krawędź czat -> lider); kopia S3 z łatką copies/S3-001-inject-chainwatch.patch
B=F:/Build/uknown-lingua/audit-v2/S3/target-bulk/bulk/uknown-headless.exe
cd lanes/S3
$B chat --script sessions/rigs/seed1/OB-message-a.chat   # bez wpisanej linii
$B chat --script sessions/rigs/seed1/OB-message-b.chat   # "There is no bread in the town. Tell the leader."  => widok lidera identyczny
$B chat --script sessions/ov/OV-path-pos-s1.chat         # /inject lower 9999 => zadanie Food
$B chat --script sessions/ov/OV-path-neg-s1.chat         # zapas nietknięty    => brak zadania Food
```

Wszystkie polecenia powyżej są z logów linii; dokładne opcje i zmienne środowiskowe są w `COMMON.md`, `PHASE2-GO.md` i w nagłówkach plików `.chat`/`README.md` każdej linii. Raw logi: `E:\uknown-lingua-evidence\audit-v2-2026-12-20\lanes\*\` z hashami w `report\evidence-manifest.tsv`; `report\broken-links.tsv` wymienia rekordy, których ślad nie istnieje (stan po ostatnim uruchomieniu manifestu).
