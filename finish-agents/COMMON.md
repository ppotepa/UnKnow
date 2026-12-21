## Zasady wspólne (jeden plik, agenci czytają go raz)

Lead tworzy po zatwierdzeniu `E:\uknown-lingua-evidence\finish-agents\COMMON.md` z treścią poniżej (zamiast powtarzać ją w czterech promptach). Każdy prompt agenta = 1 zdanie "Przeczytaj COMMON.md i E:\uknown-lingua-evidence\finish-agents\<X>.md, wykonaj".

Stałe ścieżki (aliasy używane w całym planie):
- `REPO` = `E:\Git\uknown-lingua` (gałąź `lingua-graph`, HEAD `0dd2057`)
- `EV` = `E:\uknown-lingua-evidence`
- `TGT` = `I:\UnKnow-Lingua\target-80b1c73` (CARGO_TARGET_DIR sweepa)
- `VAL` = `I:\UnKnow-Lingua\validation-0dd2057` (logi kroków; log kończy się linią `=== finish step X exit N S s`)
- `CAND` = `TGT\release\uknown-headless.exe`
- `BASE_EXE` = `I:\UnKnow-Lingua\baseline-target-2b3624b\release\uknown-headless.exe` (3 981 312 B, SHA-256 `97ce4caee9efb1166b2235b03ca99b95593709ce059673716867daae832ad586`, zbudowane z `2b3624b`)
- `MAN` = `D:\uknown-validation-logs\discourse-manifest-v1.json` (SHA-256 `283a327ca3085044fdaaa8319355d58b1db04d2a6af570d50cc849742aa32890`, równy `EV\manifest-v1.json` z `EV\SEALS.txt`)
- `REPLAY` = `D:\uknown-validation-logs\discourse-candidate-full-v1` (1003 wpisy = 1000 sesji + `run.json`, `results.jsonl`, `summary.json`; dostarcza ścieżki adaptacyjne, nie zastępuje nowego przebiegu bazy)
- Slot: każde ciężkie polecenie jako `pwsh -NoProfile -File E:\Git\uknown-lingua\scripts\slot.ps1 <TARGET> <program args>`; mutex `Local\uknown-build-slot` serializuje; slot ustawia `CARGO_BUILD_JOBS=4`, 4 wątki testów, 70% CPU. Odpal w tle (`run_in_background`) i czekaj na powiadomienie; nie odpytuj pętlą.

Reguły (zastępują `EV\packets\RULES.md` w częściach o budowaniu: "zakaz kompilacji" już nie obowiązuje, bo nastał koniec):
1. Jedno ciężkie polecenie naraz, tylko przez slot. Cztery zadania kompilacji, cztery wątki testów.
2. RTK jest włączony hookiem; nic nie robisz ręcznie. Nie rób `git push`, `--force`, `cargo fmt`, `git stash/reset/rebase`, nie ustawiaj `UPDATE_GOLDEN` (slot odrzuca). Goldeny nagrywa tylko lead.
3. Nie dotykaj `D:\Git\uknown`, `E:\Git\uknown-lingua-wt\baseline`, `EV\holdout-v1.json` (zapieczętowany, nie czytaj), procesów `cargo run -p app-game` (PID 31792) i `uknown.exe` (PID 36384).
4. Brak indeksu CodeGraph w tym checkoucie: używaj Grep/Glob/Read z zawężonym zakresem (nie indeksuj).
5. Pierwszy nieudany log zachowaj (kopia do `<katalog>\attempts\`), dopiero potem napraw i wznów. Archiwa nigdy nie są nadpisywane; ponowny przebieg = nowy katalog.
6. Raportuj uczciwie: co uruchomiono, na czym, ile razy, czego nie sprawdzono. Raport ≤150 słów po angielsku (kod/dokumenty) lub po polsku do leada; bez pytań zwrotnych; nazwa gałęzi i commit, pliki, odstępstwa, wyniki z liczbami, co zostało.
7. Błąd w pakiecie: zrób właściwą rzecz i nazwij odstępstwo. Zmiana publicznego interfejsu: nie zmieniaj, zgłoś minimalną zmianę.
8. `repo-check.ps1` NIE ISTNIEJE w repo (sprawdzone Glob; jest tylko `scripts\hooks\pre-commit`, które blokuje znaczniki konfliktów). Zamiast niego przed każdym commitem: `git diff --check` oraz `scripts\gate.ps1 -Fast` (przez slot) dla zmienionych crate'ów. Commity z linią `Co-Authored-By: Claude Sonnet 5.5 <noreply@anthropic.com>` (Haiku: `Claude Haiku 5.5`).

(Uwaga fazowa: lead uruchamia Cie tylko do konca fazy statycznej/przygotowawczej swojego kroku. Fazy oznaczone 'po A', 'po G1', 'po B' zlecone zostana pozniej przez SendMessage; nie startuj ich sam.)
