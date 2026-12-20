# Plan wykonawczy: uzupełnienie Z19–Z26 (graf świata v5)

> **Nieaktualne od 2026-12-19.** Ten plan opisuje wcześniejszy format plików i wcześniejszą wersję gry. Obowiązuje [WIRING.md](WIRING.md), a format plików jest w [world/FORMAT.md](../world/FORMAT.md). Tekst zostaje jako zapis pierwszego zamysłu.

Ten plik dopisuje osiem pakietów do `PLAN-WYKONAWCZY-lingua-v4.md`. Obowiązują te same reguły co tam: tylko dopisywanie do enumów i tabel, nowe przełączniki na końcu `Organic::NAMES`, przy wyłączonych przełącznikach żaden golden ani hash się nie zmienia, miejsca niepewne są oznaczone [ZWERYFIKUJ], a raport z PR jest według szablonu z planu v4.

Specyfikacja algorytmów jest w `docs/SPEC-graf-v5.md`. Oczekiwane wyniki są w `crates/worldgraph/tests/golden/`. Dane do przeniesienia leżą w `world/`.

## Przydział i fale

| fala | S1 (Sonnet, medium) | S2 (Sonnet, medium) | H1 (Haiku, high) | H2 (Haiku, high) | H3 (Haiku, high) |
|---|---|---|---|---|---|
| 5 | Z19 crate worldgraph | Z20 egzemplarze | Z26a zrzut JSON | Z24a skale i Check (czyste funkcje) | Z22a leksykon i describe |
| 6 | Z21 ramy | Z23 nakładka w know | Z25 ceny | Z24b korekty i zaufanie | Z22b understand i round-trip |
| 7 | wpięcie w MCL i reply | plotki na nakładce | Z26b makieta czyta JSON | scenariusze v5 | pary mylone i uzupełnienie cech |

Fala 5 startuje po fali 4 z planu v4. Zależy od Z3 (MCL v3 z `Ent::Kind`), Z5 (`Basis`) i Z8 (`plausible.rs`). Z24 rozszerza Z8, a nie powtarza go.

Właściciele plików: `crates/worldgraph/*` ma S1. `town/src/instances.rs` i `know/src/overlay.rs` ma S2. `crates/worldgraph/src/lex.rs` i `describe.rs` ma H3. `plausible.rs` ma H2. `economy.rs` ma H1.

---

## Z19. Crate `worldgraph`: dane, build i walidacja (S1)

**Stan:** port referencyjny jest w paczce (`crates/worldgraph`) i przechodzi 10 testów zgodności. Czyta dane przez `include_str!` i buduje graf przy pierwszym użyciu. Do zrobienia w Z19 zostaje wpięcie w workspace (instrukcja, krok 1), obsługa wielu pakietów z `pack.ron` i opcjonalnie przejście na `build.rs` z generacją tablic.

**Cel:** graf rodzajów jako statyczne tablice wygenerowane przez `build.rs` z plików `world/`.

**Pliki:**
- nowe: `crates/worldgraph/{Cargo.toml, build.rs, src/lib.rs, src/graph.rs, src/ids.rs}`,
- dane: `world/packs/core/*`, `world/ids.lock`,
- zmieniane: `Cargo.toml` (workspace).

**Kroki:**
1. Skopiuj `world/` z suplementu do repo.
2. `build.rs` czyta `pack.ron` (serde i ron tylko jako build-dependencies), potem `nodes.tsv`, `feats.txt`, `rels.tsv`, `frames.txt` i `acts.tsv`.
3. Walidacja w `build.rs`, która kończy build błędem:
   - rodzic istnieje i stoi wcześniej w pliku,
   - brak cykli,
   - unikalne id,
   - każda cecha ma znany wymiar albo jest flagą,
   - relacje wskazują na istniejące węzły,
   - role w `acts.tsv` wskazują na istniejące węzły,
   - każdy liść poza domenami `activity state idea time` ma co najmniej jedną własną cechę.

   Ostatni warunek na start jest ostrzeżeniem, a od Z22b błędem.
4. Nowe id dopisuje do `ids.lock`. Brak id z locka w danych to błąd, a usunięcie id to dziura w numeracji.
5. Dziedziczenie `eff` i cechy czynności liczone dokładnie według SPEC 3 i 2.4. **Kolejność kluczy w `eff` zachowana.**
6. Wygeneruj `OUT_DIR/graph.rs` ze statycznymi tablicami (SPEC 13), `FIDX`, `VIDX` i IDF w promilach.
7. `pub fn graph() -> &'static Graph`, funkcje `node`, `parent`, `children`, `eff`, `under(id, anc)`, `rels_from(id)`, `digest() -> u64` (FNV z treści plików).

**Testy:**
- `cargo test -p worldgraph`: liczba węzłów 1015, cech własnych zgodna z `feats.txt` plus cechy czynności,
- `eff` 20 losowych liści zgodny z eksportem makiety (dołącz `export.json` jako fixture albo porównaj z `crates/worldgraph/tests/golden/describe.tsv` po Z22a),
- digest stały między buildami.

**Akceptacja:** crate buduje się bez floatów i HashMap w runtime, a `cargo build -p app-headless` przechodzi. [ZWERYFIKUJ: w zrzucie brakowało plików `include_str!`, więc build headless nie był wtedy możliwy]

## Z20. Egzemplarze (S2)

**Cel:** konkretne byty symulacji mają wskazanie na rodzaj i nadpisania cech.

**Pliki:** nowy `crates/town/src/instances.rs`. Zmieniane: `world/src/lib.rs` (pole `kind: Option<NodeId>` przy bytach) [ZWERYFIKUJ nazwy struktur `Person`, `Slot`, `Thing`].

**Kroki:**
1. `Instance { kind, over: SmallVec<(FeatId,u8)>, states, at }` jako widok na istniejące byty świata, a nie kopia.
2. Mapowanie istniejących bytów na rodzaje: postacie po zawodzie, zwierzęta z `app-game/src/wild.rs` (dzik), budynki po typie.
3. `inst_eff(i)` według SPEC 8 i `describe_inst(i)`.
4. Stany w czasie (`wounded`, `dead`) z dniem zmiany, a miejsce z ostatnią obserwacją.

**Testy:** dzik z `wild.rs` ma rodzaj `boar` i po zranieniu stan `wounded`. `describe_inst` dla egzemplarza z nadpisaniem `part:broken_tusk` daje `the fierce boar with a broken tusk`.

## Z21. Ramy (S1)

**Cel:** czynności jako ramy z rolami: pytania, zadania, dowody i plany wyprowadzone z grafu.

**Pliki:** `crates/worldgraph/src/frames.rs`, wpięcie w `crates/town/src/answers/*` (nowa rodzina `Frame`) i w `news.rs::request_work` (ogłoszenia z ram).

**Kroki:**
1. Rozwiązanie ról według SPEC 11, deterministycznie.
2. `frame_qa(act)` dla trzech pytań. Odpowiedź idzie przez `SpeechPlan`, a nie jako gotowy string [ZWERYFIKUJ API `SpeechPlan` w `speech.rs`].
3. `quest(act)`: ogłoszenie z egzemplarza celu, nagroda według SPEC 11, dowód = trofeum z `from:<cel>`.
4. Rutyna postaci jako sekwencja ram, co daje odpowiedź na „What do you do tomorrow?” z `world::Person::routine`.

**Testy:** `crates/worldgraph/tests/golden/frames.tsv` zgodny co do ról i pytań. Ogłoszenie o dziku powstaje, gdy dzik niszczy pola, a gracz, który zabił dzika i pokazał kieł, dostaje wypłatę. Zamyka to ścieżkę zabicia dzika z obserwacji O6 w prompcie.

## Z22. Leksykon, describe, understand (H3)

**Z22a:**
1. `crates/worldgraph/src/lex.rs` wczytuje `world/lex/en/*` w `build.rs`.
2. `describe.rs` z `describe(id, level, excl)` dokładnie według SPEC 4–5 (ułamki porównywane na krzyż).
3. Test: `crates/worldgraph/tests/golden/describe.tsv` na wszystkich liściach, tekst identyczny.

**Z22b:**
1. `understand.rs` z `stem`, grupami, wynikiem i werdyktem według SPEC 6, kandydaci przez `FIDX`.
2. Nauka przez definicję (SPEC 6.4) zwraca `Learned::{Confirms, Contradicts(Vec), Synonym(NodeId), Proto(Vec<FeatId>)}`.
3. Nowy czytnik w łańcuchu czytników lingua, po czytnikach intencji i przed starym parserem [ZWERYFIKUJ kolejność w `english/*`].
4. Test: `crates/worldgraph/tests/golden/understand.tsv` i `crates/worldgraph/tests/golden/roundtrip.tsv` dają identyczny wynik, czyli 455 z 785 na danych z makiety.

**Fala 7:** pary mylone z narzędzia w makiecie. Uzupełnienie cech do poziomu round-trip ≥ 95% dla domen `creature item material food plant place` i ≥ 80% dla reszty. W PR podaj listę dopisanych cech.

## Z23. Nakładka postaci w `know` (S2)

**Cel:** wiedza postaci o grafie bez kopiowania grafu. To rozszerzenie `know::Held`, a nie nowy magazyn.

**Pliki:** `crates/know/src/overlay.rs`, zmiany w `know/src/lib.rs` [ZWERYFIKUJ `Held`, `Minds`].

**Kroki:**
1. Struktury `Overlay`, `Belief`, `Proto` według SPEC 9, z limitami 256 i 16.
2. `knows_word(p, id)` na start według wzoru z SPEC 9. Docelowo bitset ustawiany przez naukę.
3. Zapominanie przy przekroczeniu limitu: odpada przekonanie z najniższym `cert × interest(domena) × świeżość`.
4. Plotki (fala 7): przekazanie w konsolidacji nocnej (Z7), maksymalnie 3 na postać na noc, operacje według SPEC 10, z losowaniem przez `kernel::draw` z nowym SALT.
5. Zapis gry: nakładki i egzemplarze. Graf zapisuje się tylko jako `digest`.

**Testy:**
- 30 nocy symulacji bez przekroczenia limitów,
- determinizm: dwa przebiegi z tym samym seedem dają ten sam stan nakładek,
- plotka o dziku jak dom gaśnie na Tomie (sceptyk, niskie zaufanie do Brana).

## Z24. Check: wiarygodność i korekty (H2)

**Z24a:** `crates/town/src/plausible.rs` (rozszerzenie Z8). Funkcja `check(listener, claim, evidence) -> Verdict{score, kind, surprise, basis}` według SPEC 9 w liczbach całkowitych. Test: `crates/worldgraph/tests/golden/check.tsv`, wszystkie wiersze zgodne co do wyniku i werdyktu.

**Z24b:**
1. Korekty jako `SpeechPlan` z porównaniem z grafu.
2. Aktualizacja zaufania: +5, gdy twierdzenie źródła się potwierdzi, −10 przy wykrytym kłamstwie, w zakresie 0..100.
3. Wpięcie w `react` i w ścieżkę twierdzeń gracza (`reply.rs:2655`) [ZWERYFIKUJ numer linii po Z1–Z18].

**Akceptacja:**
- „I killed the boar with my bare hands” jest odrzucone przez wszystkich,
- ta sama przechwałka z kuszą i kłem jest przyjęta,
- „Hens can fly” jest odrzucone przez Idę.

## Z25. Ceny i łańcuchy produkcji (H1)

**Pliki:** `crates/town/src/economy.rs` i zdarzenia dostępności w symulacji [ZWERYFIKUJ, czy istnieje handel w `town`].

**Kroki:**
1. Wzór z SPEC 12.
2. `abundance` per towar i region, zmieniane przez zdarzenia symulacji (zalany młyn, zły zbiór, kupiec, upolowany dzik).
3. Komentarz postaci przy zmianie od 15%.

**Test:** `crates/worldgraph/tests/golden/prices.tsv`.

**Decyzja właściciela:** czy ceny wchodzą teraz, czy po rozbudowie handlu. Domyślnie funkcja jest gotowa, ale nie jest podpięta do sklepu.

## Z26. Zrzut JSON i makieta jako przeglądarka (H1)

**Z26a:** komenda `uknown-headless graph --dump json --out FILE`. Zrzuca węzły, `eff`, relacje, ramy, egzemplarze i nakładki postaci w formacie jak `export.json` (pole po polu).

**Z26b:** makieta (`mockup/index.html`) dostaje przycisk „Wczytaj zrzut”. Plik wybrany przez input zastępuje wbudowane dane. Designer widzi wtedy graf i głowy postaci z gry.

**Test:** zrzut z repo wczytany w makiecie daje te same liczby na górze strony co dane wbudowane.

---

## Definicja ukończenia v5

- Golden: `describe`, `understand`, `frames`, `check` i `prices` są zgodne, a `similar` mieści się w tolerancji ±2‰ z tą samą kolejnością.
- Round-trip ≥ 95% w domenach rzeczowych i ≥ 80% w pozostałych.
- Scenariusze `v5-*` w `fixtures/dialogs` przechodzą w 100%: nazwa przez opis, nauka słowa, plotka gasnąca na sceptyku, dzik zabity z dowodem i wypłatą.
- Z wyłączonym przełącznikiem `worldgraph` żaden istniejący golden się nie zmienia.

## Decyzje właściciela

| decyzja | domyślnie |
|---|---|
| Czy gracz może uczyć postacie kłamstw | Tak. Kłamstwo krąży jak plotka ze źródłem `Told(player)`, a sceptycy je korygują |
| Liczba ram bazowych | 28, specjalizacje w `acts.tsv` |
| Ceny teraz czy później | Funkcja gotowa, bez podpięcia do sklepu |
| `maps_to` dla istniejących `Concept` | Uzupełnia S1 w Z19 ręcznie, lista w PR |
| Imiona własne kanonu (królestwo, stolica, góry) | Ogólne, do decyzji przy pakiecie `canon_world` |
