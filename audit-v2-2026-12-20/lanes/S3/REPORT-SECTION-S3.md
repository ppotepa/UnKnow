# Sekcja S3: umysł NPC, Overmind, dialog, kampania (stan: 39e1cff, 2026-12-20)

Wszystkie liczby pochodzą z rekordów lub logów w nawiasach (ścieżki względem `lanes/S3/`). Pochodzenie: *reproduced*, o ile nie zaznaczono inaczej. Kody przyczyn wg `criteria.json` (engine, data-gap, kit-stale, no-observable, harness). To techniczny przegląd agenta, nie badanie z ludźmi.

## 1. Przypadki dialogowe (A3)
- 117 rekordów: 19 przypadków kit × 2 profile (`full`, `dev-talk`) × 3 ziarna (1 2 3) = 114, plus 3 rekordy scenariuszy repozytorium (W17-repo, W18a-repo, W18b-repo) [results/A3.jsonl; results/RECONCILIATION.md].
- Status: PASS 7, PARTIAL 33, FAIL 63, UNVERIFIED 14. FAIL: data-gap 40, engine 23. W mianowniku „oceniono” (PASS+FAIL) 70: PASS 7 z 70 (10%). Wszystkie 7 PASS to profil `full`: B13 (3), W18b (3) i W18b-repo (1); każdy ma `critical_errors: 0` po odczycie śladu.
- Co działa: B13 (pytanie „Do you want to buy something?” czytane jako AskIf(Wants…), odpowiedź bez deklaracji zapasu); W18b: „Go away, I'm sleeping.” raz na noc.
- Co nie działa: „Five bags.” → „Do you mean a gloves?” (W10c, W10d, T11 w `full`; dokładnie mutacja „Gloves” z criteria); „midnight”, „next week”, „end of the game year” nieznane (T12a/c/d, data-gap); linia „Can you bake six loaves before noon?” w ogóle nie jest czytana (W12b, data-gap); w scenariuszu repozytorium w17 odpowiedź na „What about that?” dotyczy jabłek (W17-repo, FAIL/engine) [runs/A3-repo/replies.txt].
- Nieobserwowalne: węzły Repair (B12/T03 w `full`: PARTIAL), Resume (W17: PARTIAL), Unresolved (W10d w `dev-talk`: PARTIAL), AskAbility; T12b zapisuje obietnicę z `due_day=61`, ale wygaśnięcie nie jest widoczne (PARTIAL).
- Nie ustawiono sceny (UNVERIFIED/harness): W10b-kit i T10 (NPC nigdy nie zadaje pytania), W12b na ziarnie 3 (brak kucharza w mieście).
- Nie sprawdzone: T19 (izolacja wiedzy właściciel/świadek/obcy) – linia nie jest rozumiana (FAIL/data-gap), więc izolacji nie zmierzono.

## 2. Uzgodnienie z S4
S4 niezależnie ocenił 30 z 114 rekordów: zgodność statusu 15/30, statusu i przyczyny 10/30 [lanes/S4/review/S3-A3.md]. Przyjąłem: W10b-kit i T10 → UNVERIFIED/harness; W18b `dev-talk` → PARTIAL (FAIL/no-observable niedozwolone); cytat w W10d `dev-talk` poprawiony ze śladu; nieznane słowo → data-gap (tam, gdzie ostatni werdykt to „broken: unexpected word”); T12b → PARTIAL; W18a `dev-talk` obniżony do PARTIAL (brak dowodu snu). Zmian: 47 rekordów [RECONCILIATION.md]. **Nie zgadzam się** z S4 w: W10b-repo (zostaje FAIL/engine: własny scenariusz repozytorium oznacza „wrong decision MCL”, bo NPC nie pyta o produkt [runs/A3-repo/replies.txt]); W12b (FAIL/data-gap wg `expected_cause_if_unmet` w criteria, S4: UNVERIFIED/kit-stale); B12/T03/W17 `full` (PARTIAL/no-observable, S4: UNVERIFIED/kit-stale); W10c/T11 `dev-talk` (ślad pokazuje „bags: N” i werdykt „unread”, nie brak leksemu: FAIL/engine, S4: data-gap).

## 3. Klient a headless
3 sesje klienta (release `uknown.exe`, ziarna 1–3, profil domyślny) [runs/client/client-full-s{1,2,3}.json]: klient startuje w dniu 61 o 12:00 i widzi 9–14 osób; wypowiedź idzie `to=open` (bez adresata), odpowiada ktoś z pobliża (ziarno 1: „I don't have bread.”), na ziarnie 2 nie widziano odpowiedzi w 30 s; lab headless startuje w dniu 60 o 06:00 z nazwaną obsadą. Profil klienta nie jest drukowany; że to `full`, wynika z dokumentacji, nie zostało sprawdzone. Porównanie zgrubne, jedna próba na ziarno.

## 4. Umysł NPC (A5)
- `--will rules` vs `net` (headless, 5 dni, `full`): hash stanu różny na 3 z 3 ziaren; decyzje, w których sieć różni się od reguł: 487/8764, 85/8064, 557/7587; na ziarnie 1 różnią się wszystkie 5 rodzajów (speech_motive, topic, recipient, floor, inhibit) [runs/A5/headless/will-*-s*.json]. To spełnia literę G6 (≥3 sytuacje), ale w jednym środowisku (przebieg headless), nie w laboratorium rozmów.
- `--will compare` daje inny hash niż `rules` na 3 z 3 ziaren (przyczyny nie zbadano). `--learn off` vs bandit: inny hash 3 z 3.
- Pary w laboratorium (3 ziarna, kontrola 45/45 + 9/9 identyczna) [runs/A5/seed*, runs/A5b/seed*]: maska modułu Social, zamiana cechy honesty, głód 10 vs 90 – brak różnicy w odpowiedzi; zaufany vs znany kłamca – różni się tylko zapisana relacja (liczby ustawione łatką), odpowiedź ta sama; sen (02:30 vs 14:00) – zmienia odpowiedź (kontrola dodatnia). Dwóch informatorów i szept vs mowa: UNVERIFIED/no-observable (drugi informator odrzucony przez `/knows`; żadna komenda nie pokazuje, kto usłyszał; `/mem`, `/memory`, `/who` identyczne). Izolacja wiedzy nie zmierzona.
- Przywrócenie po zapisie: `--save-at` + `--resume` daje ten sam końcowy hash co przebieg ciągły, 2 z 2 ziaren [runs/A5/save].
- Pary lab używały kopii S3 (profil bulk, łatki S3-001…004, hash równy ref na `digest-eq.chat`: 9d0ce01bdd00ce92 w obu) [copies/INDEX.md].

## 5. Overmind (A5)
Typed line → lider: 0 potwierdzonych sytuacji z 2 wymaganych. Kod nie ma krawędzi między czatem a `Chain` [design/LEADER-EDGE.md]. Wiadomość o braku chleba (B) i fałszywa (D): brak różnicy w widoku lidera na 3 z 3 ziaren. Spadek zapasów do 0 (kanał realny): lider widzi Food 0 i wystawia zadanie, 3 z 3. Ukryty niedobór (jeden głodny, pełne zapasy): niewidoczny, 3 z 3. Wstrzyknięty `Report` (F, oznaczony jako injected) jest wchłaniany, a następnego ranka zastępowany powiadomieniem o zapasach. Odbiór zadania, dostawa i późniejsza odpowiedź „What happened?” nie zostały zbadane.

## 6. Kampania i długie sesje (A6)
- Manifest: 1000 sesji, 9251 tur gracza (średnio 9,25; max 20) = 37% literalnego 1000×25 [campaign/composition.txt]. Nie rozciągano.
- ref 39e1cff: 1000/1000 ukończonych, 0 przerwanych, 0 błędów, 30 min 30 s, 1 proces; słyszalna odpowiedź 8183/9251 tur, brak odpowiedzi celu 1068/9251; powtórki 25/25 identyczne [campaign/run-ref-39e1cff; logs/F1-1.log]. e9795c0 (powtórka tych samych wejść): 1000/1000, 14 sesji różni się od ref (986 identycznych) [campaign/analysis-e9795c0-vs-ref]. Macierz 384 komórek: 372 (96%) przechodzi, 12 ślepych, identyczna na obu binariach [runs/matrix].
- Sesje §12.5 (jeden przebieg, ziarno 1, etykieta buildu widoczna): trzy spotkania (23 tury) i trzy sesje po 50 tur; każda ocena 0/1/2: utrzymanie tematu 0 w 4 z 4 sesji („Back to your story.” → „What?”), kontakt ze światem 0–1, reszta 1; 0 zastosowanych czynów w 4 z 4 [results/A6-sessions.jsonl; results/A6-scores.md]. Nie policzono: zmyślonych faktów, zaimków, liczby tur do naprawy; ziarna 2–3 nie uruchomiono.

## 7. Czego nie sprawdzono
Zdarzenia 12.5 „powrót bez rzeczownika” tylko jedna próba; T19 i izolacja wiedzy; lokalna zgodność klient–headless poza 3 sesjami; mechanizm `compare`.
