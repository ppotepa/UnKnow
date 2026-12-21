## Agent A: Haiku xhigh: sweep (krok 1)

Plik zadania: `EV\finish-agents\A.md`. Własność: tylko `VAL\*` i kopie w `VAL\attempts\`. Nie edytuje kodu.

**A1. Poczekaj na bieżący krok.** `Get-Process -Id 8740` (cargo test app-headless). Dopóki żyje, nie startuj niczego (drugi `finish.ps1` zdublowałby krok). Po zakończeniu sprawdź ostatnią linię `VAL\test-app-headless.log`.
**A2. Wznów.** Komenda (z `REPO`, bez `-Only`):
`pwsh -NoProfile -File E:\Git\uknown-lingua\scripts\finish.ps1 -Target I:\UnKnow-Lingua\target-80b1c73 -Evidence I:\UnKnow-Lingua\validation-0dd2057`
Idzie od pierwszego kroku nie-ok: `test-app-headless`, potem `test-app-game`, `test-app-trace`, `test-art`, `test-audio`, `test-chronicle`, `test-genesis`, `test-golden`, `test-lingua-bench`, `test-pane`, `test-phrase`, `test-platform`, `test-platform-win32`, `test-present`, `test-talk`, `test-voice`, `doc-tests`, `lingua-bench-check`, `release-headless`, `release-game`, `release-sizes`. Kody wyjścia: 0 komplet, 1 krok padł (ponowne wywołanie bez argumentów wznawia), 3 niekompletne.
**A3. Awaria kroku.** Skopiuj padnięty log do `VAL\attempts\<krok>-<HHmmss>.log`, wypisz pierwszą linię błędu (plik:linia, komunikat) i liczbę nieudanych testów; NIE naprawiaj, zatrzymaj się i zgłoś leadowi (naprawa należy do D przez lead). Test padający na goldenie: zgłoś stary i nowy wiersz, nie aktualizuj.
**A4. Wynik.** Tabela: krok, exit, sekundy, `test result` (passed/failed/ignored) per crate, rozmiary i SHA-256 `release\uknown-headless.exe` oraz `release\uknown.exe` (krok `release-sizes`), porównanie z celem ~500 KB paczki.
**A5. Ostrzeżenia dla D.** Z `VAL\test-app-headless.log` i `VAL\test-lingua.log` wypisz wszystkie `warning:` z plikiem:linią (znane: `lingua/src/english/frame.rs:453 node_of`, `recall.rs:1131 read`, `frame.rs:1238` unused doc comment; town: `answers/place.rs:24`, `people.rs:24`, `time.rs:23`, `common.rs:18`, `treasury.rs:13`, `reply.rs:11`, `methods/mod.rs:23`, `answers/ways.rs:36`). Zapisz do `VAL\warnings.txt`.
**A6 (po G1, na wiadomość leada).** Re-sweep różnicowy: lead poda nowy HEAD, nowy `-Evidence` (np. `I:\UnKnow-Lingua\validation-<head>`, pusty) i listę crate'ów dotkniętych. Uruchom `finish.ps1 -Target TGT -Evidence <nowy> -From check-workspace` dla pełnego workspace'u lub `-Only test-<crate>` dla dotkniętych, potem `release-headless`, `release-game`, `release-sizes`. Raport jak A4.

**Kryterium końca A1–A5:** wszystkie kroki build `ok` na jednym drzewie, albo udokumentowana pierwsza awaria. **Nie zgłaszaj `post check-talk: ok` z `-List`**: to kolizja nazw z `cargo check -p talk`, nie scenariusze.
