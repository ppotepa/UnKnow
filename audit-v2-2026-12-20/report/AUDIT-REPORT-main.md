# UnKnow • Audyt v2 • Lingua, Mind i Overmind — raport dla właściciela

**Stan mierzony:** `SHA_ref` = `39e1cff` (`main`, czysty eksport `git archive`, bez zmian produkcji i bez ponownego nagrywania goldenów). **Data:** 2026-12-20. **Język:** polski; nazwy kodu, plików, danych i przykłady zdań zostają po angielsku.
**Zespół pomiarowy:** 5 agentów (3× Haiku, 2× Sonnet, wszystkie medium) bez git worktree, w zwykłych kopiach katalogów; lider koordynował, sprawdzał i składał raport. Audyt tylko mierzy: nic w `E:\Git\uknown-lingua` nie zostało zmienione.
**Dowody:** `E:\uknown-lingua-evidence\audit-v2-2026-12-20\` (manifest z hashami: `report\evidence-manifest.tsv`, 22 478 plików; instrukcja: `report\evidence-README.md`).

**Skróty pochodzenia wyniku** (używane w całym raporcie): **[O]** odtworzony niezależnie (S4 lub lider, inne ziarno lub osobne uruchomienie), **[L]** uruchomiony przez linię pomiarową, nieodtworzony, **[H]** historyczny (build `e9795c0`), **[K]** wniosek z czytania kodu, nieuruchomiony.

---

## 1. Pierwsza strona: siedem pytań

| # | Pytanie | Odpowiedź | Najsilniejszy dowód | Kontrprzykład / co działa | Ograniczenie |
|---|---|---|---|---|---|
| 1 | Czy można zbudować grę i przeprowadzić stabilną, wpisywaną rozmowę w realnym świecie? | **Częściowo.** Buduje się (`cargo check --workspace --all-targets` exit 0; buildy release headless i klienta z sondą). Rozmowa w laboratorium jest stabilna i deterministyczna. Pełna bramka projektu jest **czerwona**: 8 testów pada. | Kampania 1000/1000 sesji bez przerwań w 30 min 30 s [L]; powtórka 25/25 identyczna; ziarno 4 daje te same odczyty 594/594 i ten sam tekst w 589/594 (ziarna 4 i 5 dla przypadków S1, S2, S3 także zgodne) [O]; T24 dwa przebiegi bajt w bajt [O]. Test: 3429 przeszło, **8 padło**, 67 pominiętych (`manifest\p0-results.md`) [L]. | Sprzedaż z ceną działa 6/6 (jeden przelew), zapis i wznowienie w trakcie negocjacji dają ten sam hash (T20) [O]. | Kampania ma 9251 tur gracza = 37% literalnego 1000×25. Klient: 3 sesje (start, jedna odpowiedź „I don't have bread.”, na ziarnie 2 brak odpowiedzi w 30 s); pełnej rozmowy w kliencie nikt nie ocenił. |
| 2 | Czy silnik składa znaczenie i wypowiedzi proceduralnie na niewidzianych połączeniach? | **Nie na obecnym poziomie.** Na zbiorze odłożonym (594 niewidziane zdania) poprawny odczyt w **138/594 = 23,2%** (przedział klastrowy 19,6–26,9); wymagane ≥95%. Żadna z 10 rodzin nie ma ≥90%. | Zbiór zamrożony przed pierwszym uruchomieniem (`manifest\heldout-lock.json`, `lock_hash 8dc24073…e783`); wynik identyczny na ziarnach 1–3 i 4 [O]. Ważony ruchem: 27,7% (20,9–34,9). Rozmowy z osiągniętym celem: **4/60** (6,7%). | Przypadki kitu oceniane adapterem S4: 72 PASS na 180 zaplanowanych (dolna granica 40,0%; PASS/(PASS+FAIL) 77,4%) [O na wybranych]; B13 i W18b działają. | Oczekiwania pisał ten sam autor co zdania (24 wiersze „Later,” mają wadliwe oczekiwanie — lista osobno, wynik podany z nimi i bez nich). Skaner nie rozróżnia części wypełnień i przepuszcza niejednoznaczne wiersze na samym „?” (to jedyny kierunek fałszywego PASS, 2 z 30). Różnica znane–nowe: tylko orientacyjna (oczekiwania dla 131 znanych zdań napisane po przebiegu, przed oceną). |
| 3 | Czy nowe treści, konstrukcje i akcje z istniejących prymitywów da się dodać przez dane? | **Tylko w części: 1 z 6 rozszerzeń przeszło samymi danymi** (synonim czasownika przez `world/packs/core/en/words.txt`). | S4 niezależnie odtworzył sześć rozszerzeń S1, po każdym cofnięciu skrót stanu równy wzorcowi [O]. ext2 (profesja): wymaga kodu, 4 linie w 3 plikach (`social.rs:45-48` `TRADES`, `codes.rs`, `folk.rs`). ext5 (alternatywny przepis): 22 linie w `ledger.rs`; wykonanie działa (test), ale laboratorium czatu go nie osiąga [L]. ext3 i ext6: działają tylko na wybranych trasach (`Cut` trzyma kod; `recipe_of` czyta enum `Recipe`). ext4 (przyłączenie przyimka `on`): wiersz danych nie jest czytany, pierwsza edycja `analyze.rs:809`; przebieg i cofnięcie powtórzył S4 [O]. | Zamiana kolejności bloków: te same `world_hash` i `town_hash` [O]. Diagnostyka: 5 z 6 zepsutych pakietów odrzuconych przy budowie; **D3 (alias konfliktowy) przyjęty po cichu**, skutku w dwóch zdaniach nie widać (PARTIAL). | Jedno ziarno, jeden mieszkaniec, build debug w odtworzeniu S4. Nowy prymityw fizyczny (próba adaptera) nie był mierzony. |
| 4 | Czy metadane rzeczywiście sterują odczytem, oczekiwaniami, realizacją i powiązaniem ze światem? | **Częściowo i nieudowodnione w pełni.** Macierz S1 (140 aktywności × 6 etapów) ma sklasyfikowane **322/840 komórek (38,3%)**, żaden wiersz nie ma wszystkich sześciu etapów; klasy tylko C i D; klasa A: 1 z 5 testowanych typów, 0 z 4 ścieżek krytycznych (T17, T18, T22 nie przechodzą, T23 bez rekordu). | `lanes\S1\matrix\bindings.tsv`; licznik odczytów: stara droga (`legacy`) czyta **357/492 = 72,6%** zdań w zestawie sond i **7848/9251 = 84,8%** tur kampanii [L]. | Metadane sterują synonimem (ext1) i odpowiedziami o pochodzeniu (ext6, trasa „origin”) [O]. | Klasy D są prowizoryczne (reguła grep); READ i REALIZE nie sklasyfikowane w żadnym z 140 wierszy. |
| 5 | Czy indywidualny mózg NPC przyczynowo wpływa na decyzje, wiedzę, uwagę i pamięć? | **Częściowo:** na decyzje tak w jednym środowisku, na wiedzę i odpowiedzi w rozmowie nie wykazano. | `--will net` kontra `rules`: inny hash stanu na 3/3 ziaren, rozbieżne decyzje 487/8764, 85/8064, 557/7587 (wszystkie 5 rodzajów na ziarnie 1) [L]; zapis i wznowienie: ten sam hash 2/2 [L]; izolacja wiedzy: 12/12 testów cargo (dowód wspierający). | Sen (02:30 kontra 14:00) zmienia odpowiedź (kontrola dodatnia). | Maska Social, zamiana cechy honesty, głód, zaufany kontra znany kłamca: **brak różnicy w odpowiedzi** (3 ziarna, kontrole 45/45 i 9/9 identyczne). Pary „dwóch informatorów” i „szept kontra mowa”: UNVERIFIED/no-observable (laboratorium nie pokazuje, kto usłyszał). Wpływ w jednej sytuacji z trzech wymaganych. |
| 6 | Czy informacja może przejść od wpisanej kwestii przez NPC do Overmind, wrócić jako działanie i zostać opowiedziana po zaobserwowaniu? | **Nie.** Od wpisanej kwestii do lidera **nie ma krawędzi w kodzie**; dowody: 0 z 2 wymaganych sytuacji. | Para wiadomość kontra brak wiadomości: widok lidera identyczny na 2/2 ziaren (`runs\CLOSE\copy-OB-s*-{a,b}.out`) [L, S3 kopia z łatką]; `town/src/picture.rs:110` (`_ => {}` odrzuca Talk) [K]. | Spadek zapasu do 0 (kanał realny): lider wystawia zadanie Food, 3/3 ziaren; mieszkańcy je podejmują i kończą; kontrola ujemna: brak zadania Food [L]. | Zadanie niesie `goods: None`, zapas zostaje 0; powrotu wiedzy i opowiedzenia po obserwacji nie zaobserwowano. Odbiór i dostawa u lidera: hipoteza (`chain.rs:289-313`), test nieuruchomiony. |
| 7 | Czy w ograniczonej domenie ludzie nie umieją odróżnić NPC od człowieka? | **UNVERIFIED.** Brak danych ludzkich; przygotowany protokół (N = 390 par), nie symulowano uczestników. | `lanes\S2\human-study-v2\` (protokół, klucz osobno, kontrabalans ze stałym ziarnem, para kontrolna, rola oceniającego, obliczenie próby). | — | Moc dla Q2 przy prawdziwej różnicy −0,05 tylko 0,45. Formalna zupełność Turinga: **NIE USTALONO** (cykle w drzewie rodziców odrzucane przy budowie, `worldgraph/src/data.rs:197-204`; wyszukiwanie metod ograniczone głębokością 3 i 32 rozwinięciami). |

---

## 2. Werdykty

### 2.1. Bramki (§9). Reguła audytu jest podstawowa
Dla każdej bramki: potwierdzone złamanie twardego warunku = FAIL; niepełny pomiar bez naruszenia = PARTIAL; brak danych = UNVERIFIED. Próg 10% wykluczeń, który dodał S4, **nie został przyjęty**; tabela pokazuje obie kolumny i statusy są identyczne.

| Bramka | Status | Główna liczba z mianownikiem | Co blokuje PASS |
|---|---|---|---|
| G1 Wiarygodność pomiaru | **FAIL** | wykryte mutacje krytyczne 2278/2335 = 97,6% (klucze efektu 1952/1952; probe8 244/244; mutacje grafu o nazwanych elementach 73/73, nienazwanych **9/66**); wymagane 100% | Egzamin przepuszcza 57 z 66 mutacji elementów, których fixture nie nazywa (negacja, czas, role); literówka dyrektywy fixture jest po cichu pomijana; trailer `| names` psuje wyrocznię relacji (6 z 816 MCL); kit `inventory.py` wywala się na `frames.txt:151` |
| G2 Działanie | **FAIL** | pełna bramka projektu: 3429/3437 testów, **8 czerwonych**; powtarzalność: PASS; rozmowa w kliencie: PARTIAL | 8 testów (patrz 2.3), brak ocenionej pełnej rozmowy w kliencie |
| G3 Proceduralność | **FAIL** | zbiór odłożony 138/594 = **23,2%** (CI 19,6–26,9), z PASS-NAMED 160/594 = 26,9%; PASS/(PASS+oceniony FAIL) 31,7% (25,9% jeśli 97 wierszy bez odczytu liczyć jako porażki); sesje 4/60; wymagane ≥95% / ≥90% / ≥90% | wszystkie 10 rodzin <90%; pierwsza przyczyna (zbiór pełny, ziarno 1, v1): zły akt 126, brak odpowiedzi 97, czas 63, dopytanie zamiast odczytu 60 |
| G4 Rozszerzalność | **FAIL** | rozszerzenia PASS **1 z 6** (ext1), cofnięcia 6/6 | ext2, ext4, ext5 wymagają kodu; ext3 i ext6 działają częściowo |
| G5 Metadane | **FAIL** | sklasyfikowane komórki 322/840 = 38,3%; klasa A 1/5 typów; ścieżki krytyczne klasy A 0/4 | patrz pytanie 4; mapowanie klas A–D częściowe |
| G6 Mózgi | **FAIL** | sytuacje z potwierdzonym wpływem na wybór 1/3; wycieki wiedzy 0; odtworzenie po zapisie 2/2 | tylko jedna sytuacja; w rozmowie brak wpływu zaufania, uczciwości, maski, głodu |
| G7 Overmind | **FAIL** | ścieżki od wpisanej kwestii do decyzji zbiorowej **0/2**; kontrole ujemne zachowane 6/6 | brak krawędzi czat→lider; ścieżka sklepu kończy się bez efektu zwrotnego |
| G8 Skutki | **FAIL** | 1/13 przypadków efektowych ocenionych PASS | patrz 2.2: tylko 2 z 13 ocenione do końca; brak ustawiaczy w laboratorium |
| G9 Zakończenie migracji | **FAIL** | wywołania starej drogi: 357/492 sond, 7848/9251 tur kampanii; wymagane 0 | przegląd osiągalności i działanie po zablokowaniu w kopii nie zostały wykonane |

**TECHNICAL: FAIL** (żadna bramka nie ma PASS). **HUMAN: UNVERIFIED** (brak ludzi). **Gotowość do demonstracji ograniczonych funkcji:** warunkowo tak, wyłącznie dla: deterministycznego świata, rozmowy handlowej z ceną i jednym przelewem (M04 6/6), zapisu i wznowienia w trakcie negocjacji (T20), stabilnego przebiegu 1000 krótkich sesji. **Nie** dla: swobodnego języka na niewidzianych zdaniach, reakcji lidera na rozmowę, pożyczek i wymiany (nie zmierzono).

### 2.2. Skutki (G8): to, co zmierzono
Sprzedaże 6/6 z jednym przelewem; nieuprawnionych operacji 0/6 i 0/3 zapytań bez zgody; podwójnych wykonań 0/6 (po wczytaniu zapisu drugie „I will take them.” nie daje przelewu 3/3, identyfikator operacji nie zaobserwowany, więc wniosek wynika z braku drugiego przelewu); fałszywych potwierdzeń 0/12; **wycieki: nie zmierzono**. T21 i M08 (mięso, utrata zasięgu między kolejką a tickiem): **no-observable**, bo lab nie ma komendy stawiającej zagrożenie od dzika i zlecenie; test jednostkowy `meat_receipt_waits_for_the_adapter_and_preserves_delivery` przechodzi (dowód wspierający, nie pomiar gry). M02 (hipoteza „Would you…”): realny negatyw silnika („Sorry, what do you mean?”).

### 2.3. Osiem czerwonych testów (P0, tylko obserwacja; nic nie naprawiono)
**Powtórka na końcu audytu (2026-12-20, po zielonym świetle, HEAD `39e1cff`, źródła bez zmian od P0):** `cargo check --workspace --all-targets` exit 0 (`Finished` w 0,05 s: nic do przebudowy); `cargo test --workspace --no-fail-fast` exit 101 po 5 min 10 s, 91 binariów, **3429 przeszło, 8 padło, 67 pominiętych**, te same osiem testów co w P0 [O]. Logi: `F:\Build\uknown-lingua\audit-v2\logs\final-check-1.log`, `final-test-1.log`. Zmiany w drzewie roboczym to wyłącznie `concat.txt`, `concat.zip` i `CONCEPTS/*` (poza kodem i audytem).

| Test | Przyczyna | Ocena |
|---|---|---|
| town `answers::news` ×3 („stole” oczekiwane, silnik „took”) | testy nie nadążają za decyzją 296 (Steal ≠ Take) | lepiej, nie usterka |
| town `answers::news` ×1 („stole 3 coins” kontra „stole coins”) | **usterka**: `news.rs:122-123` `item_concept` gubi kwotę | gorzej, D-01 |
| town `pin_said::said_corpus_is_pinned` | ten sam ubytek kwoty plus nieaktualny wzorzec (golden 62, 69) | gorzej/nieaktualne |
| worldgraph `counts` (40 kontra 37 ramek), `frames` (6), `likeness` (24 pary) | nieaktualne golden po dodaniu opisanych ramek (`ee736a9`) | nieaktualne |

---

## 3. Jak mierzono

- **Zamrożenie:** SHA, hashe 64 wejść, toolchain (rustc 1.99.0, cargo 1.99.0, x86_64-pc-windows-msvc, Python 3.14.7) w `manifest\manifest-static.json`. Kit 10 plików z sumami z dokumentu (`KIT-NOTE.md`; zakładki przywrócone po konwersji na spacje, tekst nieprzywrócony zachowany jako `.as-pasted.md`). Kryteria: `manifest\criteria.json`, sha256 `6b647f07…eff31f`, zamrożone przed uruchomieniami. Zbiór odłożony zamrożony po trzech odrzuceniach S4 (R3–R5: zgodność zdarzeń i nazw ról z legendą), `lock_hash 8dc240739c36e2c6d38b7f1a6525a1362075273ec608d86611d934ddb088e783`.
- **Binarki** (`F:\Build\uknown-lingua\audit-v2\`): `ref\release\uknown-headless.exe` sha256 `0a05dc6cece669b47f00b49f2a85284f0152fd6d2ee895c259e0e64dc054483f`; `ref\release\uknown.exe` (z `--features probe`, **sonda nie wchodzi do gry**) `e0f91db9…a4e`; `ref-e9795c0\release\uknown-headless.exe` `a2241e58…aed4`. Build debug (tylko do prób wstępnych) daje identyczne wyjście na `digest-eq.chat` (`9d0ce01bdd00ce92`).
- **Kody przyczyn** każdego nie-PASS: `engine`, `data-gap`, `kit-stale`, `no-observable`, `harness`. `data-gap` zostaje w mianowniku ocenionych; `kit-stale` i `no-observable` nie są „ocenione na silniku”, ale nigdy nie znikają z „zaplanowanych”. Dolna granica = PASS/zaplanowane; druga liczba = PASS/(PASS+FAIL).
- **Niezależność:** S4 nie oceniał własnych wyników. Ślepe ponowne oceny: 30 rekordów S3 (zgodność statusu 15/30, statusu i przyczyny 10/30; spory rozstrzygnięte według śladów, 13 rekordów przesunięto na UNVERIFIED/harness), 20 wierszy audytu skanera S2b (17/20), wiersze B01–B06. Powtórki na ziarnach 4 i 5, których żadna linia nie używała [O].
- **Pierwsze próby archiwizowane:** pierwszy skaner (`score-v1`) zostaje; reguły równoważności v2 wycofano (v2 = v1), bo S4 wskazał, że E1 i E5 mogą przepuścić zły odczyt; pierwsza wersja zbioru S2b (116 różnych zdań z 366) została odrzucona i przebudowana do 594.
- **Zasoby:** do 12 z 16 wątków łącznie, `CARGO_BUILD_JOBS=2`, TEMP/TMP na F:.

## 4. Mapa aktywnych ścieżek i licznik legacy (§3)
Pełna mapa z miejscami wywołań: Dodatek E (`CLOSING-INPUTS.md` §1). Skrót:
- **Zwykła gra:** `send_line` → `Life::say` → `Chat::say_with` → czytnik → `reply::respond` → `Deed` zastosowany przy wypowiedzi → `Ledger::pay`; domyślna mowa w kliencie to `full` (`app-game/src/main.rs:315`).
- **Pod flagą lub profilem:** łańcuch Overmind (`--leader`), sieć woli (`--will net`; `full` ją ustawia), wagi wytrenowane i `Council` tylko w headless i wyłączone we wszystkich profilach.
- **Martwe lub tylko w testach:** `TownCouncil`, `Minds::speak_score`, producenci raportów Trust i Wellbeing.
- **Etykiety czytnika (profil full, 492 tury sond):** legacy 357 (72,6%), turn 90, composition 45, family 0; WINA niesie 90 z 126 odczytów proceduralnych. W kampanii legacy 84,8% (n=9251), `unobserved` 6,7%. Profil `dev-talk` pokazuje 100% legacy, bo nie włącza `--organic all`: fakt profilu, nie jakość silnika.
- **Wyłączanie modułów (ablacje, 95 przypadków, ziarno 1):** przełączniki `grammar` (10 odczytów / 7 odpowiedzi zmienionych), `intent` (10/16), `worldgraph` (1/16), frame-only (2/7), `native-vocab` (0/5), `ladder` (0/7), `repair` (0/17); `families=legacy`, `turns`, `peel`: 0 zmian (przełącznik bez efektu na tych przypadkach lub nieosiągany; szczegóły w `lanes\S2\ablations-final.md`). Warunek „ograniczony słownik” audytu **nie został zrealizowany** przełącznikiem `native-vocab off` (zmienia 6 z 95 transkryptów, żadna etykieta czytnika).
- **Build historyczny `e9795c0` [H]:** 117 z 285 transkryptów różni się od `ref`, głównie słowem werdyktu `turns:`; Steal rozróżniony od Take to poprawa (`f92e98f`); kampania: 14 z 1000 sesji różni się, macierz 384 komórek identyczna (372 przechodzi); zestaw exchange: te same 14 oznaczonych tur w 13 scenariuszach (38/61 = 0,623 kontra historyczne 34/57 = 0,596, inne mianowniki). Przypuszczalna regresja negowanej kradzieży (MP04a, x13, x14) **wycofana**: `ref` buduje poprawne `Not(Says(speaker, Steal))`, słaba jest tylko odpowiedź „I see.”.

## 5. Mózgi i Overmind (§6, §7)
Szczegóły: Dodatek C (sekcja S3). Warianty §7 B–F (wiadomość, fałszywa wiadomość, itd.) dają widok lidera **identyczny** z kontrolą, bo łańcuch nie czyta czatu. Wstrzyknięty `Report` (F, oznaczony) zostaje wchłonięty, a następnego ranka zastąpiony powiadomieniem o zapasach. Ukryty niedobór (jeden głodny, pełne zapasy) jest niewidoczny, 3/3. Odbiór zadania i późniejsza odpowiedź „What happened?” nie zostały zmierzone.

## 6. Próbki rozmów (§11)
Dodatek D: po jednej udanej, pozornie udanej z błędnym grafem (exchange `w02`: odpowiedź wiarygodna, graf `Do` zamiast wymaganego `Labour`), wymagającej doprecyzowania, poprawnie odrzuconej (`w07a`, „I don't have bread.”, bez zmiany stanu) i przekazanej do miasta; reguły wyboru ustalone przed wyborem (pierwszy pasujący identyfikator w porządku alfabetycznym).

## 7. Usterki i priorytety (§11)
Rejestr: Dodatek B (**15 usterek**, D-01…D-15; 6 poważnych D-01…D-06, dwie odtworzone, reszta uruchomiona przez linię lub wniosek z kodu; osobna lista „nie jest usterką”). Najważniejsze:
- **D-01** utrata kwoty w opowiedzianej kradzieży (`news.rs:122-123`).
- **D-04, D-05** łańcuch lidera: brak krawędzi czat→lider, zadanie bez towaru.
- **D-02** druga sensowna wartość lematu wywala silnik przy starcie (`families.rs:411/566`, panika zamiast komunikatu z numerem linii).
- **D-03** wejście dłuższe niż 24 słowa (`MAX_WORDS`) ucinane bez komunikatu (4 przypadki FAIL w limitach).

**Trzy priorytety** (ryzyko, potem liczba odblokowanych rodzin):
1. **Czytniki języka na niewidzianych zdaniach (G3, G9).** To największa luka (23,2% przy 95%) i dotyczy wszystkich 10 rodzin. Pierwsze zadanie: rozbić 432 porażki wg pierwszej przyczyny (zły akt 126, brak odpowiedzi 97, czas 63, dopytanie 60) i sprawdzić, czy te klasy mają wspólną trasę (np. naprawa „Correct” czytana jako Assert). Dowód: `lanes\S2\heldout\final-tables.md`. Jednej wspólnej zmiany mechanizmu dla rodzin języka **audyt nie ustalił**; to wymaga osobnego dochodzenia.
2. **Krawędź czat→lider i towar w zleceniach (G7).** Najmniejsza zmiana: odpowiednik gałęzi w `town/src/picture.rs:110`, by zgłoszony niedobór (dowód `Told`) stał się raportem jak odczyt sklepu, z niższą wagą; kontrola: para OB-message a/b musi pokazać niższą wiarę Food i zadanie Food, a OV-path-neg zero zadań Food. Ryzyko: ruszą hashe każdego przebiegu `full`, w którym mieszkańcy słyszą linię o niedoborze (jedno przenagranie goldenów). Towar w zleceniu (`goods: None`): hipoteza, nietestowana (`chain.rs:289-313`).
3. **Egzamin i tanie naprawy:** fixture muszą nazywać negację i czas (G1), `item_concept` ma przenosić kwotę przez `Say::qty_if` w `news.rs:216,225` i przenagrać dwa wiersze golden (D-01), nieaktualne golden worldgraph (3 testy) i testy „took” przestawić na decyzję 296.

## 8. Ostatnia strona (§12.8)

- **Co działa w zwykłej grze:** pętla gracz→czytnik→odpowiedź→czyn→księga dla handlu (M04, 6/6), zapis i wznowienie (T20), deterministyczny świat, łańcuch lidera od odczytu sklepu do zadania.
- **Co działa tylko pod flagą/profilem:** łańcuch Overmind (`--leader`), sieć woli (`--will net`), wagi i `Council` (tylko headless, wyłączone).
- **Co działa tylko przez bezpośrednie API/test:** realizacja przepisu spoza enuma `Recipe` (ext5, jednostkowo), przyjęcie mięsa z kolejką (test), izolacja wiedzy (12 testów).
- **Makiety:** komendy `/chainwatch` i `/inject` istnieją tylko w kopii S3 z łatką, nie w grze.
- **Zadeklarowane tylko w danych:** producenci raportów Trust i Wellbeing; READ i REALIZE w macierzy (0/140 wierszy sklasyfikowanych na wszystkich etapach).
- **Czego brakuje:** krawędzi czat→lider, towaru w zleceniach, nazwanej negacji i czasu w egzaminie, pełnej macierzy A–D, przeglądu osiągalności starej drogi.
- **Czego nie było jak sprawdzić:** badania z ludźmi (HUMAN), wycieków w laboratorium (brak świadka), kolejki mięsa i utraty zasięgu (brak komendy), bramki G9 po zablokowaniu starej drogi w kopii, T21/M08, pełnej rozmowy w kliencie.
- **Najkrótsza sekwencja odtwarzająca najpoważniejszy błąd (brak krawędzi czat→lider):** cztery polecenia w `CLOSING-INPUTS.md` §2 (dwa na kopii S3 z łatką, bo wydane `release` nie ma widoku lidera); wynik: widok lidera identyczny z linią i bez niej, zadanie Food tylko po obniżeniu zapasu.
- **Najmniejsza zmiana wspólnego mechanizmu:** dla Overmind patrz priorytet 2. Dla rodzin języka nie ustalono.
- **Uwaga o generalizacji:** dopisanie odpowiedzi do zdania kontrolnego nie zostało uznane za uogólnienie; zbiór odłożony został zamrożony przed pierwszym uruchomieniem.

## 9. Ograniczenia i zaufanie do liczb
Pełna lista własnych wątpliwości S4: Dodatek G. Najważniejsze: (1) wiele rekordów G6 i G7 to ocena S4 na podstawie podsumowań S3, a nie świeżych przebiegów; (2) kolumna „critical errors” w G1 (59) liczy zaakceptowane mutacje, nie zdarzenia, a 2278/2335 miesza zbiory mutacji różnej wielkości; (3) rekordy z flagą `counts_for_ref` pochodzą z buildów kopii (egzamin, rozszerzenia, zbiorczy build S3 równy `ref` na jednym niezmodyfikowanym scenariuszu); (4) trzy ziarna to deterministyczne replikacje, nie niezależne próby, dlatego mianownik zbioru odłożonego to 594; (5) dwa warunki mianownikowe w G3 (wiersze bez odczytu) zmieniają wynik z 31,7% na 25,9%, żaden nie zbliża się do 95%; (6) mapowanie rozszerzeń: pierwotnie zamiana kolejności ID została policzona jako rozszerzenie, poprawione na 1/6; (7) macierz S1: „140/140” oznaczało wiersze obecne, nie sklasyfikowane; (8) test rozmów (4/60) używa mechanicznych zastępników reguł dopuszczalnych zakończeń; (9) G9: etykieta „legacy” zinterpretowana jak stara droga według dokumentów S2, bez głębszej weryfikacji w kodzie.

## 10. Do decyzji właściciela
1. Osiem czerwonych testów na `39e1cff`: które z nich naprawić, które przenagrać (nie zrobiono).
2. Czy próg 10% wykluczeń S4 ma być częścią kryteriów (nie zmienia żadnej bramki).
3. Zmiany `concat.txt`, `concat.zip` w repozytorium nie pochodzą z audytu (pliki przepisane o 10:06, usunięte `CONCEPTS/*`): do sprawdzenia.
4. Kopie w `F:\ukaudit\` (zwykłe katalogi, bez worktree) do usunięcia po przeglądzie raportu; łatki zostają w `lanes\*\copies\`.
5. Nic nie wypchnięto ani nie zatwierdzono; push tylko na polecenie.

---
