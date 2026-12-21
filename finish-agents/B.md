## Agent B: Sonnet xhigh: kontrole runtime (krok 2)

Plik zadania: `EV\finish-agents\B.md`. Własność: `VAL\post\` (nowy katalog na każde uruchomienie), `EV\inventory\R3-review.md` (tylko dopisywanie sekcji "Runtime"), `EV\contracts\acceptance-readings.md` (kolumna status). Kodu nie edytuje.

**B-static (od razu, równolegle z A):**
1. W01–W18: definicje w `EV\brief.md:491-508` (kolumny: scenariusz, oczekiwanie); scenariusze lab-owe w `REPO\docs\dialogs\exchange-controls.txt` (385 linii; `scenario w01..w14, w17, w18a/b, x01..x15`; nagłówek `suite exchange-controls`, stan: `hunger/mood/knows/wait/coins/believe/place`, `silence`). W15 i W16 NIE mają scenariusza ani testu (Grep `w15|w16` w `crates\` = pusto): oznacz je "no runtime route; assigned to D" (D pisze testy w `crates\town\tests`). Opis luk: `EV\inventory\P12-states.md`.
2. Zbuduj tabelę `VAL\post\W-matrix.tsv`: W-id, scenariusz(e), komenda, oczekiwanie z brief, wynik (puste), dowód.
3. R3 pozycje 3, 6, 7, 9 mają propozycje kontroli w `EV\inventory\R3-review.md` sekcja "Completion of R3 at 68f7f91" (linie ok. 126-175: pozycje [High] turns.rs:792–819; plan/turn.rs:225–233; [Medium] turns.rs:877–893, 231–248, attach.rs:198–214, interpret.rs:993–1004, how.rs:147–175/132–141, after.rs:83–106, claims.rs:52–71, quarrels.rs:39–59/113–118, news.rs:341–347, recall.rs:659–679, reply.rs:1461–1464, withdraw.rs:85–95 itd.). Dla każdej z 3 [High] i 18 [Medium] napisz w `W-matrix.tsv` (osobny arkusz `R3-checks.tsv`) jedną linię `wejście dla chat lab → oczekiwany wynik`, korzystając z gotowych "Inputs" w tekście R3 (są tam przykłady, np. "If you pay me, I'll buy grain at the market", "Tell me about the axe", "How can I get bread?"). Nic nie wymyślaj poza tym tekstem; brak przykładu = "needs input from D".
4. P31d: 30 wierszy `EV\contracts\acceptance-readings.md` (tabela z kolumnami `# | line | as the code stands | should be | status`; stan: 4 same, 1 differs, 25 not followed). Dla "not followed" i "differs" przygotuj linię wejścia do `/parse` (read-only diagnostyka lab) i oczekiwany wynik z kolumny "should be".
5. `probe-session.txt`: `VAL\probe-session.txt` z poleceń z `docs\probe.md` (protokół) dla ziarna 1, analogia rozmowy w gospodzie z `I:\UnKnow-Lingua\native-exchange.chat` (482 B, przeczytaj go i przepisz na komendy probe; format komend: jedna na linię, `#` komentarz, patrz nagłówek `scripts\probe.ps1`).

**B-heavy (po A, w slocie; `CAND` musi istnieć):** każde jako osobne polecenie, nowy katalog wyjścia (`--out` nie może istnieć):
- `pwsh -NoProfile -File scripts\slot.ps1 TGT python -B scripts\check-talk.py --engine CAND --out VAL\post\ct-fixed`
- to samo z `--complex --out VAL\post\ct-complex`
- to samo z `--suite exchange --out VAL\post\ct-exchange` (pokrywa W01–W14, W17, W18a/b, x01–x15)
- `pwsh -NoProfile -File scripts\slot.ps1 TGT pwsh -NoProfile -File scripts\probe.ps1 -Start -NoWindow -Target TGT\probe -GameArgs "--profile full --seed 1" -File VAL\probe-session.txt -Stop` (próba natywna; gra budowana z funkcją probe do `TGT\probe`; zatrzymaj tylko własną instancję)
- Kontrole z `R3-checks.tsv` i `/parse` z P31d przez ten sam lab: `CAND chat --script <plik>` (komenda w `crates\app-headless\src\chatlab\command.rs`; `/families` na linii 268 do przełączania trybów).
- Czytaj `replies.txt` w kontekście (reguła check-talk: mechaniczny pass nie wystarcza).
**Wynik:** `W-matrix.tsv` z kolumną wyniku i dowodem (fragment replies), `R3-checks.tsv` z wynikiem, aktualizacja kolumny status w `acceptance-readings.md` (same/differs/confirmed-defect z plik:linia), lista defektów dla D (id, wejście, wynik, oczekiwanie). Raport ≤150 słów.
**B-powtórka (po G1, na wiadomość leada):** tylko scenariusze i kontrole dotykane przez naprawy (lead poda listę), nowe katalogi `--out`.

**Kryterium:** każdy W01–W18 i każdy z 30 wierszy ma status zmierzony albo jawne "no runtime route".
