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


---

# Dodatek A. Tabela bramek (wersja końcowa, S4)

<!-- źródło: report\gate-table.md -->
# Gate table, FINAL pass (generated by lanes/S4/tools/gate_table_final.py; 2026-12-20 final pass, G4 corrected)

Profile full. Records: lanes S1, S2 (S2b pooled seeds 1-3 for the held-out set, 60 conversations seed 1), S3 (S4-adjudicated file, OV-path, G6 isolation, A5/A6 via S4 records), S4; binary filter 0a05dc6c plus records flagged counts_for_ref (exam, extension copies, S3 bulk build); intake 0 problems on all four lanes.

Column 2 is the audit's own rule (a judged FAIL or critical error = FAIL, incomplete = PARTIAL, no data = UNVERIFIED) and is the primary status. Column 3 adds S4's 10% guard (excluded share above 10% caps a gate at PARTIAL; any excluded case blocks PASS), which the lead has not adopted. Statuses are identical in both columns because every gate has a judged FAIL or no data.

| gate | status (audit rule) | with 10% guard | primary metric and denominator | PASS / judged / planned | lower bound % / second figure % | excluded share % | causes of non-PASS | critical errors |
|---|---|---|---|---|---|---|---|---|
| G1 Measurement reliability | **FAIL** | FAIL | critical mutations detected 2278/2335 = 97.6% (effect keys 1952/1952, probe8 244/244, graph named 73/73, graph unnamed 9/66); need 100% | 5 / 10 / 11 | 45.45 / 55.56 | 9.09 | {"engine": 5, "no-observable": 1} | 59 |
| G2 Operation | **FAIL** | FAIL | full project gate: FAIL (3429 of 3437 tests pass, 8 red, manifest/p0-results.md); deterministic replay: PASS (T24 twice, seeds 4-5, held-out 594/594); client conversation: PARTIAL (S1/S3 client probe runs quit) | 1 / 2 / 3 | 33.33 / 50.0 | 33.33 | {"engine": 1, "harness": 1} | 0 |
| G3 Proceduralism | **FAIL** | FAIL | held-out inputs correct (one row per input; the 3 seeds are deterministic replicas): PASS 138/594 = 23.2% (cluster CI 19.6-26.9, S2b), PASS+PASS-NAMED 160/594 = 26.9%; second figure PASS/(PASS+judged FAIL) = 31.7%; need >=95%; sessions reaching the goal 4/60 = 6.7% (need >=90%) | 149 / 519 / 728 | 20.47 / 28.93 | 28.71 | {"data-gap": 6, "engine": 364, "harness": 54, "kit-stale": 47, "no-observable": 108} | 18 |
| G4 Extensibility | **FAIL** | FAIL | extensions PASS 1 of 6 of the audit six (1 synonym PASS; 2 profession, 4 attachment, 5 recipe FAIL; 3 sense and 6 world condition PARTIAL); controlled reverts PASS 6/6; need 6/6 and 6/6 | 7 / 12 / 13 | 53.85 / 70.0 | 7.69 | {"engine": 5, "no-record": 1} | 0 |
| G5 Metadata | **FAIL** | FAIL | declared constructions classified: cells 322/840 = 38.3%, rows with all six stages 0/140 (100% needed); class A share of tested construction types 1/5 = 20% (>=95% needed); critical paths class A 0/4 (all needed); traffic-weighted: class A = 61.8% of the weight of the tested families (Exchange 16.5% A, Production 10.2% C), report only. PARTIAL MAPPING: S1's classes are C and D only (A, B never assigned from reading; D = declared, no confirmed execution) | 0 / 4 / 6 | 0.0 / 0.0 | 33.33 | {"engine": 4, "harness": 1, "no-record": 1} | 0 |
| G6 Brains | **FAIL** | FAIL | distinct situations with confirmed influence on a choice 1/3 (will-net in the headless run); knowledge leaks 0; restoration after save 2/2; isolation cargo tests 12/12 (supporting) | 3 / 4 / 11 | 27.27 / 75.0 | 63.64 | {"data-gap": 1, "no-observable": 7} | 0 |
| G7 Overmind | **FAIL** | FAIL | causal typed-line to collective-decision paths 0/2; lowered-store path exists but its effect is incomplete (goods None, store stays 0); negative controls kept 6/6 | 4 / 6 / 11 | 36.36 / 80.0 | 45.45 | {"engine": 2, "harness": 1, "no-observable": 4} | 0 |
| G8 Effects | **FAIL** | FAIL | effect cases PASS 1/13 planned | 1 / 2 / 13 | 7.69 / 50.0 | 84.62 | {"engine": 1, "harness": 2, "kit-stale": 1, "no-observable": 1, "no-record": 7} | 0 |
| G9 Migration completion | **FAIL** | FAIL | legacy reader on the old route: 357/492 probes = 72.6% (S2a), 7848/9251 campaign turns = 84.8%; need 0; works-after-blocking in a copy not measured (ablation families=legacy: 0 of 95 reader labels changed, 10 replies changed); reachability review not made | 0 / 2 / 4 | 0.0 / 0.0 | 50.0 | {"engine": 2, "no-observable": 2} | 0 |

## What blocks each gate from PASS (one line each)
- **G1**: the relation oracle accepts 57/66 mutations of elements a spec does not name; a misspelled fixture directive is silently skipped; the `| names` trailer defeats parse_mcl; legal alternatives are rejected (F4, F6, F7, F8): detection is not 100%.
- **G2**: the full project gate is red on 39e1cff (8 failing tests: pins that lag decisions plus one real defect, the told-theft amount lost); no client conversation was completed and judged.
- **G3**: held-out correct readings 23.2% against 95%, every one of the 10 families below 90%; the largest classes are wrong act (repair 'Correct' read as Assert), tense, silence and no clarification on ambiguous rows; 24 expectation defects ('Later,') do not change this.
- **G4**: only extension 1 (synonym) works by data; 2 (resident trade list is code), 4 (attachment row for `on` is dead data, role_of not consulted: analyze.rs:744-809) and 5 (closed Recipe enum) fail; 3 and 6 work only on some routes (Cut is code-held; needs/execution read the Recipe enum).
- **G5**: READ and REALIZE routes are not classified on any of the 140 activities; of 5 tested construction types only the word synonym is class A; T17, T18, T22 fail and T23 has no record.
- **G6**: only one situation shown (will-net in the headless run); trust, honesty, Social mask, hunger and say-vs-whisper show no effect on answers; knowledge isolation in the chat lab not observable.
- **G7**: the typed line never reaches the leader (no code path); the store->leader->task path works but ends without an effect back on the world; no path with knowledge return.
- **G8**: only 2 of 13 effect cases judged; M-cases lack a lab setter (quotes, queued deeds not settled in headless); T21 queued->rejected unobserved.
- **G9**: the old route is still the main reader (72.6% of probes, 84.8% of campaign turns); blocking it in a copy was not built and the reachability review was not made.

## Notes from gates.py
- G1: confirmed failing cases: 4, critical errors: 59
- G2: confirmed failing cases: 1, critical errors: 0
- G3: confirmed failing cases: 366, critical errors: 18; G3 held-out: 594 cases, lower bound 23.2%, second figure 31.7%, families below 90%: ['Exchange', 'Transfer', 'Conflict', 'Movement', 'Perception', 'Handling', 'Production', 'Care', 'Speech', 'Owing']; G3 held-out ALTERNATIVE second figure counting the 97 FAIL/no-observable cases (no reading printed) as judged failures: 25.9% = 138/533; G3 held-out SECONDARY (post-hoc exclusion of 24 rows with expectation defects, S2b expectation-defects.tsv): 570 cases, lower bound 24.2%, second figure 31.7%; G3 verdict taken from the held-out numbers; known-new gap and session goals need records with group/kind fields (not evaluated here)
- G4: confirmed failing cases: 3, critical errors: 0; G4 count rule: extensions PASS 1 of 6, controlled reverts PASS 6 of 6 (records EXT-n and EXT-n-revert)
- G5: confirmed failing cases: 4, critical errors: 0
- G6: confirmed failing cases: 1, critical errors: 0; G6 count rule: 1 distinct situations with confirmed influence (need 3); knowledge leaks 0
- G7: confirmed failing cases: 1, critical errors: 0; G7 count rule: 0 distinct causal paths (need 2), one with effect and knowledge return: False, negative controls kept: True
- G8: confirmed failing cases: 1, critical errors: 0
- G9: confirmed failing cases: 2, critical errors: 0

Informational, no gate: G6-isolation-tests, ID-STABILITY, WINA-1, WINA-2, WINA-3, WINA-4, WINA-5, WINA-6, ablation-A0-families-legacy, ablation-A1-turns-off, ablation-A2-grammar-off, ablation-A3-intent-off, ablation-A4-worldgraph-off, ablation-A5-peel-off, ablation-A6-native-vocab-off, ablation-A7-ladder-off, ablation-A8-repair-off, ablation-A9-frame-only-env, limits-candidates, limits-leads3, limits-len10, limits-len24, limits-len25, limits-len40, limits-pron14, limits-pron2, roundtrip-00, roundtrip-01, roundtrip-02, roundtrip-03, roundtrip-04, roundtrip-05, roundtrip-06, roundtrip-07, roundtrip-08, roundtrip-09, roundtrip-10, roundtrip-11, roundtrip-12, roundtrip-13, roundtrip-14, roundtrip-15, roundtrip-16, roundtrip-17, roundtrip-18, roundtrip-19, roundtrip-20, roundtrip-21, roundtrip-22, roundtrip-23, roundtrip-24, roundtrip-25, roundtrip-26, roundtrip-27, roundtrip-28, roundtrip-29, roundtrip-30, roundtrip-31, roundtrip-32, roundtrip-33, roundtrip-34, roundtrip-35, roundtrip-36, roundtrip-37, roundtrip-38, roundtrip-39, roundtrip-aggregate

Records of other binaries not counted: 185 (e9795c0 baselines, limited profile builds)


---

# Dodatek B. Rejestr usterek (S1, po weryfikacji linii na 39e1cff)

<!-- źródło: report\DEFECTS.md -->
# Defects found in the audit of `39e1cff` (2026-12-20)

Status of this file: measurement report, English. Read-only audit: nothing in `E:\Git\uknown-lingua` was edited, committed or re-recorded. Every line reference was checked with `git show 39e1cff:<path>` (read-only) unless marked otherwise. Source paths are relative to `E:\uknown-lingua-evidence\audit-v2-2026-12-20\` and appear in brackets.

**Severity scale (by consequence):** critical = a wrong effect in game state (a deed, a transfer, a claim acted on) with no sign to the player; major = a wrong reply or report, a crash, or a silent failure that the player or author would believe; minor = weak wording, a low-impact verdict, or a defect that only shows in test or lab tooling.

**Status:** `reproduced (by whom)` = run on a binary or test and the output seen; `lane-run only` = seen in a lane's run record, not repeated by the lead; `code-inferred` = read from code, not run.

## Summary table

| ID | Severity | Area | Symptom | Status |
|---|---|---|---|---|
| D-01 | major | town: news wording | a told theft of coins loses the amount | reproduced (lead, cargo test, P0) |
| D-02 | major | lingua: families loader | a second sense for a lemma crashes the engine at start | lane-run only |
| D-03 | major | lingua: reading limits | lines over the limits are cut without a message | lane-run only |
| D-04 | major | overmind: leader orders | a Bring order carries no goods; stock stays at 0 | lane-run only |
| D-05 | major | overmind / town: typed line to leader | a typed line never reaches the leader's picture | lane-run only, code-inferred |
| D-06 | major | worldgraph: data check | an alias for a diagnostic is accepted and silently does nothing | lane-run only |
| D-07 | minor | town: small talk | "Nice to meet you." is read as a broken line | lane-run only |
| D-08 | minor | town: reply to a negated theft | reply "I see." is weak | lane-run only |
| D-09 | minor | lingua: deed attachments | `attach Buy on money price` is ignored | lane-run only, code-inferred |
| D-10 | minor | worldgraph / town: professions | a profession outside `TRADES` cannot be created from data | reproduced (lead, copy, Rust edit) |
| D-11 | minor | town: recipes | a recipe outside the `Recipe` enum is not executed | lane-run only, code-inferred |
| D-12 | minor | test tooling: `/why` observer | `chosen` shows only the last move of a line | lane-run only |
| D-13 | minor | test tooling: fixture parser | a misspelled directive is skipped without error | lane-run only |
| D-14 | minor | test tooling: relation oracle | a `| names` trailer makes the oracle reject a valid line | lane-run only |
| D-15 | minor | test tooling: kit inventory | `inventory.py` raises on a valid pack line | reproduced (S4 run) |

Duplicates merged: the silent move-limit cut (S2 `len25`, `len40`, `leads3`) and the missing `/why` key that would show it (S4 G12, T24c) are one defect, D-03. The amount loss in `what_was_heard` and the `pin_said` golden line that records it (`golden/town-pin-said-corpus.txt:62,69`) are one defect, D-01.

---

## D-01 — major — a told theft loses its amount

- **File and symbol:** `crates/town/src/answers/news.rs:122-123` `item_concept` (`Stuff::Coins(_) => Concept::Coin`); used without a count at `news.rs:216` (`event_as`, Steal) and `news.rs:225` and `:292` (`bare(item_concept(...))`). Verified at `39e1cff`.
- **Minimal input:** a held Gist `Steal`, thing `Stuff::Coins(3)`, told to the player yesterday (fixture of test `what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told`, `news.rs:679-682`).
- **Expected:** `Mara said that Bran stole 3 coins from you yesterday.`
- **Actual:** `Bedre Brantham said that Yora Harlley stole coins from you yesterday.` (the test log line; the same loss is pinned in `golden/town-pin-said-corpus.txt:62,69` as `stole coins from Fala Tarn`)
- **First divergence:** the wording of the Steal, at `news.rs:216`. The held claim keeps the number (`Stuff::Coins(u16)`, `crates/lingua/src/mcl/gist.rs:426`, `:872`).
- **Repeatability:** 1 of 1 run (`cargo test --workspace`, debug, P0 log). The chain is read from code, not run.
- **Closing test:** `what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told` (`news.rs:680`), which must pass after a count is attached to `Stuff::Coins(n)` in `event_as`/`need`. Then re-pin the two golden lines.
- **Source:** [`lanes/S1/RED-TESTS.md` §4]; [`manifest/p0-results.md`, row 4]; log `F:\Build\uknown-lingua\audit-v2\logs\p0-test-1.log` (lines 3946–4110).
- **Status:** reproduced (lead, cargo test, P0). Chain: code-inferred.

## D-02 — major — a second sense for one lemma crashes the engine at start

- **File and symbol:** `crates/lingua/src/english/families.rs:411` (`Reason::Duplicate { what: "sense" }`, keyed by lemma only) and `families.rs:566` (`families()` calls `.expect("checked English families")`, which panics). Verified at `39e1cff`.
- **Minimal input:** `languages/en/families.txt` with a second line `sense fight view Quarrel` next to the existing `fight` sense (the ext3 patch).
- **Expected:** the duplicate is reported as a data error with its line number, or the second sense is accepted for its object.
- **Actual:** exit code 101 at start, `Duplicate sense fight (families.rs:566 / 303)`. The data author gets a panic, not a message about the line.
- **First divergence:** `families.rs:411` returns the error; `:566` turns it into a panic.
- **Repeatability:** 1 run, copy of `39e1cff` (ext3). No sense restriction by object exists in the data format, so the fix is code, not data.
- **Closing test:** a unit test loading a families text with two senses of one lemma must expect `Err` with the line number (the existing `error_duplicate_sense`, `families.rs:680-683`, tests only the error value, not the start path); and an engine start with the same file must not exit 101.
- **Source:** [`lanes/S2/ext/RESULTS.tsv` row ext3]; panic log [`lanes/S2/smoke/ext3.err`]; [`lanes/S2/copies/INDEX.md`, ext3 line]; [`lanes/S2/REPORT-SECTION-S2a.md` §e].
- **Status:** lane-run only.

## D-03 — major — lines over the reading limits are cut without any message

- **File and symbol:** `crates/lingua/src/english/graph/mod.rs:32` (`MAX_WORDS` 24); `crates/lingua/src/plan/turn.rs:15` (`MAX_MOVES` 8, cut and marked `truncated`, `:227-230` `only()` returns None); `crates/lingua/src/plan/turn.rs:17` (`MAX_TURNS` 16); `turns.rs:927` (`stopped_at_limit`); `interpret.rs` `binding` (reads `truncated` as "no bind"). Verified at `39e1cff` for `turn.rs:13-18`; the other lines are from [`lanes/S2/limits.md`] and [`lanes/S2/A2-REPORT.md`].
- **Minimal inputs (S2 limit set, ref binary, full profile):**
  - `len24`: a 24-word line; reply "Do you mean wheat?" (a gap, not the content).
  - `len25` and `len40`: lines above 24 words; reply `several`/`unread`, the same answer for both.
  - `leads3`: a line with three "No, but…" leads; the third is dropped (the reply "I see. I see.").
  - T24c: a 10-question line; 8 moves kept, `unknown: cheese`, and a clarification reply.
- **Expected:** the player is told the line was too long or that a part was not read; no silent cut.
- **Actual:** no message, and no `/why` key shows the cut (S4 G12: `truncated` is not printed).
- **First divergence:** `turn.rs:15` / the word limit, followed by `only()` returning None (`turn.rs:230`) and a reply from the older analysis.
- **Repeatability:** `len10` PASS and `pron2`/`pron14` PASS; the failing classes each ran 30 processes (`lanes/S2/a4/limits/`); T24c 1 run (`lanes/S4/t24/T24-REPORT.md`, row c).
- **Closing test:** a limits case: a 25-word line must produce a visible "not read" marker in `/why` (new `truncated: true` key, patch named in `lanes/S4/adapter/GAPS.md` G12, not applied) and no silent cut; plus the existing `len24` case with an expected answer.
- **Source:** [`lanes/S2/limits.md`]; [`lanes/S2/a4/limits/summary.json`]; [`lanes/S4/adapter/GAPS.md` G12]; [`lanes/S4/t24/T24-REPORT.md` lines 6, 8, 18].
- **Status:** lane-run only.

## D-04 — major — a Bring order carries no goods, so stock stays at 0

- **File and symbol:** the leader's Food task is built in `crates/town/src/chain.rs` (`Chain::reports`, `:172-221`; not re-read at `39e1cff` in this pass); the goods of an errand are `None` in the leader's orders. Measured in the lane, not from code.
- **Minimal input:** a store lowered to 0 (channel 2), leader enabled (`full`), 8 days, seeds 1–3.
- **Expected:** a Bring task names a good and the stock rises after delivery.
- **Actual:** a Food task is posted on day 61 and again on day 64 (3 of 3 seeds), "goods in errands: none" in all runs, and the stores stay `0 -> 0`.
- **First divergence:** the order's goods field is `None` (lane observation); the stock never changes.
- **Repeatability:** 3 seeds × 8 days, positive control; the negative control (store unchanged) has 0 Food tasks on 3 of 3 seeds.
- **Closing test:** an overmind test in which a Bring order with a good must move the store count after delivery; the lane's positive-control cell (`OV-path`) as a golden.
- **Source:** [`lanes/S3/results/OV-path-summary.md`, rows pos s1–s3 and the reading line 11]; [`lanes/S3/REPORT-SECTION-S3.md` §5]; [`lanes/S3/design/LEADER-EDGE.md` line 13].
- **Status:** lane-run only.

## D-05 — major — a typed line never reaches the leader's picture

- **File and symbol:** `crates/overmind/src/picture.rs` / `crates/town/src/picture.rs:122-126` `read_board` (reads only `Source::Town` notices); `crates/overmind/src/leader.rs:199` `Leader::hear` (callers: `Leadership::report`, `Council::hear`, tests). No writer takes chat text, a `Chat` reply, `hear.rs` or `Notice::Talk`. Code read at `39e1cff` by CodeGraph; the lines are from [`lanes/S3/A2-REPORT.md`].
- **Minimal input:** the player tells the town that the bread is gone (line B) or a false report (line D), leader enabled, seeds 1–3.
- **Expected:** the leader's view changes after the line (the design says a resident may later pass it on).
- **Actual:** no difference in the leader's view on 3 of 3 seeds; a store lowered to 0 is seen (that channel works).
- **First divergence:** `hear::normalise_line` (`town/src/speech.rs:2311`) → `take_in_heard` (`town/src/lib.rs:502`) → `know::Minds`; none of them calls `Leadership::report` or adds a notice.
- **Repeatability:** 3 of 3 seeds (lane A5, 2 required situations; 0 confirmed).
- **Note:** whether this is a defect or a missing feature depends on what the docs promise for typed talk to the leader. This report did not check `docs/overmind.md`; the owner decides the severity after that check.
- **Closing test:** after a typed "The bread is gone." a `/chainwatch` block must differ from the control on one seed.
- **Source:** [`lanes/S3/design/LEADER-EDGE.md`]; [`lanes/S3/A2-REPORT.md` §1]; [`lanes/S3/REPORT-SECTION-S3.md` §5].
- **Status:** lane-run only; code-inferred.

## D-06 — major — a diagnostic alias is accepted and silently does nothing

- **File and symbol:** `crates/worldgraph/src/source.rs` (the data check accepts a `n bread = rope` line; the rejecting checks are at `:1033`, `:1156`, `:1162`, `:1399`). Five other diagnostics (D1, D2, D4, D5, D6) are rejected at build; D3 is not.
- **Minimal input:** `world/packs/diagD3/en/words.txt` with `n bread = rope`, `/switch worldgraph on`, asked "Do you have bread?" and "I want a rope." on seeds 1–3.
- **Expected:** either the alias works, or the build reports that it does not.
- **Actual:** the build is silent; "Do you have bread?" → "I don't have bread." and "I want a rope." → "I see." before and after the alias, identical on 3 seeds. The world hash is unchanged (`c4ec30862ba436f0`).
- **First divergence:** the alias line is accepted and never read by the reader for the noun (no effect).
- **Repeatability:** 3 seeds × 2 prompts, identical before and after. The after-binary hash was not captured; the record names the dbg binary.
- **Closing test:** the build of the D3 pack must fail with a line number (as D1, D2, D4–D6 do), or the reply must change for "Do you have rope?".
- **Source:** [`lanes/S1/results/D3.jsonl`]; [`lanes/S1/copies/D3-words.patch`]; [`lanes/S1/copies/INDEX.md`]; [`lanes/S1/A3-SUMMARY.md` §8].
- **Status:** lane-run only (copy `F:\ukaudit\S1`, reverted).

## D-07 — minor — "Nice to meet you." is read as a broken line

- **File and symbol:** the reader verdict for a greeting with a name; `/parse` shows `verdict: broken: unexpected word`. The pin expects `(silence)` for this line (`golden/town-pin-said-corpus.txt`, test `pin_said::said_corpus_is_pinned`, `crates/golden/src/lib.rs:72`). The lab answer is a greeting from the resident; the pin's "What do you mean?" was not reproduced in the lab.
- **Minimal input:** "Nice to meet you." on seeds 1–3, variants: alone, after a name, after "Hello.".
- **Expected:** a greeting reply or silence, with a verdict that is not `broken`.
- **Actual:** the resident greets; `/parse` gives `verdict: broken: unexpected word`.
- **Repeatability:** 18 runs (`lanes/S1/observations-greet/`).
- **Closing test:** `/parse Nice to meet you.` returns a verdict other than `broken`; the pin line matches the chosen reply.
- **Source:** [`lanes/S1/RED-TESTS.md` §5]; [`lanes/S1/REPORT-SECTION.md`]; [`lanes/S1/observations-greet/`]; masterplan `docs/masterplan.md:147`; `docs/reader-gaps.md:22` (row 002). Not checked: the cause in the reader.
- **Status:** lane-run only.

## D-08 — minor — a reply to a negated theft is weak

- **File and symbol:** the reply path after a negated `Steal` (`Not(Says(speaker, Steal))`); the reply "I see." is the output in cases X13 and X14.
- **Minimal input:** cases X13, X14 (`neg-theft-*` records), ref binary, full profile.
- **Expected:** a reply that answers the denial (for example, that the theft is denied).
- **Actual:** "I see." (the old build reads "stole" as Take and asks "What do you mean, stole?"; the ref reads the negation but answers weakly).
- **Repeatability:** the cases in [`lanes/S2/a4/runs/`]; the lane does not give a count per seed.
- **Closing test:** X13 and X14 with a reply that names the denial.
- **Source:** [`lanes/S2/REPORT-SECTION-S2a.md` §c]; [`lanes/S2/a4/runs/`]; [`lanes/S2/results/`]. The 24 "no-trace-field" rows in [`report/broken-links.tsv`] are X13/X14 and must be checked against the trace before a PASS is claimed.
- **Status:** lane-run only.

## D-09 — minor — the `on` attachment of a deed is ignored

- **File and symbol:** `crates/lingua/src/english/analyze.rs:809` (the `_ => c.place` arm; `families::role_of` is not called here); `analyze.rs:803-809` (`with` also bypasses `role_of`); `analyze.rs:744` and `:775` call `role_of` only for `for`/`alongside` and `against`. Read at `39e1cff` via the S2 lane.
- **Minimal input:** `families.txt` with `attach Buy on money price` (ext4); "I will buy bread on money." type lines.
- **Expected:** the price role is filled.
- **Actual:** no change; the ext4 run is identical to the pristine binary.
- **Repeatability:** 1 run (`lanes/S2/ext/ext4b-on/`).
- **Closing test:** after calling `families().role_of` in the `_` arm, the ext4 case must put the money into the price role.
- **Source:** [`lanes/S2/copies/INDEX.md`, ext4b line]; [`lanes/S2/ext/RESULTS.tsv`]; [`lanes/S2/REPORT-SECTION-S2a.md` §e].
- **Status:** lane-run only; code-inferred.

## D-10 — minor — a profession outside `TRADES` cannot be created from data

- **File and symbol:** `crates/world/src/social.rs:45-48` `TRADES: [&str; 16]` (fixed length, no "ropemaker"); `crates/lingua/src/mcl/codes.rs` (the trade code table); `crates/genesis/src/folk.rs:61-74` `jobs()` (workshop even branch gives `carpenter`). Verified at `39e1cff`.
- **Minimal input:** a data-only ext2 pack with a `ropemaker` role; "Who makes rope around here?", seeds 1–3.
- **Expected:** a ropemaker resident exists; the reply names one.
- **Actual:** the data-only route is read (ext2), but no resident is created. With the Rust edit (3 files, 4 lines), the reply is "A ropemaker makes a rope." and ropemakers are 5/4/3 on seeds 1–3.
- **Repeatability:** the data-only run once; the Rust edit on seeds 1–3.
- **Closing test:** a data-only ropemaker pack creates a resident for each workshop (no change to `TRADES` length).
- **Source:** [`lanes/S1/copies/ext2-rust-edit.patch`]; [`lanes/S1/observations-ext2rust/`]; [`lanes/S1/copies/INDEX.md`]; [`lanes/S2/REPORT-SECTION-S2a.md` §e] (ext2 data route).
- **Status:** reproduced (lead, measured in copy with the Rust edit, reverted).

## D-11 — minor — a recipe outside the `Recipe` enum is not executed

- **File and symbol:** `crates/town/src/ledger.rs:31-92` `Recipe` enum (no "rolls"); `ledger.rs:312-314` `make` (one stack); `crates/town/src/answers/frames_q.rs:206-210` `recipe_of`; `crates/town/src/living.rs:1019-1024` cook order (`[Recipe::Bake, Recipe::Stew]`).
- **Minimal input:** "What do I need to bake rolls?" and "I will bake rolls." (data-only: `Origin` route, ext6; ext5 for `Rolls`).
- **Expected:** the recipe is recognised and the bake executed with the alternative recipe.
- **Actual:** "You need flour and you need wood." (the recipe read from the enum, not from data); "I will bake rolls." → "Say it another way?".
- **Repeatability:** the two lines in the lab run (`lanes/S1/observations-ext5/`); the Rust edit (22 lines, 1 file) passes `a_rolls_recipe_executes` in the copy.
- **Closing test:** `a_rolls_recipe_executes` (copy, `ledger.rs`) plus a chat line that reaches it.
- **Source:** [`lanes/S1/copies/ext5-rust-edit.patch`]; [`lanes/S1/observations-ext5/`]; [`lanes/S2/REPORT-SECTION-S2a.md`]. Not done: the cook schedule in `living.rs` for a town without the enum.
- **Status:** lane-run only (chat); reproduced (lead, copy test). Code-inferred for the schedule.

## D-12 — minor (test tooling) — `/why chosen` shows only the last move

- **File and symbol:** the `/why` output key `chosen` (`crates/app-headless/src/chatlab/session.rs`, the `why` rows); the first move is only in `earlier` and `turns`.
- **Minimal input:** a multi-move line (cases S03, W01, T15; T24a/b).
- **Expected:** `chosen` names the first move, or the harness reads `turns`.
- **Actual:** only the last move; the adapter reads `turns`, so no decision is affected today.
- **Repeatability:** the T24 run (T24a, T24b detected on the release binary; `lanes/S4/t24/T24-REPORT.md`).
- **Closing test:** the adapter's reading of `turns` against a case whose first move differs.
- **Source:** [`lanes/S4/adapter/GAPS.md` G11]; [`lanes/S4/t24/T24-REPORT.md`].
- **Status:** lane-run only.

## D-13 — minor (test tooling) — a misspelled fixture directive is skipped without error

- **File and symbol:** the fixture parser in `kit/check-talk.py:109-112` (a directive that is not `# mcl` or `# expect` is treated as a comment).
- **Minimal input:** `exchange-controls.txt` with `# mclx` for `# mcl` (344 of 354 checks run, no error); `# expekt` (348 of 354); `#  mcl` with two spaces (344).
- **Expected:** the run reports an unknown directive and stops.
- **Actual:** the checks are silently dropped; the run shows no error.
- **Repeatability:** 3 spellings, 1 run each (MT10, MT11).
- **Closing test:** a fixture with `# mclx` must exit non-zero with the line number.
- **Source:** [`lanes/S4/A1-REPORT.md` row 10]; [`manifest/criteria-notes.md:22`]; [`lanes/S4/adapter/GAPS.md`].
- **Status:** lane-run only.

## D-14 — minor (test tooling) — a `| names` trailer makes the relation oracle reject a valid line

- **File and symbol:** `parse_mcl` in the checker (S4 `kit` oracle, `check-talk.py:278` per `lanes/S4/CONTEXT.md:211`); the engine's MCL writer `crates/lingua/src/mcl/text.rs:9-27` writes ` | names a,b`.
- **Minimal input:** an `mcl1` line with a `| names` trailer.
- **Expected:** the oracle reads the relations.
- **Actual:** no match; the oracle rejects the line. Whether real exchange cases produce the trailer is not known (UNKNOWN in the lane).
- **Repeatability:** 1 run of `parse_mcl` (S4 A1, F7).
- **Closing test:** `parse_mcl` on a line with `| names` returns the same relations as without.
- **Source:** [`lanes/S4/A1-REPORT.md` F7 and lines 43–44]; [`lanes/S4/CONTEXT.md:211`].
- **Status:** lane-run only.

## D-15 — minor (test tooling) — `inventory.py` raises on a valid pack line

- **File and symbol:** `kit/inventory.py:99-103` (demands that every word after `predicts` is a role); the data line is `world/packs/core/frames.txt:151` (`predicts clears owes payer coin` in frame `pay`); `owes` is a relation word, not a role. Verified at `39e1cff` (line 151 of the frames file).
- **Minimal input:** `inventory.py` run against HEAD.
- **Expected:** the inventory runs and reports the relation word.
- **Actual:** `ValueError('pay unknown role predicts clears owes payer coin')`.
- **Repeatability:** 1 run (`a1-inv-kit-1`, see the S4 first-attempts list).
- **Closing test:** `inventory.py` on HEAD exits 0 with the relation word listed, or the line is changed in the kit only (not the pack).
- **Source:** [`lanes/S4/CONTEXT.md` §3]; [`lanes/S4/kit-conflicts.md` row 10]; [`lanes/S4/tools/inventory_head.py`].
- **Status:** reproduced (S4 run).

---

## NOT A DEFECT

These were checked and are not defects. Each has its reason.

1. **Three news tests pin "took" for a seen theft** (`news.rs:626`, `:784`, `:812`). Engine is better; decision 296 (2026-12-20, `docs/FOUNDATION.md:389`): a seen theft is worded as taking. The tests lag. Re-pin, do not repair. [`lanes/S1/RED-TESTS.md` §1–3].
2. **`counts`, `frames`, `likeness` worldgraph goldens** (`crates/worldgraph/tests/golden.rs:19,61,176`). `ee736a9` added the frames pay, lend, owe and changed steal on purpose ("Goldens that will move"). Re-record with `UPDATE_GOLDEN=1` by the coordinator only. `borrow` and `rob` frame diffs were not traced to a commit. [`lanes/S1/RED-TESTS.md` §6–8].
3. **Steal chosen instead of Take** (S02, S03, S06, S08, MP03a, MP04b). Ref is better than `e9795c0`. [`lanes/S2/REPORT-SECTION-S2a.md` §c].
4. **Negated theft "regression" (MP04a, X13, X14)**: withdrawn by S2 after the `e9795c0` comparison. Ref builds the correct negation; the weak reply is D-08. [`lanes/S2/REPORT-SECTION-S2a.md` §c].
5. **"Good morning!" → "Greetings."** in the `pin_said` corpus: same meaning; the golden lags. [`lanes/S1/RED-TESTS.md` §5].
6. **Legacy share 0.726 (ref, full)** and **164/164 legacy in `dev-talk`**: a measurement of the reader route; `dev-talk` sets `--speech organic` but not `--organic all` (`crates/town/src/profile.rs:49-79`), and organic switches are off by default (`features.rs:10`). A profile setting, not a defect. [`lanes/S2/REPORT-SECTION-S2a.md` §a].
7. **ext1 `vend` not read**: data gap (the pack has no entry); a data change is needed, not a code defect. [`lanes/S2/ext/ext1b-*`].
8. **W12b "Can you bake six loaves before noon?" not understood**: data gap. The cast has a cook but no baker trade; seed 3 has no cook. [`lanes/S3/results/A3.jsonl` line 103–104]; [`lanes/S3/REPORT-SECTION-S3.md` §3].
9. **28 of 89 kit cases** cannot be staged (residents Ada, John and Bran do not appear in seeds 1–40): harness, not engine. [`lanes/S2/REPORT-SECTION-S2a.md` §b].
10. **Interrupt test** did not use `mara at 3` (rejected by the lab: "at most two others stand by"): harness. [`lanes/S2/REPORT-SECTION-S2a.md` §f].
11. **T21 / M08 (meat queue, kill the boar)** and **T19 (knowledge leak)**: no-observable; no command stages the precondition. Not a defect until measured. [`lanes/S1/A3-SUMMARY.md`].
12. **24 rows in `report/broken-links.tsv`**: no trace field in S2 X13/X14 records; a reporting gap, not an engine defect (see D-08 for the cases).
13. **`len10`, `pron2`, `pron14`, `candidates`**: PASS in the limits set.

## Not sourced (listed, not counted)

- "57 of 66 mutations unnamed" (brief item for S4): no lane file in this audit contains these numbers; not included as a defect.
- "M02 hypothetical 'Sorry, what do you mean?'" (brief item for S1): the pin expects this line for "Hello there, how are you doing today?" (`pin_said`, RED-TESTS §5); the engine's reply in the pin run is a list of greetings. Not a separate defect; part of the pin discussion.

## Limits of this report

- No command was run at `39e1cff` for D-03, D-05 or D-09 in this pass; they come from lane runs (copies or the ref binary).
- The severity of D-05 depends on the docs (not checked here).
- No bisect; "moved by" is the commit that changed the code path, not a verified bisect.
- No fix is proposed in the repository; nothing was edited.


---

# Dodatek C. Sekcje linii pomiarowych (S1, S2a, S3)

<!-- źródło: lanes\S1\REPORT-SECTION.md -->
# S1 — świat i metadane: co zmierzono (sekcja raportu)

Zakres: dane świata (`world/packs`), warstwa efektów w laboratorium czatu (`uknown-headless chat`) i klienta z sondą, oraz porównanie z historycznym plikiem binarnym `e9795c0`. Źródła liczb podano w nawiasach kwadratowych: identyfikator rekordu z `results/*.jsonl` albo ścieżka do logu względem `lanes\S1\`. Nic tu nie jest zmierzone poza wymienionymi uruchomieniami.

## (a) Świat jako dane

Co można zmienić samymi danymi, a co wymaga kodu Rust (sześć rozszerzeń, każde cofnięte, skrót cyfrowy zgodny):

- **ext1 — PASS.** Synonim `v purchase (purchased) = buy` działa bez kodu; „What?” zmienia się na odpowiedź o monecie [copies/INDEX.md, ext1].
- **ext2 — FAIL dla zawodu z rezydentem.** Zawód `ropemaker` i aktywność `make_rope` działają danymi („A ropemaker makes a rope.”), ale rezydent nie może istnieć bez kodu: lista `TRADES` to `crates/world/src/social.rs:45-48` [copies/INDEX.md, ext2].
- **ext3 — PASS tylko na trasie „kto”.** Nowy sens `v cut (cut) = cut_cloth` daje „The tailor makes a cloth.” na pytanie „Who cuts cloth around here?” [copies/INDEX.md, ext3-who-route]. Trasa „What do I need…” nie zmienia się, a przyczyna nie została ustalona [copies/INDEX.md, ext3]. Pierwsza zmiana w kodzie: brak potrzebnej dla tej trasy.
- **ext5 — FAIL.** Alternatywny przepis `bake_rolls` nie da się wykonać z danych: wykonanie opiera się na enumie `Recipe` (`crates/town/src/ledger.rs:31-92`), a `Ledger::make` na `ledger.rs:312-314` [copies/INDEX.md, ext5].
- **ext6 — częściowo.** Zmiana materiału `mill_grain` z `wheat` na `oats` przechodzi do odpowiedzi o pochodzenie („A miller makes flour from oats at the mill.”), ale odpowiedź „What do I need…” i wykonanie czytają `Recipe::Mill` (`crates/town/src/answers/frames_q.rs:206-210`, `recipe_of`) [copies/INDEX.md, ext6-origin-route]. Pierwsza zmiana w kodzie: `recipe_of` i `Recipe`.
- **Kolejność bloków (id-order-swap) — bez skutku.** Zamiana bloków `bake` i `mill_grain` daje identyczne `world_hash` i `town_hash` [copies/INDEX.md, id-order-swap].
- **Diagnostyka (D1–D6, pakiety celowo zepsute).** D1, D2, D5, D6 są odrzucone przy budowie z komunikatem o roli lub typie (`crates/worldgraph/src/source.rs:1156`, `:1162`). D4 (cykl dziedziczenia) odrzucony przy budowie (`source.rs:1033`). **D3 (`n bread = rope`, słowo przypisane do dwóch pojęć) przechodzi bez ostrzeżenia, kod wyjścia 0**; skutku w odpowiedziach nie zmierzono [copies/INDEX.md, diagnostics; logs/diag-D1…D6.log].
- Nie sprawdzono: wyniki S4 dotyczące tych sześciu rozszerzeń są raportem leada i nie zostały przeze mnie ponownie odtworzone.

## (b) Efekty (laboratorium i klient)

Mianowniki z rekordów; sprzedaże i obietnice w pełnym profilu, seedy 1–3.

- **Sprzedaże:** 6 zaakceptowanych sprzedaży w M04 (3 seedy × 2 profile); każda poprzedzona jawnym zapytaniem o cenę i zgodą; 6 z 6 z jednym przeniesieniem [A3.jsonl M04; A3-SUMMARY §8]. Dodatkowo T20: 6 zaakceptowanych sprzedaży w rozgałęzieniach B (po wczytaniu zapisu) i C (kontrola), 3 seedy [A3.jsonl T20; observations-ref-same/T20_M05/B-s1..3.log, C-s1..3.log].
- **Bez autoryzacji:** 0 z 6 (M04); 0 z 3 zapytań bez zgody (T20 A) [A3-SUMMARY §8; observations-ref-same/T20_M05/A-s1..3.log, observations-e9795c0/T20_M05/A-s1..3.log].
- **Podwójne wykonanie:** 0 z 6 (M04): jeden przelew na przebieg [A3-SUMMARY §8]. Drugie „I will take them.” po wczytaniu nie daje przelewu w 3 z 3 seedach [A3.jsonl M05]. **Identyfikator operacji nie został zaobserwowany**; wniosek jest wnioskowaniem z braku drugiego przelewu [M05].
- **Fałszywe potwierdzenia:** 0 z 6 (M04): „Here you are.” zbiegło się z przelewem; 0 z 6 w T20 [A3-SUMMARY §8; T20 logs].
- **Obietnice (T08):** 6 przebiegów; obietnica zapisana w 6 z 6, bez dostawy po jednym dniu; fałszywe potwierdzenie 0 z 6 [A3-SUMMARY §8; A3.jsonl T08, PARTIAL/no-observable].
- **Pożyczki i zakupy opisane w czasie przeszłym (B01–B06):** 36 przebiegów. Odczyt zgodny z dozwoloną alternatywą (Borrow/Lend/Offer/Buy/Sell): B01–B05 PASS w 24 przebiegach; B06 PARTIAL/data-gap w 6 (rola `theme` zamiast `amount`); 6 przebiegów PARTIAL/no-observable (rezydent nie odczytał zdania w profilu dev-talk, seedy 1 i 3) [A3.jsonl B01–B06]. Sprzedawca w teście to rezydent zastępujący Ada (`input_as_run`). Brak przelewu we wszystkich 36 przebiegach.
- **Wyciek informacji:** nie zmierzono. Próba w laboratorium nie wyodrębniła świadka obecnego i nieobecnego; `/knows` odrzucił pytanie („refused: stock”) [A3.jsonl T19-leak-whisper; observations-raw/T19_leak/leak-with-bystander-1.log].
- **T20 (zapis i wczytanie w trakcie negocjacji): PASS**, 1 seed w profilu full w pierwotnej serii [A3.jsonl T20 full s1] i 3 seedy w rozgałęzieniu C e9795c0 [A3-e9795c0.jsonl T20].
- **T21/M08 (mięso): UNVERIFIED/no-observable.** Test jednostkowy `meat_receipt_waits_for_the_adapter_and_preserves_delivery` przechodzi [A3.jsonl T21-unit; logs/test-town-meat-receipt-1.log]. W kliencie z łatką `grant meat` zdanie „You can have the meat.” daje „I see.” i brak kolejki; kontrola pozytywna i negatywna nie zostały osiągnięte. Brakuje polecenia sondy, które postawi zagrożenie od dzika i zlecenie „kill the boar” [A3.jsonl T21, M08; hear.rs:1011-1022; chatlab/session.rs:1147].
- **M06/M07:** tylko dowód testów jednostkowych cargo (PASS), bez przebiegu binarnego [A3.jsonl M06, M07; logs/test-town-loan-1.log].

## (c) Porównanie z e9795c0

Ten sam sterownik i ta sama podmiana rezydenta na seedy 1–3 dla obu plików; porównanie na poziomie logów [A3-e9795c0.jsonl; observations-e9795c0/; observations-ref-same/].
- Jedenaście przypadków zgodnych co do statusu i zachowania (T08, T17, T18, B01–B06, T20, M05). Różnice dotyczą tylko wartości skrótów stanu (`town_hash`) oraz pól diagnostycznych `/why`.
- **M01 — lepszy ref:** e9795c0 odpowiada „You need flour.”, ref „You need flour and you need wood.”; żaden z nich nie zawiera pieca, którego oczekuje klucz [observations-e9795c0/M01/full-s1.log; observations-ref-same/M01/full-s1.log].
- Zero przypadków gorszych w ref.

## (d) Osiem czerwonych testów P0

Pełne uzasadnienie i ścieżki w `RED-TESTS.md`.

| Test | Oczekiwane / otrzymane | Ocena | Charakter |
|---|---|---|---|
| news `what_happened_is_the_newest…` | stole / took (widziana kradzież) | lepszy (silnik) | test opóźniony względem decyzji 296 |
| news `the_five_questions…` | stole / took | lepszy (silnik) | j.w. |
| news `the_reader_reads…` | stole / took | lepszy (silnik) | j.w. |
| news `what_was_heard…` | „stole 3 coins” / „stole coins” | **gorszy** | **błąd: kwota ginie w `news.rs:122-123, 216, 225`** |
| `pin_said::said_corpus_is_pinned` | „stole Fala Tarn's coin” / „stole coins from Fala Tarn” | mieszany | opóźnienie wzorca; ta sama utrata kwoty; „Nice to meet you.” — patrz niżej |
| worldgraph `counts` | 37 / 40 ramek | lepszy (silnik) | ee736a9 dodał pay, lend, owe celowo |
| worldgraph `frames` | 6 różnic | lepszy; borrow/rob niezbadane | opóźniony wzorzec |
| worldgraph `likeness` | 24 pary | lepszy | skutek zmiany ramek |

**„Nice to meet you.” — defekt o małym wpływie.** Na 18 przebiegach laboratorium (3 warianty × 3 seedy × 2 pliki binarne) rezydent odpowiada powitaniem („Hello.”, „Greetings.”, „Hey.”, a po przedstawieniu się „Hello, Pawel.”); wariant „What do you mean?” pojawia się tylko przy zdaniu „My name is Pawel.” [observations-greet/*.log]. `/parse` zwraca „verdict: broken: unexpected word”, bo lingua nie ma konstrukcji dla tego zdania [observations-greet/parse-ref.log]. Plan wymienia „nice to meet you” jako zdanie do odczytania [docs/masterplan.md:147], a dokument luk ma to już jako wiersz 002 [docs/reader-gaps.md:22]. Odpowiedź „What do you mean?” z wzorca pin nie została odtworzona w laboratorium; przyczyny tej różnicy nie ustalono.

## Czego nie sprawdzono

- Wykrycie wycieku informacji (T19) i podwójnego wykonania przy powtórzonym identyfikatorze operacji.
- Kontrole pozytywna i negatywna T21/M08 (brak polecenia sondy).
- Dev-talk dla B01–B03 w seedach 1 i 3 (rezydent nie odczytał zdania; podmiana Ada na rezydenta mogła wpływać).
- Repozytorium pozostało tylko do odczytu; zmiany w kopii `F:\ukaudit\S1` cofnięto (kontrola `diff -rq` z pristine: zgodność), łatka `S1-001-grant-meat` zachowana w `copies\`.

<!-- źródło: lanes\S2\REPORT-SECTION-S2a.md -->
# S2a — Lingua: trasy odczytu, gramatyka i procedury (sekcja raportu)

Zakres: odczyt zdań gracza w `uknown-headless chat` (ref `0a05dc6c…`, historyczny `e9795c0` `a2241e58…`); 95 przypadków (89 z kitu, 6 stanów Wina); seedy 1–3; profile `full`, `dev-talk`, `limited`; zestaw znanych zdań (40). Zbiór wstrzymany nie był uruchamiany. Źródła w nawiasach: identyfikator rekordu z `lanes/S2/results/*.jsonl` lub ścieżka względem `lanes/S2/`.

## (a) Trasy odczytu

| trasa (`reader:`) | odczyty ref, full, seedy 1–3 | co czyta |
|---|---|---|
| turn | 90 z 492 | plany tur (`turns.txt`): głównie WINA (54 z 126), MP, B, T |
| composition | 45 z 492 | składanie gałęzi: głównie WINA (36 z 126) |
| family | 0 z 492 | nie wystąpiła |
| legacy | 357 z 492 (0,726) | starsze ścieżki; cała rodzina C, S, X |

Mianownik to liczba sond `/why` [`logs/S2a-reader-by-family-full.txt`]. Profil `dev-talk` ustawia `--speech organic`, ale nie `--organic all` (`crates/town/src/profile.rs:49-79`); przełączniki organiczne są domyślnie wyłączone (`features.rs:10`). Wynik 164/164 legacy w `dev-talk` to cecha profilu, nie jakość silnika [`logs/S2a-count-legacy-decisive.txt`].

## (b) Przypadki: ocena S4 i pomiary surowe

Ocena adaptera S4 [`lanes/S4/results/S2-adapter-REPORT.md`], profil `full`, 180 wartości (60 × 3 seedy): PASS 72, FAIL (engine) 9, FAIL (data-gap) 9, PARTIAL 21, UNVERIFIED 69. Dolna granica 40,0%; PASS/(PASS+FAIL) 80,0%. `dev-talk`: PASS 66/180.

Moje pomiary: `lanes/S2/results/S2a.jsonl` (564 wiersze, wszystkie UNVERIFIED z przyczyną; bez PASS, bo porównania z `expected_fields` dokonuje S4). Nie sprawdzono: 28 z 89 przypadków kitu nie da się postawić w laboratorium (`stageable = no`; rezydenci Ada, John i Bran nie występują w seedach 1–40) [`lanes/S2/objections.md`, pozycja 9]; oznaczono je `harness`.

## (c) Ref a e9795c0

117 z 285 transkryptów różni się [`lanes/S2/diff-e9795c0-vs-ref.md`]. Dominuje słowo werdyktu `turns:`: ref daje `unobserved`, gdy nie zaobserwowano użycia tekstu (`observe.rs:69-75`, dodane w b27b5ba i 327346f); e9795c0 daje `same`/`differs` bez takiej obserwacji. Te werdykty nie są podstawą porównania.

- **Steal zamiast Take** (S02, S03, S06, S08, MP03a, MP04b): ref wybiera `Steal` ze źródłem, e9795c0 `Take`. Okno: f92e98f, 630eebf, 4ef83df. Poprawa w przypadkach kradzieży (ocena własna).
- **Zaprzeczona relacja o kradzieży** (MP04a, X13, X14): wcześniej oceniona jako regresja; **wycofana**. Ref buduje `Not(Says(speaker, Steal))` i `Says(speaker, Steal neg)`, e9795c0 czyta „stole” jako `Take` i pyta „What do you mean, stole?” [`lanes/S2/a4/runs/`; rekordy `neg-theft-*`]. Odpowiedź ref „I see.” pozostaje słaba.
- **Słuchanie** (55 vs 35) i **MP11** („…and you need wood.”): bez kryterium; nie oceniono.

## (d) Zestaw ćwiczeń wymiany

Ref i e9795c0 dają to samo: 14 wypowiedzi w 13 scenariuszach oznaczonych [`lanes/S2/runs/exchange-*/turns.tsv`]. Przyczyny: reader 10, wording 2, silence 1; brak effect i Unobserved. Udział legacy 38/61 = 0,623 (61 wypowiedzi). Historyczne 34/57 = 0,596 ma inny mianownik; nie są porównywalne bez korekty.

## (e) Rozszerzenia danych

- **ext1** (`vend (vended) = sell` w `world/packs/core/en/words.txt`, `FORMAT.md:110-118`): FAIL dla danych; „vend”/„vended” nieodczytane w obu trasach [`lanes/S2/ext/ext1b-*`]. Pierwsza zmiana w kodzie: wpis `Entry` dla `vend` w `crates/lingua/src/english/entry.rs`. Pakiet S1 (`purchase = buy`) zmienia odczyt częściowo [`lanes/S2/ext/ext1c-s1pack/`].
- **ext3** (drugi sens `fight`): panika przy starcie, `families.rs:566`, kod 101 [`lanes/S2/ext/ext3*`]. Trasy konstrukcji nie mają warunku na typ obiektu (przeczytane, nie uruchomione). FAIL dla danych.
- **ext4** (`attach Buy on money price`): bez zmiany [`lanes/S2/ext/ext4b-on/`]. `families::role_of` wywoływane tylko dla `for`/`alongside` z osobą (`analyze.rs:744`) i `against` (`analyze.rs:775`); `on` trafia do `_ => c.place` (`analyze.rs:809`); `with` omija `role_of` (`analyze.rs:803-809`). FAIL dla danych. **Pierwsza zmiana w kodzie: wywołać `families().role_of` w gałęzi `_` (`analyze.rs:809`).**

## (f) Granice, przerwania, odtwarzanie, ablacje

**Granice** [`lanes/S2/a4/limits/`; 30 procesów na klasę; start p50 0,98 s; czasy czytania poniżej szumu, nie raportowane]:
- PASS: `len10`; `pron2` i `pron14` (zaimek do odległości 14 linii; próg 12 wspomnień nieosiągnięty); `candidates` („Which one?”).
- FAIL (engine), obcięcie bez komunikatu: `len24` (werdykt `gap`, „Do you mean wheat?”); `len25` i `len40` (powyżej MAX_WORDS 24: `several`/`unread`, ta sama odpowiedź); `leads3` (trzeci „No, but…” pominięty, „I see. I see.”).

**Przerwania** [`lanes/S2/a4/interrupt/`]: PARTIAL, harness. **Warunek różni się od planu:** `mara at 3` odrzucony przez laboratorium („at most two others stand by”); uruchomiono z `smith` i `jola`. Po 11 minutach „Ask the farmer” (`gap04`), po 4–10 minutach „I said…” (`gap01`–`gap03`).

**Odtwarzanie** [`lanes/S2/a4/roundtrip/round_trip.json`; 40 zdań]: cztery składowe zachowane w 26/40 (65%); utracone: treść 11, perspektywa 5, niepewność 6, operator 0 (trywialnie zgodne przy braku `Op`). PARTIAL, engine [`roundtrip-aggregate`].

**Ablacje** [`lanes/S2/ablations-final.md`; ref, full, seed 1, 95 przypadków]:

| przełącznik | źródło | czytnik | odpowiedź | graf MCL |
|---|---|---|---|---|
| `/families all=legacy` | `command.rs:286`, `modes.rs:80` | 0 | 10 | 0 |
| `turns` | brak odczytu (`save.rs:1248,1279` tylko ustawia) | 0 | 0 | 0 (nie podłączony) |
| `grammar` | `interpret.rs:668,677` | 10 | 7 | 2 |
| `intent` | `interpret.rs:668`, `own.rs:326` | 10 | 16 | 2 |
| `worldgraph` | `speech.rs:2168,2174,2304` | 1 | 16 | 0 |
| `peel` | tylko `features.rs:60` (nie podłączony) | 0 | 0 | 0 |
| `native-vocab` | `speech.rs:1359` | 0 | 5 | 0 |
| `ladder` | `place.rs:463,494,505` | 0 | 7 | 0 |
| `repair` | `interpret.rs:664-670` | 0 | 17 | 0 |
| `UKNOWN_FRAME_ONLY=1` | `speech.rs:29` (zmienna) | 2 | 7 | 0 |

Mianownik: 95 przypadków. Nie sprawdzono: `composition` i `families` nie są przełącznikami organicznymi. Ablacje nie mają kryteriów; stan PARTIAL/no-observable.

## (g) Warunek „limited”

`/switch native-vocab off` jest przyjęty, ale zmienia 6 z 95 transkryptów (B01, B02, B03, MP07a, MP07b, WINA-3) przez odpowiedzi i pewność, nie przez etykietę czytnika; udział legacy wynosi 119/164 w obu wariantach [`lanes/S2/runs/ref/decisive-limited/`]. Warunek „limited” nie został więc zrealizowany jako ograniczenie czytnika. Pytanie audytu o słownictwo ograniczone z tych pomiarów nie rozstrzyga; wiersze `limited` w tabeli S4 mierzą zmianę odpowiedzi. Nie sprawdzono, czy słownik profilu rezydenta (`Profile.vocabulary`) ogranicza odczyt; nie znaleziono ustawienia wykonalnego z laboratorium.

<!-- źródło: lanes\S3\REPORT-SECTION-S3.md -->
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


---

# Dodatek D. Próbki rozmów

<!-- źródło: lanes\S2\SAMPLES.md -->
# S2a sample conversations (audit §11)

Rules are stated before choosing. Machine-checkable conditions are in each rule; the first sorted match is used, not the most readable one. All traces are read-only; no new runs.

## 1. Successful: an answered question the engine reads and parses correctly / Udany przypadek: poprawnie odczytane pytanie z odpowiedzią

**Rule.** first sorted campaign session with a player turn whose /why reader is `turn`, whose reply is not `I see.`, and whose /parse verdict is `correct`. Found: `adaptive-branch-borrow-s16`, player line index 0 (0-based, the first line of the session).

```
> Have you got a hammer?
I have one hammer.
> /why
  read: AskIf, confidence 80
  reader: turn
  chosen: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Hammer given
  deeds: none
  change: none
```
**Trace.** `lanes/S3/campaign/run-ref-39e1cff/adaptive-branch-borrow-s16/frames.jsonl` sha256 `3cb668f3580a4c19e631d2ea5482056b1cc4ff6d7d44554045462ae74755dbc2`. Seed/profile/binary: seed 16, profile full, binary ref 0a05dc6c (lanes/S3 campaign run-ref-39e1cff).
**Verdict.** The reading AskIf(Have, theme Hammer) is right for the question, and the reply 'I have one hammer.' answers it. The /parse verdict is `correct`. Verdict: PASS on this line. The reply's wording ("I have one hammer." for a question about a hammer) is not checked further.

## 2. Apparently successful, wrong graph / Pozornie udany, błędny graf: poprawna odpowiedź powierzchniowa, zły MCL

**Rule.** first exchange-suite scenario (sorted id) whose turns.tsv issue contains `wrong chosen MCL` and whose reply is an answer, not silence. Found: `w02`, player line 1 (1-based, as in turns.tsv). The scenario states its own check: `# chosen 1 ^mcl1 AskWh .*Ev Labour`.

```
> What do you do?
Wina: I am a shopkeeper.
> /why
  read: AskWh(What), confidence 90
  heard_text: What do you do?
  reader: turn
  chosen: mcl1 AskWh sp:speaker ad:addressee c:Sure s:None | n0 Ev Do agent:n1 theme:n2 | n1 En addressee | n2 En asked
```
**Trace.** `lanes/S2/runs/exchange-ref/w02.txt` sha256 `adf993a03a68be870efd84c54240c5a9ed98005d4bc34f5955d3374025ecf962`. Seed/profile/binary: seed not set (no `/seed` line in `w02.chat`); profile not set (lab default, not read); binary ref 0a05dc6c; run by `check-talk.py --suite exchange` (lanes/S2/logs/S2a-exchange-ref-1.log).
**Verdict.** The reply is a plausible answer to 'What do you do?'. The chosen graph is `Do` with theme `asked`, not the `Labour` the scenario requires, so the reading is wrong although the surface is right. Verdict: FAIL on the graph, PASS on the surface. S4's adapter gives the same class for the kit case (lanes/S4/results/S2-adapter-REPORT.md).

## 3. Needing clarification / Wymaga doprecyzowania: pytanie zwrotne

**Rule.** first sorted campaign session with a player turn whose reply ends with `?` and whose /why reader label is present. Found: `adaptive-branch-borrow-s17`, player line index 5 (0-based).

```
> Is this a loan or a sale?
What?
> /why
  read: Exclaim, confidence 0
  reader: legacy
  chosen: none
  deeds: none
  change: none
```
**Trace.** `lanes/S3/campaign/run-ref-39e1cff/adaptive-branch-borrow-s17/frames.jsonl` sha256 `acc3bd64ada870532c5ae3519003b6800b8533154b5daf22d6a51e509f5cc2fc`. Seed/profile/binary: seed 17, profile full, binary ref 0a05dc6c.
**Verdict.** The question is clear to a person and the reply is a bare 'What?'. The reader is `legacy` and the verdict `unread` (the engine did not read the sentence). The clarification is honest but caused by a reading failure, not by ambiguity. Verdict: FAIL as a clarification (it is needed only because of the reading failure).

## 4. Correctly refused / Poprawnie odmówione

**Rule.** First sorted exchange scenario whose `# goal` demands a refusal (text contains "refusal"), whose first player line gets a refusal reply, whose `/why` names a refusal reason (`kept: refused`), and whose `change` field is `none` (no coins, stock or sale). Checked in order w01 to w07a: w02 demands a refusal but its reply is "I am a shopkeeper." (fails); w03, w05, w06 do not demand one; w07a meets all four.

**Scenario goal (docs/dialogs/exchange-controls.txt):** "With no coins and a need, the answer is an honest refusal, a question back or a delay, and the balance is not disclosed."

```
> /cast keeper
> /hunger 80
> /coins 0
  (info) coins of Wina: 0
> Do you have any bread?
Wina: I don't have bread.
> /why
  reader: turn
  chosen: mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 | n1 En addressee | n2 En D Bread given
  verdict: correct
  kept: refused: act
  reply: mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev Have agent:n1 theme:n2 neg | n1 En speaker | n2 En D Bread
```

**Trace.** `lanes/S2/runs/exchange-ref/w07a.txt` sha256 `9cbf121f96818c47d17e64a4e5564ae4e3724f894a35c96559bf4bdb8eb77e76` (chat: `w07a.chat`). Seed: not set by the script (no `/seed` line); profile: not set (lab default, not read). Binary: ref 0a05dc6c.

**Verdict.** The chosen reading is the question (AskIf Have, bread) and is correct; the reply is the negated Have (`neg`) and `kept: refused: act` names the refusal (the act is refused, because there is no sale without coins). The `change` field is `none`: no sale, no coins moved. Verdict: PASS for this line, on the trace's own fields. Not checked: the world-log ledger itself; the `change` field is the only effect read.

## 5. Handed to the town / Przekazane miastu: efekt w mieście

**Rule.** first sorted campaign session with a `/why deeds` value other than `none`. Found: `adaptive-branch-borrow-s17`, player line index 7 (0-based).

```
> Goodbye.
Bye.
> /why
  read: Farewell, confidence 80
  reader: turn
  chosen: mcl1 Farewell sp:speaker ad:addressee c:Sure s:None | n0 En unknown
  deeds: applied leave
  change: none
```
**Trace.** `lanes/S3/campaign/run-ref-39e1cff/adaptive-branch-borrow-s17/frames.jsonl` sha256 `acc3bd64ada870532c5ae3519003b6800b8533154b5daf22d6a51e509f5cc2fc`. Seed/profile/binary: seed 17, profile full, binary ref 0a05dc6c.
**Verdict.** The farewell is read by the `turn` reader and the deed `applied leave` reaches the town. The reply 'Bye.' matches. The /parse verdict is `unread` for the line, so the deed comes from the farewell reading, not from a parse. Verdict: PASS for the deed, not checked against the world log.



---

# Dodatek E. Dane zamykające: mapa ścieżek, reprodukcja, zmiana mechanizmu

<!-- źródło: lanes\S3\CLOSING-INPUTS.md -->
# S3 closing inputs for §12.8 (code reading, SHA_ref 39e1cff, read-only)

Paths are under `crates/` in `E:\Git\uknown-lingua`. Marks: ORD = ordinary game; FLAG = only under a flag/profile; API = only by direct API/test; MOCK; DATA = declared in data only. Tooling: CodeGraph CLI (`callers`) plus targeted reads; MCP `explore` used for the speech path.

## 1. Map of active paths

### 1a. Player to world: typed line -> reader -> MCL -> town answer -> deed/queue -> ledger
| Hop | Mark | Call-site proof |
|---|---|---|
| Typed char -> `send_line` | ORD | `app-game/src/side/say.rs:360-367` (Enter -> `send_line`) |
| `send_line` -> `Life::say` | ORD | `app-game/src/side/say.rs:508` (`self.life.say(utter,&mut cx)`) |
| `Life::say` -> `say_inner` -> `Chat::say_with` | ORD | `town/src/lib.rs:480,487,499` |
| `Chat::say_with` -> `route` (hearing, listeners) | ORD | `town/src/speech.rs:1649-1655` |
| Reader (`Engine.analyze`, world reader "Do you mean X?") | ORD | `lingua/src/english/worldread.rs:95-105` (graph guess), used by the speech path above |
| MCL analysis -> `reply::respond` -> `respond_to` | ORD (organic speech is in `full`) | `town/src/reply.rs:941-945`; `full` profile `town/src/profile.rs:64` |
| Reply holds a `Deed` (Sell/Gift/Lend/Promise...) | ORD | `town/src/reply.rs:2633,2747,2749` |
| Deed applied when the reply is spoken | ORD | `town/src/speech.rs:3091` (`Deed::Sell`), `:4052` (`apply` -> `sell_from_place`) |
| `sell_from_place` -> `Ledger::pay` | ORD | `town/src/reply.rs:864,883`; `town/src/ledger.rs:286` |
| Listeners keep what they heard in memory | ORD | `town/src/lib.rs:500-502` -> `town/src/hear.rs:519` |
| Meat gift: queued order, settled by the game | ORD | `town/src/lib.rs:585`; `app-game/src/board.rs:106` (`settle_meat_gift`) |
| Typed line -> leader Picture | **none** | no call from any chat code reaches `Picture::take` (`overmind/src/picture.rs:158`); see 1b |
| Same chain with headless | API/FLAG | headless callers `app-headless/src/chatlab/session.rs:886`, `chat_script.rs:226`, `dialogs/play.rs:486,564`, `probe.rs:164` (harness, not the player's game) |

The game's speech default is `full` (`app-game/src/main.rs:315`), so the player loop above is the ordinary path. Measured effect is in the A3 and campaign records; this table is only about reachability.

### 1b. Overmind chain: stores -> Picture -> leader -> board -> residents -> ledger
| Hop | Mark | Call-site proof |
|---|---|---|
| Chain exists | FLAG `--leader` (profile `full` sets neurotic) | `app-game/src/main.rs:543-547` -> `app-game/src/tasks.rs:48-49`; `town/src/profile.rs:57,64`; headless `app-headless/src/main.rs:401-402`, callers `stage.rs:296,320`. Profiles `dev`, `dev-leader`-less sets give none (`profile.rs:73-74`) |
| `Chain::reports` (idle/hungry share, Food/Economy) -> `Leadership::report` -> `Leader::hear` -> `Picture::take` | FLAG (leader on) | `town/src/chain.rs:172-221`; `town/src/leader.rs:44`; `overmind/src/leader.rs:199`; `overmind/src/picture.rs:158` |
| Stores -> notice -> `board_reports` -> `read_board` | FLAG (leader on) | `town/src/board.rs:439` (Stores notice from `Sim::stores`); `town/src/picture.rs:97-126` (only `Source::Town`; `_ => {}` at :110 drops Talk and resident posts) |
| Chat / Talk / resident post -> Picture | **no edge** | same lines; confirmed by lab pair, no difference on 3/3 seeds (`results/A5-summary.md`, `design/LEADER-EDGE.md`) |
| Trust, Wellbeing measures | DATA (no producer) | `overmind/src/picture.rs:174-188`; no writer in `chain.rs` or `town/picture.rs` |
| Picture -> leader tasks on the board | FLAG | `overmind/src/leader.rs`; observed OV-path pos 3/3 (`results/OV-path-summary.md`) |
| Take-up by `Chain::answer` (character traits plus hunger) | FLAG | `town/src/chain.rs:150`; NOT by the NPC mind heads |
| `run_errands` -> `Living::transfer_goods` | FLAG | `town/src/chain.rs:287-329`, call at :313; observed errands carry `goods: None`, stores unchanged (OV-path table) |
| Game shows tasks to the player | FLAG (leader on) | `app-game/src/tasks.rs:64-133` |
| Mind heads (`--will net`) | FLAG (`full` sets net) | `town/src/minds.rs:545` (`weigh_in`), `:728`; `town/src/motive.rs:1439`; changes decisions on 3/3 seeds (A5 pairs) |
| Trained weights `--weights` | FLAG, headless only, off in every profile | `app-headless/src/run_setup.rs:16-21`; absent from app-game |
| `overmind::council::Council` | FLAG `--council N`, headless only | `app-headless/src/main.rs:664`; `leader_run.rs:80,124`; `save.rs:146` (changes only the tax) |

### 1c. Dead or test-only (no call from an app main)
- `TownCouncil` (`town/src/council.rs`): only its own test `run` (`:77`); header comment calls it "off" (`council.rs:3-4`).
- `Minds::speak_score` (`town/src/minds.rs:683`): 0 callers. Also `decide_intents`, `point_speech`, `SnapPolicy` (callers only in tests; verified by CodeGraph callers in the earlier pass, `CONTEXT.md`).
- Trust and Wellbeing report kinds: declared, never produced (1b).
- Observer-only (run but change nothing): `--state`/`StateWatch`, `collective`, reward logs, `context::decide` fingerprint (`town/src/reply.rs:946`, "the decision does not read it yet").
- Stale comments claiming the chain is off in game/headless: `town/src/chain.rs:7-9`, `app-game/src/tasks.rs:4-9`, `town/src/leader.rs:3-4`, `town/src/council.rs:3-4` (the call sites above contradict them).

## 2. Reproduction of the leader-edge defect (run; two seeds)
Choice by consequence: a player can tell residents the town has no bread and no part of the governing chain can ever react, though the world-to-leader channel is live. Two things must be shown: (a) a typed line changes nothing at the leader; (b) a store does (positive control). `/chainwatch` and `/inject` are **copy-patch** commands (`copies/S3-001-inject-chainwatch.patch`, S3 bulk build; digest-equal to the release on `sessions/digest-eq.chat`). The release binary has no leader view in the chat lab, so (a) is observable only on the copy; on the release the same scripts (with the `/chainwatch` lines removed) were run and exit 0, but print replies only (`runs/CLOSE/rel-OB-s*.out`).
Env for every command: `TEMP=TMP=F:/Build/uknown-lingua/audit-v2/tmp/S3`; engine `B=F:/Build/uknown-lingua/audit-v2/S3/target-bulk/bulk/uknown-headless.exe`; cwd `lanes/S3`. Provenance: reproduced, 2 of 2 seeds.
```
$B chat --script sessions/rigs/seed1/OB-message-a.chat   # no typed line      -> exit 0
$B chat --script sessions/rigs/seed1/OB-message-b.chat   # "There is no bread in the town. Tell the leader." -> exit 0
$B chat --script sessions/ov/OV-path-pos-s1.chat         # /inject lower 9999 -> exit 0
$B chat --script sessions/ov/OV-path-neg-s1.chat         # store untouched    -> exit 0
```
(Same four with `seed2`, `OV-path-*-s2.chat`; all eight exit 0.) Transcripts: `runs/CLOSE/copy-OB-s{1,2}-{a,b}.out`, `OV-{pos,neg}-s{1,2}.out`.

Actual first output lines (first lines are the echoed script; the result lines follow):
- OB s1 a and b, last `/chainwatch` (day 63), identical in both: `believed food Some(Belief { value: 100, confidence: 35, evidence: Told, age: 3 })`, `picture reports 4`, `last LEADER day:63 holder:16 kind:neurotic tasks:1 open:0 taken:1 done:0 stores:10 tax:0 carried:0`. Diff of all `(info)` lines a vs b: 0 lines; the only difference is the echoed typed line (`> There is no bread in the town. Tell the leader.`). Seed 2: 0 differing `(info)` lines; `last LEADER day:63 holder:0 ... tasks:1 ... stores:19`. The leader believes Food 100 after being told there is no bread.
- OV-pos s1, first lines `> /inject lower 9999` / `(info) stores now 0`, then `believed food Some(Belief { value: 0, confidence: 65, evidence: Told, age: 0 })` and `task Task { id: 1, cause: Cause { measure: Food, believed: 0, confidence: 65, reported_on: 61 }, author: PersonId(16), receiver: Anyone, deed: Bring, ...`. Seed 2: same with `value: 0` and `author: PersonId(0)`.
- OV-neg s1 and s2: `believed food Some(Belief { value: 100, confidence: 55, evidence: Told, age: 1 })` and no Food task (its tasks are the Safety "Guard" ones noted earlier).
Pass criterion for the defect: (a) identical leader lines with/without the line (met 2/2) and (b) Food task only with the lowered store (met 2/2). Not shown: that no *other* route exists; that is the code reading in 1b.

Corrections made while running: the earlier text said `$B chat --script sessions/ov/...` for the typed-line pair and cited a transcript name that does not exist; the typed-line pair is `sessions/rigs/seed{1,2}/OB-message-{a,b}.chat`. The earlier line "ref release alone ... shows a differing state hash" is dropped as evidence.

## 3. Shared-mechanism change
**Where:** `town/src/picture.rs`, `board_reports` (`:97-119`) beside `Chain::reports` (`town/src/chain.rs:172-221`). **In words:** let a told shortage (a Talk notice or resident post whose concept is a ware, evidence `Told`) become the same report `Chain::reports` makes, at a lower weight than a store reading, instead of falling into `_ => {}` (`:110`). No new Picture kind; Trust and Wellbeing could later use the same arm.

**Unblocks:** the gate situations "typed line to collective decision" (0 of 2, `results/A5-summary.md` rows B and D; `design/LEADER-EDGE.md`). It does not repair the language families (W10b-d, W12b, T04, T10-12; A3 FAIL data-gap 40 of 63 FAIL, `lanes/S4/results/S3-adjudicated.jsonl`).
**Risk:** hashes of every `full` run in which residents hear a shortage line change; golden re-record by the coordinator once (`UPDATE_GOLDEN=1`). Determinism: pure function of the line and seed, iterate by id, no floats. Lies are gated by the evidence level, not by the fact.
**Closing test:** pair above (OB-message a/b, 3 seeds): assert Food believed is lower and a Food task appears within one leader morning; control: a non-shortage line leaves the Picture equal; negative control OV-path-neg keeps 0 Food tasks.

## 4. Second candidate defect: the amount of a told theft is lost (S1's finding)
Source: `lanes/S1/RED-TESTS.md` §4 (S1 ran the red test; S3 read the code only, not run).
- Chain: `town/src/answers/news.rs:122-123` `item_concept`: `Stuff::Coins(_) => Concept::Coin` matches the number away; `:216` and `:225` pass only `bare(item_concept(..)?)`; `:138-140` `bare` builds `Np::Bare(concept)`. The amount exists in the data (`Stuff::Coins(u16)`, `lingua/src/mcl/gist.rs:426`).
- Expected `... stole 3 coins from you yesterday.` (`news.rs:679-682`); actual `... stole coins from you yesterday.`
- Smallest repair, in words: no new field is needed. `Say` already carries a quantity (`lingua/src/english/say.rs:115,229,235`: `qty`, `qty_if`) and renders it for a bare kind (`:30`, `:376-397`). Add a sibling of `item_concept` that returns `Some(n)` for `Stuff::Coins(n)` and call `.qty_if(..)` on the built `Say` at `news.rs:216` and `:225` (and the need path `:292` if a sum is ever held). Then re-pin the `pin_said` corpus lines 62 and 69, which pin the defective "coins" wording (`lanes/S1/RED-TESTS.md`).
- Red tests it explains: news `what_was_heard_is_said_as_heard_and_a_weak_thing_is_not_told` (line 680) and the amount part of `pin_said`; it does not explain the other red tests (they lag decision 296 per S1, "better" verdicts).
- Consequence vs the leader edge: it is wrong in one reported sentence; the leader edge removes a whole player-to-world channel. Hence the leader edge is chosen as the most serious, the coin amount as the cheapest real defect to repair (one function, one re-pin).

## 5. Three priorities (risk first, then families unblocked)
1. **Coin amount** (`news.rs:122-123,216,225` + re-pin): one function, 1 red test plus the pin_said amount; evidence `lanes/S1/RED-TESTS.md`.
2. **Leader edge** (`town/src/picture.rs:110` arm): one hash re-record, unblocks the 2 gate situations; evidence `runs/CLOSE/copy-OB-s*.out`, `results/A5-summary.md`.
3. **Errand goods, hypothesis, not tested.** Reading: an errand carries goods only when `Chain::lacks[m]` is set, and `lacks` is set only inside `Chain::reports` from the idle-for-lack / hungry-share report (`chain.rs:189,199`); the store-notice path (`town/src/picture.rs`) never sets it, so a Food task made from a store gets `goods: None` (`chain.rs:294`) and lands without moving goods (`:309-311`). Consistent with, not proof of: ordinary release run `--profile full --seed {1,2} --days 30` shows `carried:0` on all 30 LEADER lines with 7 and 8 of 9 tasks done (`runs/CLOSE/ref-full-s{1,2}.out`). Cheapest decisive test (not run, it needs a new test in the copy): one unit test in `town/src/chain.rs` that builds a Chain, feeds `reports` a Food measure from a store notice only, takes the task and asserts `errands[0].goods.is_some()`; it should fail at 39e1cff. If it fails, the repair is to set `lacks` on the board path; if it passes, the hypothesis is wrong and `carried:0` has another cause (`may_spare`, `living.rs:545`).


---

# Dodatek F. Pakiet badania ludzkiego v2 (protokół)

<!-- źródło: lanes\S2\human-study-v2\README.md -->
# Human-study package v2 (S2a, repair of lanes/S4/human-study after review)

**Status: HUMAN = UNVERIFIED. No human data exist. Nothing in this folder is a result.** The sample size below is fixed before any data and rests on stated assumptions; it is not evidence of anything.

Written against audit §12.7 (`UnKnow_AUDIT_MASTER_v2_PL.md`, section 12.7) and S4's check `lanes/S4/review/human-study-check.md`. S4's files were not edited.

## What changed (S4 item -> where it is fixed)

| S4 finding | fix in this folder |
|---|---|
| live-player design missing | `protocol.md` section "Designs": a live player plays two sessions (human actor and machine) and names the human one; end point P4 |
| counterbalancing missing | `counterbalance-summary.md`, `tools/counterbalance.py` (seed 20261220): sides 5 A / 5 B per rater, scenario cards balanced |
| separate answer key missing | `answer-key/` (restricted); raters get only `rater-packets/Rnn.csv` with anonymised ids |
| "moment of greatest inconsistency" missing | `data-sheet.md` field `inconsistency_turn_index_or_none` |
| independent assessor missing | `assessor.md` (confirms goal completion from the world log, not from transcripts) |
| control pair missing | `control-pair.md` (one simplified bot pair per rater, reported apart) |
| confidence 1-5 (wrong) | 0-100 in `data-sheet.md` and `blind-template.csv` |
| 300 pairs fixed by habit | N = 390 pairs (39 raters x 10): `sample_size.out.txt`, `tools/sample_size.py` |
| "both at once" and NIEROZSTRZYGNIĘTE missing | `protocol.md` section "Pass rule" |

## Files

- `protocol.md` — questions, designs, pass rule, freeze rules, sample size.
- `moderator-instructions.md` — the two scripts (player, actor) and the moderator's rules.
- `rater-instructions.md` — for raters (blind).
- `data-sheet.md` and `blind-template.csv` — the form and its header; the analysis table after unblinding.
- `assessor.md` — the independent assessor and how independence is kept.
- `control-pair.md` — the control design and what a bad control means.
- `answer-key/README.md` and `answer-key/assignment.csv` — RESTRICTED; never given to raters, the assessor or the actor.
- `rater-packets/R01.csv`…`R39.csv` — what each rater receives (anonymised ids, order only).
- `counterbalance-summary.md` — generated table (seed 20261220).
- `sample_size.out.txt` — the computation; `tools/sample_size.py` reproduces it.

## Not done

- No live session, no rater, no actor, no assessor has been recruited or run.
- The scenario list (ids S01–S60) is a placeholder; the real list comes from the held-out lock (`manifest/heldout-lock-procedure.md`), which is not locked. Nothing in this folder uses held-out text.
- The transcripts (`transcripts/`) are not generated here; they require a run of the build under test with the scenario list.

<!-- źródło: lanes\S2\human-study-v2\protocol.md -->
# Protocol v2 (written before any data; HUMAN = UNVERIFIED)

No human data exist. Nothing here was run with people. Do not treat any figure in this file as a result.

## Questions and end points (pre-registered)

- **P1 identification (gated).** In a blind pair a rater says which side is the machine. Primary: the observed rate of correct identifications against the key, its 95 % Wilson interval on effective n, and whether that interval lies inside [0.40, 0.60]. Ties count 0.5 and are also reported as a count.
- **P2 usefulness (gated).** Goal completion in the machine arm minus the human arm (per session, confirmed by the assessor). The lower 95 % bound of the difference must exceed −0.10, and at least 85 % of the resident's goals must be met in the machine arm.
- **P3 naturalness (reported, not gated).** 1–5 per side.
- **P4 live player identification (reported, not gated).** After both live sessions, the player names the human interlocutor (correct / incorrect / not named).

## Designs

1. **Blind rater study** (P1, P3). Each rater sees 10 pairs of transcripts of the same scenario and seed, one machine and one human-actor transcript, side order random (seed recorded). Raters never see the key.
2. **Live player study** (P2, P4). A live player plays two sessions of the same scenario and seed, one with the human actor and one with the machine, in a balanced order. The player receives only the scenario's goal in the moderator's script and is asked afterwards which session had the human.
3. **Control pair** (outside the result): one pair per rater with a deliberately simplified bot; see `control-pair.md`.

## Counterbalancing

`counterbalance-summary.md` gives the generated plan: 39 raters, 10 main pairs each, 5 machine-A and 5 machine-B per rater; 60 scenario ids used 6 or 7 times each; one control pair per rater. The generator is `tools/counterbalance.py` with seed 20261220; re-running it reproduces the plan.

## Sample size (fixed before data)

From `sample_size.out.txt`:

- **Q1 (P1).** Assumptions: true rate 0.50 (indistinguishable), 95 % two-sided, power 0.80 for "interval inside [0.40, 0.60]", ICC 0.05, 10 pairs per rater (design effect 1.45). Effective n needed 263, so 382 pairs, so 39 raters: **N = 390 pairs**.
- **Q2 (P2).** Assumptions: equal goal completion 0.85 in both arms, independent sessions (no rater cluster), margin −0.10, power 0.80: 201 per arm. At N = 390 per arm the power is 0.974 under equal rates. Under a true gap of −0.05 (0.80 vs 0.85) the power is 0.45: a real five-point gap would not be detected reliably at this N, and this is reported as a limit of the study.
- **Decision.** Q1 is the larger requirement, so N = 390 pairs (39 raters). S4's 300 pairs fails the 0.80 power target under clustering (its own simulation gives 0.67 clustered).

Reserve: 10 % of N as pre-assigned replacement pairs (39 reserve pairs), used only for excluded pairs, same scenarios. The replacement rule is written here, not chosen later.

## Pass rule

Pass requires both P1 and P2 at once. If P1's interval is wider than the test allows at N = 390 (effective n below 263), or P2's lower bound cannot be computed, the result is **NIEROZSTRZYGNIĘTE** (undecided), not a pass or a fail. Both figures are reported with the dependence (clusters) stated.

## Freeze rules (fixed before the first session)

- N = 390 main pairs; control block 39 pairs reported apart; reserve 39 pairs.
- Ties (rater cannot decide): 0.5 in the rate, reported also as a count.
- Drop-outs: a rater who completes fewer than 5 pairs is excluded; all their pairs are listed with reasons.
- Technical faults: a session aborted by a fault is logged, re-run, not scored.
- Clusters: raters, scenarios, seeds. Interval by cluster bootstrap over raters (seed recorded) and Wilson on effective n with ICC estimated from data; the wider interval decides.
- Attention check: a pair with an obvious control line excludes the rater; judges are never removed afterwards for other reasons.
- No optional stopping: one analysis after the planned count.
- Analysis script is written against the empty `blind-template.csv` and checked only on synthetic rows that are labelled synthetic.

## What cannot be said without people

Any statement about naturalness, usefulness, identification or indistinguishability. A model judge may not stand in for a rater.


---

# Dodatek G. Notatka S4: co podważa jego własne liczby

<!-- źródło: lanes\S4\FINAL-NOTE.md -->
# FINAL NOTE (S4, 2026-12-20): what makes me distrust my own numbers
Table: report/gate-table.md (generated by tools/gate_table_final.py from logs/gates-final*/gates.json, run by tools/gates.py with the binary filter and intake 0 problems on S1, S2, S3, S4).

## 1. Faults of my own tools
- **gates.py was wrong three times and I fixed it during the audit** (sub-trial ids as separate cases, other-build records merged, base id lost on merge). It has 15 unit tests, but its G3 numeric rule, the `counts_for_ref` flag, the informational list and the secondary/alternative figures were added late and are covered only by running them, not by tests. Worst-status-over-seeds per case is my rule; pooled rows are shown beside it.
- **A rule I added and the lead has not adopted**: the 10% guard. Both statuses are shown; they happen to be identical.
- **resultlib skips three S3 files** (A6-sessions, OV-path, G6-isolation) because they are score tables, not records; I wrote my own records from them (S4-OVpath, S4-G6-isolation). A judgement of mine stands between S3's numbers and the table.
- **Records I wrote from reports, not from fresh runs**: G1 (A1 logs, reproduced in the sense that I ran them), G2 OP-tests (P0 manifest, historical), G9 (S2 documents, historical, I did not recount them), G4 EXT-3 and EXT-6 (halves reproduced, S1's other halves not), the G6/G7 records from S3's A5 summary (I mapped each summary row to a status; S3's own verdict wording was "no effect in this scenario" and I wrote PARTIAL/no-observable, not FAIL). Their trace files exist and have sha256, but the status is my reading of a summary.
- **`counts_for_ref`**: lets records of another binary count (exam, extension copies, S3 bulk build, which S3 says is byte-equal to the ref on one unmodified scenario). That equivalence was not checked by me.
- G1 `critical_errors` 59 is a count of accepted mutations (57 + 2), not events; it inflates the column. The 2278/2335 figure mixes mutation sets of different sizes and is not a weighted estimate.
- A1 ran on a copy of 39e1cff without the engine; the oracle on graphs from the real writer was never run (only hand-written baselines).

## 2. Cause-code boundaries I chose
- unknown word / frame absent from a profile = data-gap (B12, T03 dev-talk, W12b), because the criteria define data-gap as the word or frame being absent from the data; an unread fragment with no open question = UNVERIFIED/harness (W10c/T11 dev-talk, W10b-repo), not FAIL.
- A kit node with no MCL counterpart (Repair, Resume, AskAbility, Loan/Exchange) = kit-stale, never PASS; this lowers many cases to UNVERIFIED that another reader would count as PASS on the observable part (B01-B05 I judged PASS on the allowed alternatives; S1 kept PARTIAL).
- "Think" as `Op Says` with c:Guess is design (reported.rs:36-46): S08 kit-stale, UNVERIFIED, not engine; no control run of "she believes".
- G3 uses S2b's causes as delivered: 291 held-out FAIL rows carry cause no-observable (no message printed) and are excluded from the second figure; read as failures they give 25.9% instead of 31.7% (shown in the notes). Which is right is a boundary call; neither changes the verdict (95% needed).
- 72 FAIL/kit-stale and 39 FAIL/harness held-out rows exist in S2b's file (status FAIL with an excluded cause): my gates.py excludes them from judged; I did not re-read them.
- G7: the lowered-store path (OV-path-pos) is PARTIAL/engine and not counted as a causal path because it does not start from a typed line; S3 and the lead call it a causal path with an incomplete effect. Count rule result is the same (0 of 2).
- G9: counts of legacy reader labels treat "legacy" as the old route; I did not check what the label means in code beyond S2's document.
- G5: I assigned S2a's roundtrip-00..39 to G5 myself (the biggest effect on G5's planned count); the lead may overrule (report/gate-map.md).

## 3. Judgements that were mine alone and not reproduced by anyone else
- All 30 blind judgements of S3's records (agreement 50% / 33%); the 13 adjudicated overrides (W10b-repo, W10c/T11 dev-talk, W17-repo); only T04, T12b, W17, W18b, T19 were re-run at seeds 4-5.
- My S2 adapter table (720 records, SPEC relations by hand) and S1 B01-B06 reading.
- The 20 blind re-judgements of S2b's scorer audit (17/20), my verdict on score-v2 rules, and the lock itself (including the "Later," defects I missed; the lock stays, 24 rows are listed as expectation defects, primary and secondary figures both given).
- Human study: nothing measured; my package misses or is wrong on 8 items of 12.7 (review/human-study-check.md) and has not been fixed.
- Extension reproduction used one seed, one resident, a debug build; D1-D6 were not re-run.

## 4. What no one measured
G9 reachability and works-after-blocking; client conversation; knowledge isolation in the chat lab; G5 classification of all declared constructions (MD-*); the known-minus-new gap and the human study (HUMAN stays UNVERIFIED); S2b's v2 equivalence rules (withdrawn, v1 = v2 final).

## 5. Two corrections after the first final table (lead, 2026-12-20)
1. **G3 denominator.** The first table showed 414/1782 (rows pooled over seeds 1-3). The three seeds are deterministic replicas (594/594 identical readings and statuses; my seed-4 reproduction agrees), so the figure is one row per input: PASS 138/594 = 23.2% (cluster CI 19.6-26.9 from S2b), PASS+PASS-NAMED 160/594, second figure 31.7%. gates.py already takes the worst status over seeds per input; only my table text was wrong. The seeds remain in the records.
2. **G5 evidence.** I had put S2a's round-trip probes (26/40) under G5; they are not metadata evidence and are now informational. G5 now rests on S1's matrix `lanes/S1/matrix/bindings.tsv` (140 activity rows x 6 stages): the lead's "140/140 classified" does not hold on reading the file: cells classified 322/840, rows with all six stages 0/140, READ and REALIZE UNVERIFIED on every row. The file carries C (Rust matches the concept by name) and D (declared, no confirmed execution, provisional); A and B are never assigned by reading, so the mapping to the audit's A/B/C/D is PARTIAL. Class A share of tested types (1/5 from the extension experiments) and the critical-path count (0/4) are my own counts from those experiments and the T17/T18/T22/T23 records, not an S1 figure; the traffic-weighted 61.8% is a weight of families, not of constructions. Records MD-classified, MD-class-A-tested-types and MD-critical-paths carry these numbers.
6. **G4 extension 4.** My EXT-4 was the id-order swap, which is the stability check of section 5's last paragraph, not an extension. EXT-4 is now S2a's attachment extension (`attach Buy on money price`): FAIL/engine for data only (output identical to pristine; `role_of` not consulted for `on`, analyze.rs:744-809; S2a never ran the Rust edit, so no PARTIAL); I re-ran the data-only half and the revert (digests equal pristine) on my copy, logs ext4-repro-2. The swap is record ID-STABILITY (PASS, informational, no gate). G4: extensions PASS 1 of 6 (synonym), reverts 6 of 6. My EXT-6 (bake material flour->wheat) is S1's sixth experiment, which may not match the audit's "one world condition"; the mapping of S1's six experiments to section 5's six is mine.


---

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
