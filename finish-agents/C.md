## Agent C: Sonnet xhigh: P30/P37 kampanie (krok 3)

Plik zadania: `EV\finish-agents\C.md`. Własność: `I:\UnKnow-Lingua\campaign-<head>\` (nowy katalog; pod nim `base-run`, `paired`, `report`, `blind`). Kodu nie edytuje (skrypty w `scripts\` tylko czyta; zmiana skryptu = zgłoś D/leadowi).

**C-prep (od razu, bez slotu, lekkie):**
1. `Get-FileHash -Algorithm SHA256 MAN` musi dać `283a327c…32890`; sprawdź `REPLAY\run.json` i `REPLAY\results.jsonl` (skrypt `scripts\dialogue-campaign.py:307-317` wymaga ich do `--replay-from`; brak ścieżek adaptacyjnych → ValueError `original adaptive paths unavailable`). Policz sesje w `results.jsonl` (oczekiwane 1000, `error` puste), policz `group == "adaptive"` (id `adaptive-branch-*-s16..s20`).
2. Dry-run ścieżek: `python -B scripts\dialogue-campaign.py run --help`, `python -B scripts\analyze-dialogue-campaign.py --help` (flagi: `--manifest --run --out --compare --blind-count --blind-seed --blind-key --reference-root`). Test jednostkowy skryptów, tylko Python, bez silnika: `python -B -m pytest scripts\test_dialogue_campaign.py scripts\test_compare_runs.py -q` jeśli pytest jest, inaczej pomiń i zapisz.
3. Sprawdź, że `BASE_EXE` istnieje i ma SHA `97ce4caee…ad586`.

**C-baza (w slocie, po B, przed G1):**
`pwsh -NoProfile -File scripts\slot.ps1 I:\UnKnow-Lingua\target-80b1c73 python -B scripts\dialogue-campaign.py run --manifest MAN --engine BASE_EXE --out <CAMP>\base-run --state-digests --replay-from REPLAY`
(wszystkie wejścia adaptacyjne z `REPLAY`; baza i kandydat dostają dokładnie te same). Po końcu: `run.json`, `results.jsonl`, `summary.json` istnieją; rozlicz 1000 sesji (ukończone / błąd / timeout; `--timeout` domyślnie 120 s) i powtórki: z `docs\dialogs\campaign.json` i `summary.json` wypisz, które sesje są powtórkami (25 dokładnych powtórek wg handoffu) i czy digesty powtórek są równe. Przebieg częściowy (exit 2) zachowaj w `attempts` i zgłoś; nie wznawiaj do tego samego `--out`.

**C-kandydat (po G1, w slocie):** to samo polecenie z `--engine <nowy CAND> --out <CAMP>\paired`, `--replay-from <CAMP>\base-run` (runbook `EV\brief.md` §11.3, linie ok. 600-620: paired pyta o to samo co baza). Lead poda ścieżkę nowego binarium i jego SHA.

**C-analiza (lekka, po obu):**
`python -B scripts\analyze-dialogue-campaign.py --manifest MAN --run <CAMP>\base-run --compare <CAMP>\paired --out <CAMP>\report --blind-count 40 --blind-seed 1 --blind-key <CAMP>\blind\key.tsv`
Wyniki: raport fallbacków per rodzina (nowy czytnik / starszy / odmowa / luka; pola śladu, nieznane = "unknown", nigdy 0), pierwsza różnica per sesja (etap heard/read/bound/decided/worded/delivered/state), arkusz ślepy (A/B przetasowane, klucz osobno, rodziny pokryte), `review.tsv`. Zapis: aktywna liczba par, liczba sesji z różnicą stanu (digesty), lista różnic pogrupowana po etapie i rodzinie z id sesji do odtworzenia. Odmów przetwarzania plików z zapisem "sealed" (holdout nietykalny).

**Kryterium:** każda z 1000 sesji rozliczona w obu przebiegach, 25 powtórek zbadanych, raporty istnieją, wszystkie liczby z mianownikami. Uczciwość: ile razy uruchomiono, co nie zostało sprawdzone.
