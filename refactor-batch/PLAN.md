# Plan: refactor_batch, 72 zadania, 5 × Sonnet medium, tylko `main`

## Context
Zewnętrzny przegląd (`refactor_batch\`, zrobiony na eksporcie `concat(3).zip`) podaje 72 zadania w 6 falach. Każde ma potwierdzić albo obalić usterkę, naprawić ją z testem regresji, a w falach 4–5 dzielić duże moduły (do 600 linii) i dodać rejestry obsługiwane z CLI. Co już ustalono: HEAD to `0625264`, a wszystkie 23 wejścia W00 są w Git. Decyzje właściciela:
- Testy uruchamiamy na bieżąco.
- Zakres obejmuje wszystkie 72 ID.
- Usunięcia `golden\`, `CONCEPTS\` i `concat.*` zatwierdzamy i wypychamy, a goldeny zostaną nagrane od nowa.
- Pracujemy tylko na `main`, bez worktree.
- Lider koordynuje, recenzuje, commituje i wypycha.

Cel: macierz statusów (FIXED, VERIFIED, ALREADY_FIXED, NOT_REPRODUCED, BLOCKED, WAITING_FOR_WAVE) dla wszystkich 72 ID. Każdy status ma dowód.

## Zespół
- **K (lider, Opus):** pisze karty, przydziela pliki, recenzuje każdy diff, uruchamia `gate.ps1 -Fast` przed commitem i `-Full` na końcu fali, nagrywa goldeny (`UPDATE_GOLDEN=1`, raz na falę), commituje, wypycha, aktualizuje dokumenty (FOUNDATION §4, briefy, LOG.md).
- **5 workerów Sonnet medium.** Każdy ma stały pas, czyli rozłączny zbiór plików na cały przebieg:

| Pas | Zakres plików (jedyny właściciel) | Zadania |
|---|---|---|
| **P1 Narzędzia** | `scripts\*`, `.gitattributes`, `crates/app-headless/src/dialogs/mod.rs`, `crates/golden/`, `crates/lingua-bench/` | T01→T02, T03→T04→T07, T05, A02, A11 (plan + `compare-gate`), A12, A09 (`concat.py`) |
| **P2 Mowa i odpowiedź** | `crates/town/src/{speech.rs,speech/*,turns.rs,delivery.rs,reply.rs,answers/*,pin_said.rs,pin_heard.rs,admit.rs,motive.rs,scheduler.rs,state.rs,lib.rs,memory.rs,intent.rs,features.rs,profile.rs,minds.rs,snapshot.rs,timeline.rs}` | D01→D02→D03, D04, S07, S06, S09, A10, D05→D06→D07→D08→D09, S08, A01 (część town), A03, A04 (część town), A07, A08; po stronie town: L01 (`interpret.rs`), H03 (`observe.rs`) |
| **P3 Świat i gospodarka** | `crates/{worldgraph,world,genesis}/`, `world/`, `crates/town/src/{ledger.rs,living.rs,chain.rs,hear.rs,concepts*.rs}`, `crates/{overmind,know,sim,mind,kernel}/`, `crates/lingua/src/mcl/codes.rs` (tylko W01) | W02→W03→S01, W01→W04→S02, W05, W07→W08→S05, S03→S04, S10, W06, A04 (część mind i overmind), A05 (`know`), A06 |
| **P4 Headless i diagnostyka** | `crates/app-headless/` (bez `dialogs/mod.rs`), `crates/{app-trace,chronicle}/`, `tools/talk-tui/` | H01, H02, H05→H06, H03 (część diagnostyczna), H04, H07, T06, H08; po stronie headless: U01 i D06 (`save.rs`) |
| **P5 Język, platforma, UI** | `crates/lingua/` (bez `mcl/codes.rs` w czasie W01), `crates/{grammar,phrase,talk,voice}/`, `crates/{platform,platform-win32,app-game,pane,present,audio,art}/` | L01→L02→L03→L06, L04 (po W01), L05, L07, L08, U01 (część app-game), U02, U03→U04→U05, U06→U07, U08, U09, A01 (część lingua, app-game i pane), A05 (`phrase`, `talk`, `voice`) |

Zadanie, które przecina pasy (L01, H03, U01, A01, A04, A05, D06, S04), K dzieli na podkarty według właściciela pliku. Kolejność podkart wyznacza pole `after`, a interfejs między nimi ustala K w karcie.

## Zasady bezpieczeństwa na wspólnym `main`
1. **Worker nie wykonuje żadnych operacji git, które coś zmieniają:** add, commit, stash, reset, restore, checkout, rebase i push są zakazane. Może tylko czytać (`status`, `diff`, `log`). Commituje wyłącznie K.
2. **Pisze tylko w plikach swojego pasa.** Plik spoza pasa (np. nowy `mod` w cudzym `lib.rs`, `Cargo.toml`, `Cargo.lock`) zgłasza K w raporcie i go nie zmienia. `Cargo.lock` i `Cargo.toml` zmienia wyłącznie K.
3. **K commituje po ścieżkach:** `git add -- <lista plików karty>`, nigdy `-A` ani `.`. Przed commitem: `git diff --cached --stat` musi zawierać tylko pliki karty. Jedna karta to jeden commit. Prefiks w tytule odróżnia rodzaj zmiany: `fix:`, `test:`, `refactor:` (wymóg przeglądu).
4. **Osobne targety na F:**. Każdy pas ma `CARGO_TARGET_DIR=F:\Build\uknown-lingua\lane-P<n>`, a `TEMP` i `TMP` w `F:\Build\uknown-lingua\tmp\P<n>`. K używa `F:\Build\uknown-lingua\lead`. Pas uruchamia `cargo test -p <swój crate>`. Jeśli kompilacja padnie na pliku innego pasa, to nie jest jego błąd: zapisuje to, czeka i ponawia, a cudzego pliku nie poprawia.
5. **Lokalnie wyłączam z Git** (`.git/info/exclude`) katalogi `refactor_batch/` i `Test/`, zgodnie z wymogiem zestawu „poza repozytorium”. Nie przenoszę ich.
6. **Goldeny** nagrywa tylko K, raz na falę, przy czystym drzewie (wszyscy workerzy stoją). Każdy osobny commit `test: re-record goldens` zawiera listę zmienionych plików i uzasadnienie różnic.
7. **Push** wykonuje K po każdej zamkniętej fali, po `gate.ps1 -Full`, poleceniem `gh auth switch -u ppotepa` → push → `gh auth switch -u clickbytes`.

## Przebieg
**Krok 0 (sam K).**
- Commit usunięć `golden\`, `CONCEPTS\` i `concat.*` (osobny commit `chore:`).
- Wpisy w exclude.
- Odczyt stanu dokumentów: `AGENTS.md`, `FOUNDATION.md:7–55` i §4, `masterplan.md:1203–1212`, `LOG.md:5–7`.
- W00: build `--workspace` na czystym targecie, `UPDATE_GOLDEN=1 cargo test --workspace` (nowa baza goldenów), potem zwykłe `cargo test`, testy Pythona i `proof/reproduce.py`.
- Wynik zapisuję w `E:\uknown-lingua-evidence\refactor-batch\W00\`.
- Commit nowych goldenów i push. Ten SHA staje się `UK_BASE`.

**Fale 1–5.** W każdej fali K wydaje karty wszystkim pasom naraz (5 agentów równolegle, w tle). Karta powstaje z `tasks\<ID>.md` i zawiera:
- pliki do zapisu,
- najpierw test, który może obalić hipotezę; ma być czerwony przed naprawą,
- warunek odbioru,
- polecenia testów.

Po każdym raporcie (do 150 słów, format z `START.md`) K:
1. Czyta diff i odrzuca pliki spoza pasa.
2. Sprawdza, czy test regresji faktycznie był czerwony przed naprawą (jeśli trzeba, odwracając zmianę lokalnie w głowie lub w kopii pliku poza repo).
3. Uruchamia `gate.ps1 -Fast` dla zmienionych crate'ów.
4. Commituje i od razu wydaje temu pasowi następną kartę, jeśli jej `after` jest spełnione.

Zadania czekające na inny pas dostają WAITING_FOR_WAVE, a pas bierze następną niezależną kartę.

**Zamknięcie fali:**
- `gate.ps1 -Full` oraz, w falach 1 i 4, `validate-refactor.ps1`.
- Przed i po cięciach rdzenia (fale 4–5): `same_run.ps1 -Old/-New -Days 2 -Sequential -ExactState`. Dla `refactor:` wymagana jest równoważność.
- Aktualizacja LOG.md, briefów i FOUNDATION §4, potem push.

**Fala 4 (cięcia 600 linii).** Jedno cięcie na plik naraz. `speech.rs` i `reply.rs` (P2) dzielę na sekwencyjne karty D05 do D09. A11 dostaje tylko pliki już wolne.

**Fala 5.** A07 i A08 dopiero po wykazaniu zgodności rejestrów. A09 i A12 na końcu.

## Pliki koordynacji (poza repo)
`E:\uknown-lingua-evidence\refactor-batch\`:
- `PLAN.md` (ten plan),
- `lanes.tsv` (pas → pliki),
- `matrix.tsv` (ID, status, commit, dowód),
- `cards\<ID>.md`,
- `logs\<ID>\` (pełne logi testów i kody wyjścia).

## Weryfikacja
- **Dla każdej karty:** test regresji czerwony przed naprawą i zielony po niej, `cargo test -p` z dodatnią liczbą wybranych testów, `gate.ps1 -Fast`.
- **Dla każdej fali:** `gate.ps1 -Full -Target F:\Build\uknown-lingua\lead`, rozmiar wydania zgłoszony w raporcie (cel ok. 500 KB); dla T03 i T04 dodatkowo `-Evidence parallel.tsv`.
- **Na koniec:** `validate-refactor.ps1`, `same_run.ps1` między `UK_BASE` a HEAD, kompletna `matrix.tsv` z 72 wierszami, każdy z dowodem.
- **Raport dla Ciebie po każdej fali:** statusy, commity, ile procent zostało.
