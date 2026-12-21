# Poprawki po audycie v2 — plan dla 6 agentów Haiku (medium)

Źródło: `E:\uknown-lingua-evidence\audit-v2-2026-12-20\report\AUDIT-REPORT.md` (stan `39e1cff`, TECHNICAL FAIL, wszystkie 9 bramek FAIL).
Data: 2026-12-20. Lider (Opus) koordynuje, pisze interfejsy, sprawdza, scala i commituje. Workerzy: 6 × Haiku medium.

## 1. Rozpisanie audytu: co z czego wynika

Każda bramka ma przyczyny różnej natury. Nie wszystkie da się naprawić małym pakietem. Dzielę je na trzy grupy.

| Bramka | Przyczyna z audytu | Rodzaj | Gdzie w planie |
|---|---|---|---|
| G2 Działanie | 8 czerwonych testów: 3× „took” (testy nie nadążają za decyzją 296), 1× utrata kwoty (D-01), `pin_said`, 3× nieaktualne golden worldgraph | usterka + higiena | **H1** + lider (przenagranie goldenów) |
| G7 Overmind | brak krawędzi czat→lider (D-05); zadanie lidera bez towaru, zapas zostaje 0 (D-04) | usterka + brak mechanizmu | **H2** (towar, D-04; mapa drogi dla D-05), D-05 w fali 2 |
| G3 Proceduralność | długie zdania ucinane po cichu (D-03); 23,2% na zbiorze odłożonym (zły akt, czas, cisza, dopytanie) | usterka + duża luka | **H3** (limity), reszta w fali 2 (dochodzenie) |
| G5/G4 Metadane, rozszerzalność | alias konfliktowy przyjęty po cichu (D-06); profesja, przepis, sens zależny od obiektu, przyimek: tylko kod | usterka + architektura | **H4** (diagnostyka), reszta w fali 2 |
| G1 Wiarygodność pomiaru | literówka dyrektywy pomijana (D-13); trailer `\| names` psuje wyrocznię (D-14); nienazwana negacja i czas przechodzą (57 z 66 mutacji) | narzędzia egzaminu | **H5** |
| G8/G6 Skutki, mózgi | pomiary niemożliwe: `chosen` pokazuje jeden ruch (D-12), brak klucza obcięcia, brak widoku „kto usłyszał”, brak ustawienia kłopotu z dzikiem | obserwowalność laboratorium | **H6** |
| G9 Migracja | stara droga czyta 72,6% sond i 84,8% tur | architektura | fala 2 (przegląd osiągalności) |
| HUMAN | brak ludzi | poza kodem | decyzja właściciela |

**Przeklasyfikowanie po rozpisaniu (zmiana względem raportu):** D-02 (panika przy drugim sensie lematu) nie jest usterką gotowej gry. `families.txt` jest wkompilowany (`include_str!`), a test `the_file_is_read_and_the_base_is_sound` łapie duplikat przed wydaniem. Prawdziwa luka to brak sensu zależnego od typu obiektu (ext3), więc trafia do fali 2 jako mechanizm, nie jako naprawa.

## 2. Graf pracy

```mermaid
graph TD
  G0[G0 właściciel: zgoda na plan i zielone światło na buildy] --> P0
  P0[P0 lider: dokumenty najpierw - FOUNDATION 297, overmind.md, lingua.md; kopie F:\ukfix\H1..H6]
  P0 --> H1[H1 town news: kwota i testy 296]
  P0 --> H2[H2 town chain: towar w zleceniu + mapa D-05]
  P0 --> H3[H3 lingua: jawny limit długości]
  P0 --> H4[H4 worldgraph: alias i zestaw diagnostyk]
  P0 --> H5[H5 scripts: egzamin check-talk]
  P0 --> H6[H6 chatlab: klucze why i komendy]
  H1 --> R[R lider: przegląd łatek, kolejność scalenia]
  H2 --> R
  H3 --> R
  H4 --> R
  H5 --> R
  H6 --> R
  R --> M[M lider: scalenie na main, pełna bramka, przenagranie goldenów raz, commit]
  M --> A[A lider + 2 workerów: ponowny pomiar audytem]
  A --> W2[fala 2: mechanizmy - osobne pakiety po dokumentach]
```

Wszystkie sześć pakietów biegnie równolegle. Żaden nie zależy od innego, bo każdy ma własne pliki.

## 3. Zasady wspólne (bez worktree)

- **Bez git worktree.** Każdy worker dostaje zwykłą kopię `git archive` stanu `main` w `F:\ukfix\Hn` (lider przygotowuje). Pracuje tylko w swoich plikach. Oddaje łatkę `diff -ru` do `E:\uknown-lingua-evidence\fix-2026-12-20\Hn\Hn.patch` i raport ≤150 słów. Nie commituje, nie dotyka `E:\Git\uknown-lingua`.
- **Build** w `F:\Build\uknown-lingua\fix\Hn`, `CARGO_BUILD_JOBS=2`, `TEMP`/`TMP` na `F:`. Sześć buildów naraz to 12 wątków, czyli limit maszyny.
- **Testy:** `cargo test -p <crate>` i `cargo clippy -p <crate> --tests` dla swojego crate'a. Pełną bramkę robi lider po scaleniu.
- **Goldeny i hashe:** worker ich nie przenagrywa. Podaje, które się ruszyły, ze starą i nową linią i oceną lepiej/tak samo/gorzej. Gorzej = popraw przed oddaniem.
- **Zbioru odłożonego nie wolno czytać** (`audit-v2-2026-12-20\lanes\S2\heldout\`). Zostaje do ponownego pomiaru G3. Poprawka dostrojona do jego zdań nie byłaby uogólnieniem.
- **Reguły projektu:** deterministyczny rdzeń (bez float, bez iteracji po HashMap, bez zegara, wątków, plików), brak zewnętrznych crate'ów, angielski w kodzie, brak `cargo fmt`, CodeGraph przez MCP najpierw, RTK dla powłoki.

## 4. Pakiety fali 1

| Id | Cel | Pliki (wyłączna własność) | Zamyka | Hashe |
|---|---|---|---|---|
| H1 | opowiedziana kradzież niesie kwotę; 3 testy zgodne z decyzją 296 | `crates/town/src/answers/news.rs` | D-01, 4 z 8 czerwonych testów | `pin_said` (2 linie) |
| H2 | zlecenie lidera z odczytu sklepu niesie towar; mapa drogi czat→lider | `crates/town/src/chain.rs` (+ nota) | D-04; przygotowuje D-05 | przebiegi z `--leader` |
| H3 | zdanie ponad limit nie jest czytane częściowo, tylko jawnie odrzucane | `crates/lingua/src/english/graph/mod.rs`, plik wejścia czytnika (nazwie go worker), nowy test | D-03 | korpusy z długimi liniami |
| H4 | alias konfliktowy w pakiecie danych odrzucony z linią; zestaw D1–D6 jako test | `crates/worldgraph/src/source.rs`, `crates/worldgraph/tests/diagnostics.rs` (nowy) | D-06, G5 diagnostyka | brak, o ile pakiet core nie ma takich par |
| H5 | egzamin: nieznana dyrektywa = błąd; trailer `\| names` czytany; lint negacji i czasu (raport) | `scripts/check-talk.py`, `scripts/test_check_talk.py` | D-13, D-14, część G1 | brak |
| H6 | laboratorium: `chosen` każdego ruchu, klucz obcięcia, widok „kto usłyszał”, komenda kłopotu z dzikiem (jeśli API miasta jest publiczne) | `crates/app-headless/src/chatlab/*` | D-12, G12, warunki pomiaru G6/G8 | brak (tylko wyjście laboratorium) |

Pakiety są w `H1.md` … `H6.md` obok tego pliku.

## 5. Kroki lidera

1. **P0 (przed startem workerów):** decyzja 297 w `docs/FOUNDATION.md` §4 (fala poprawek po audycie, kopie zamiast worktree, zakaz czytania zbioru odłożonego). Opis mechanizmów najpierw: w `docs/lingua.md` zachowanie zdania ponad limit (H3); w `docs/overmind.md` towar zlecenia z odczytu sklepu (H2). Wiersze H1–H6 w `docs/packets.tsv` i krótka sekcja 10 w `docs/masterplan.md`. Kopie `F:\ukfix\H1..H6`.
2. **R:** przegląd każdej łatki (diff + testy z raportu). Usterki odsyłam workerowi, drobne poprawiam sam.
3. **M:** kolejność scalenia: H4, H3, H1, H2, H6, H5. Potem `cargo test --workspace`, przenagranie goldenów raz (`UPDATE_GOLDEN=1`) z odczytem każdej różnicy. Złote pliki worldgraph z `ee736a9` i `pin_said` dostają nowe wartości tylko, jeśli różnica jest zamierzona. Commit z wpisem w `LOG.md`.
4. **A (ponowny pomiar):** narzędziami audytu z `audit-v2-2026-12-20` (bez zmian w nich): pełne testy (cel: 0 czerwonych), M04/T20/B01–B06, pary OB i OV-path (oczekiwane: towar dociera, `carried > 0`), limity S2a, kit przez adapter S4, zestaw exchange. Tabela bramek od nowa. G3 na zablokowanym zbiorze tylko raz, na końcu fali 2.

## 6. Fala 2 (po fali 1; najpierw dokumenty, potem pakiety)

Te punkty wymagają opisu mechanizmu przed kodem (reguła 2 projektu). Pakiety napiszę, gdy dokument będzie gotowy:

1. **Krawędź czat→lider (D-05, G7):** co z usłyszanego zgłoszenia niedoboru trafia do obrazu lidera i z jaką wagą. Wejście: mapa od H2.
2. **Profesja z danych (ext2):** lista `TRADES` (`world/src/social.rs:45-48`) z pakietu danych.
3. **Przepisy z danych (ext5, ext6):** zamknięty enum `Recipe` (`town/src/ledger.rs`) i `recipe_of` w odpowiedziach. To największa zmiana.
4. **Sens zależny od typu obiektu (ext3, dawne D-02):** `sense cut view … when theme=cloth`.
5. **Przyłączenie przyimka z tabeli rodzin (ext4, D-09):** gałąź `_ => c.place = arg` w `analyze.rs:810` ma pytać `families().role_of`.
6. **Klasy porażek G3:** dochodzenie na sumach z audytu (zły akt 126, brak odpowiedzi 97, czas 63, dopytanie 60), bez czytania zdań zbioru odłożonego.
7. **Drobne odpowiedzi:** „Nice to meet you.” (D-07), „I see.” po zanegowanej kradzieży (D-08), hipoteza „Would you…” (M02).
8. **Egzamin G1:** jawna negacja i czas w fixture, po raporcie lintu z H5.
9. **G9:** przegląd osiągalności starej drogi i jej zablokowanie w kopii.

## 7. Czego ten plan nie naprawi

Fala 1 nie podniesie G3 (23,2%) ani G9 (stara droga) w istotny sposób. Zamyka usterki, czerwone testy i narzędzia pomiaru, żeby fala 2 była mierzalna. Część ludzka (HUMAN) wymaga Twojej decyzji o badaniu.

## 8. Do Twojej decyzji przed startem (G0)

1. Zgoda na ten podział (6 × Haiku, kopie w `F:\ukfix`, bez worktree).
2. **Zielone światło na buildy i testy workerów w ich kopiach.** Pamiętam, że bez niego nie kompiluję.
3. Czy lider ma commitować dokumenty P0 i scalone poprawki na `main` (bez pusha, push tylko na Twoje słowo).
