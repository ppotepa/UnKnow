# Graf świata v5: instrukcja wdrożenia krok po kroku

> **Nieaktualne od 2026-12-19.** Ta instrukcja opisuje wcześniejszy format plików i wcześniejszą wersję gry. Obowiązuje [WIRING.md](WIRING.md), a format plików jest w [world/FORMAT.md](../world/FORMAT.md). Tekst zostaje jako zapis pierwszego zamysłu.

Instrukcja prowadzi od rozpakowania paczki do działającej rozmowy w grze. Każdy krok podaje:
- co zrobić,
- w których plikach,
- jaki kod dopisać,
- jak sprawdzić, że działa.

Agenci wykonują kroki według przydziału z `PLAN-Z19-Z26.md`. Ten dokument jest dla nich instrukcją techniczną.

Oznaczenie [ZWERYFIKUJ] znaczy, że kotwica pochodzi ze zrzutu kodu sprzed zmian albo z pliku, którego nie było w zrzucie (`town/src/speech.rs`). Agent najpierw sprawdza stan faktyczny, a przy rozbieżności zatrzymuje się i zgłasza.

## 0. Co już jest gotowe

Crate `crates/worldgraph` to działający port makiety: 1343 linie Rusta, bez zależności, bez floatów, bez HashMap, bez zegara i bez plików w runtime. Testy porównują go z wynikami makiety i wszystkie przechodzą:

| test | co sprawdza | wynik |
|---|---|---|
| `counts` | 1015 węzłów, 105 relacji, 28 ram, 85 specjalizacji | ok |
| `describe_matches_mockup` | opisy na 3 poziomach i porównania dla 902 liści, tekst identyczny | ok |
| `similar_within_tolerance` | podobieństwo IDF w stałym przecinku, ±2‰ | ok |
| `understand_matches_mockup` | rozumienie 10 opisów, procenty i nieznane słowa | ok |
| `roundtrip_matches_mockup` | opis i z powrotem rozumienie, 455/785 | ok |
| `check_matches_mockup` | 9 twierdzeń × 6–7 postaci × z dowodem i bez: wynik, werdykt, zaskoczenie, tekst korekty | ok |
| `frames_match_mockup` | role, pytania i odpowiedzi dla 120 czynności, ogłoszenie o dziku | ok |
| `prices_match_mockup` | 42 towary × 7 stanów zdarzeń | ok |
| `learning` | wyrm → synonim smoka, snarg → proto, fałszywa definicja dzika → sprzeczność | ok |
| `deterministic_digest` | dwa buildy dają ten sam skrót | ok |

Do zrobienia zostaje wpięcie w grę: MCL, czytniki, realizacja, `know`, `reply.rs`, symulacja, nocna konsolidacja, ceny i zrzut JSON. Opisują to kroki 1–12.

## 1. Wgranie do repo

```bash
# z katalogu głównego repo uknown-lingua
unzip lingua-graf-v5.zip -d /tmp/v5
cp -r /tmp/v5/lingua-graf-v5/world ./world
cp -r /tmp/v5/lingua-graf-v5/crates/worldgraph ./crates/worldgraph
cp /tmp/v5/lingua-graf-v5/docs/*.md ./docs/
cp /tmp/v5/lingua-graf-v5/mockup/index.html ./tools/graf-mockup.html
```

W `Cargo.toml` workspace dopisz członka:

```toml
[workspace]
members = [
    # ... istniejące ...
    "crates/worldgraph",
]
```

Sprawdzenie:

```bash
cargo test -p worldgraph --offline
```

Jeśli workspace ma wspólne lints (`[workspace.lints]`, `#![deny(warnings)]`), dopisz w `crates/worldgraph/Cargo.toml` linię `[lints] workspace = true` i popraw ostrzeżenia [ZWERYFIKUJ ustawienia workspace].

Ścieżki: crate czyta dane z `../../world/` względem swojego katalogu (`include_str!` w `src/lib.rs`, makro `world!`). Jeśli `world/` ląduje gdzie indziej, zmień tylko to makro.

## 2. Przełącznik `worldgraph`

Plik: `crates/town/src/features.rs`, tablica `Organic::NAMES` [ZWERYFIKUJ nazwę i kształt].

1. Dopisz `"worldgraph"` **na końcu** tablicy, nie w środku, bo zmiana kolejności przesuwa losowania.
2. Każde wywołanie nowego kodu w `town` i `lingua` owiń warunkiem `if organic.on("worldgraph")` [ZWERYFIKUJ API odczytu przełącznika].

Sprawdzenie: przy wyłączonym przełączniku wszystkie istniejące golden i hashe są bez zmian.

```bash
cargo test --workspace --offline
uknown-headless dialogs --suite fixtures/dialogs/gaps.txt --profile dev-talk --out /tmp/before
```

## 3. Most do MCL: `Ent::Kind(NodeId)`

To część pakietu Z3 z planu v4. Jeśli Z3 jest już zrobiony, sprawdź tylko punkty 3–5.

Pliki: `crates/lingua/src/mcl/mod.rs`, `dict.rs`, `table.rs`, `gist.rs` [ZWERYFIKUJ po Z3].

1. Dopisz na końcu `enum Ent` wariant `Kind(u16)`, czyli `NodeId` z `worldgraph`.
2. Tekstowy format MCL (`mcl1` lub `mcl3`): `kind:<id tekstowy>`, na przykład `kind:dragon`. Przy dekodowaniu `graph().look(id)` zamienia tekst na numer. Numer jest stabilny dzięki `ids.lock`.
3. Uzupełnij kolumnę `maps_to` w `world/packs/core/nodes.tsv`. Propozycję daje skrypt:

```bash
# lista Concept z kodu (dostosuj ścieżkę) i nazw węzłów; pary o tej samej nazwie to kandydaci do maps_to
grep -oE '^\s+[A-Z][A-Za-z]+,' crates/lingua/src/concepts.rs | tr -d ' ,' | tr 'A-Z' 'a-z' | sort -u > /tmp/concepts.txt
grep -v '^#' world/packs/core/nodes.tsv | cut -f1 | sed 's/.*\.//' | sort -u > /tmp/nodes.txt
comm -12 /tmp/concepts.txt /tmp/nodes.txt
```

Każdą parę zatwierdza człowiek. Dzik z `dict.rs` jest dziś `KindOf: Thing`, a po zmapowaniu staje się `Ent::Kind(boar)`.

4. Funkcja mostu w `lingua` (nowy plik `crates/lingua/src/mcl/kind.rs`):

```rust
use worldgraph::{graph, NodeId};

/// Concept -> węzeł grafu (z kolumny maps_to), w obie strony.
pub fn kind_of_concept(c: crate::Concept) -> Option<NodeId> { /* tablica z build.rs albo lazy z maps_to */ todo!() }
pub fn concept_of_kind(n: NodeId) -> Option<crate::Concept> { todo!() }
pub fn kind_word(n: NodeId) -> &'static str { &graph().node(n).word }
```

5. `legend.rs`: dla `Ent::Kind` wpis legendy to `kind`, a w `gist.rs` wypisz `kind:<id>`.

Sprawdzenie: round-trip MCL tekst → wiadomość → tekst dla wiadomości z `Ent::Kind(dragon)`. Przy wyłączonym przełączniku stare wiadomości kodują się identycznie.

## 4. Egzemplarze: świat wskazuje na rodzaje

Pliki: `crates/world/src/lib.rs` (struktury `Person`, `Slot`, przedmioty), `app-game/src/wild.rs` (dzik), nowy `crates/town/src/instances.rs` [ZWERYFIKUJ nazwy struktur].

1. Do bytów świata dopisz pole `kind: Option<u16>` (domyślnie `None`, więc zapis gry się nie zmienia). Ustawiaj je przy tworzeniu bytu:
   - postać: rodzaj z zawodu, na przykład `innkeeper` albo `hunter`,
   - zwierzę z `wild.rs`: `boar`,
   - budynek: `inn`, `mill`, `smithy`.
2. Nadpisania cech egzemplarza (`over`) i stany trzymaj w `town`, nie w `world`, żeby rdzeń symulacji nie zależał od grafu.

```rust
// crates/town/src/instances.rs
pub struct InstanceView { pub kind: u16, pub over: Vec<(u16, u8)>, pub states: Vec<(StateId, u32 /*dzień*/)>, pub at: Option<u16> }
pub fn view(world: &World, ent: EntityRef) -> Option<InstanceView> { /* zbiera kind, stany z symulacji, miejsce */ todo!() }
```

3. `eff` egzemplarza licz funkcją `worldgraph::sample::inst_eff(g, kind, &over)`. Ta sama logika jest testowana na danych przykładowych.
4. **Cechy nadpisań muszą istnieć w grafie.** Makieta i `sample.rs` dopisują brakujące cechy w locie (`part:broken_tusk`), a w grze to niedozwolone. Dopisz je do `world/packs/core/feats.txt` jako cechy rodzaju z wagą 0 (np. `boar: part:broken_tusk 0`) albo do osobnego pliku `inst_feats.txt`, który `Graph::build` interuje.
5. Dzik zraniony w `wild.rs` dostaje stan `wounded` z dniem, a zabity stan `dead` i trofeum `tusk` w ekwipunku zabójcy (`carry_home` około linii 199, `give_meat` około 240 [ZWERYFIKUJ]).

Sprawdzenie: test w `town` sprawdza, że zraniony dzik ma rodzaj `boar` i stan `wounded`, a `describe_inst` daje `the fierce boar with a broken tusk`.

## 5. Rozumienie jako nowy czytnik

Pliki: łańcuch czytników w `crates/lingua/src/english/*` (`recall.rs`, `topics.rs`, `frame.rs`, czytnik wykresowy `graph/*`, stary `analyze.rs`) [ZWERYFIKUJ kolejność wywołań].

1. Nowy plik `crates/lingua/src/english/kinds.rs`. Wywołuj go po czytnikach intencji, przypomnień i tematów, a **przed** starym parserem.

```rust
use worldgraph::{graph, understand::Verdict};

/// Fraza rzeczownikowa, której nie rozpoznał słownik, idzie do grafu.
pub fn read_kind(np: &str) -> KindRead {
    let g = graph();
    let u = g.understand(np);
    match g.verdict(&u) {
        Verdict::Understood(n) => KindRead::Kind(n),
        Verdict::Ambiguous(a, b) => KindRead::Ask(a, b),      // postać dopytuje: "Do you mean X or Y?"
        Verdict::Unsure(n) => KindRead::Guess(n),             // "I'm not sure. Do you mean X?"
        Verdict::Unknown => KindRead::None,
    }
}
```

2. `KindRead::Kind(n)` daje w `Analysis` encję `Ent::Kind(n)`.
3. `Ask` i `Guess` dają akt dopytania. Odpowiedź gracza „yes” albo „the first one” zamyka dopytanie przez istniejący mechanizm `turns.rs` (Prompt i Close) [ZWERYFIKUJ].
4. Nieznane słowa z `u.unknown` idą do kroku 7 jako kandydaci do nauki.
5. Wzorzec `X is <definicja>` rozpoznaje czytnik intencji (dopisz klasę do `intents.txt` na końcu pliku) i woła `g.learn(x, def)`.

Sprawdzenie: scenariusze z sekcji 13 (`v5-describe-*`, `v5-learn-*`).

## 6. Opisy w realizacji

Pliki: `crates/lingua/src/english/say.rs`, `realize.rs`, `idiolect.rs` [ZWERYFIKUJ, gdzie realizowane są encje].

1. Przy realizacji `Ent::Kind(n)` sprawdź, czy mówca zna słowo (`know` z kroku 7, a do tego czasu `graph.knows_word(person, n)`).
2. Jeśli zna, mów słowo. Jeśli nie, mów `graph.describe(n, level, &excl)`. Poziom zależy od zainteresowania domeną: co najmniej 60 daje poziom 2, co najmniej 40 poziom 1, poniżej poziom 0. Parametr `excl` usuwa wymiary, które zdanie już wyraża (w „X lives in the mountains” opis nie powtarza `lives`).
3. **Bramka round-trip:** istniejąca bramka czyta tekst z powrotem. Opis musi wrócić jako `Ent::Kind(n)` przez czytnik z kroku 5. Jeśli wraca coś innego, realizacja spada o poziom niżej, a na poziomie 0 używa słowa. Ten fallback trzeba dopisać [ZWERYFIKUJ API bramki].
4. Egzemplarz znany mówcy: nazwa własna (`the Fenn boar`). Nieznany: `describe_inst`.

Sprawdzenie: scenariusz „Mira opisuje smoka bez słowa”. Bramka nie odrzuca żadnej wypowiedzi z opisem w 30-dniowej kampanii headless.

## 7. Nakładka wiedzy postaci w `know`

Pliki: `crates/know/src/lib.rs` (`Held`, `Minds`), nowy `crates/know/src/overlay.rs` [ZWERYFIKUJ].

```rust
pub struct Overlay {
    pub words: BitSet,                 // znane leksemy (indeks = NodeId liścia na start)
    pub beliefs: Vec<Belief>,          // limit 256, posortowane po (subject, dim)
    pub protos: Vec<Proto>,            // limit 16
    pub interest: [u8; 12],            // kolejność jak worldgraph::data::DOMAINS
    pub credulity: u8,
    pub trust: Vec<(PersonId, u8)>,
}
pub struct Belief { pub subject: Subject, pub claim: ClaimKey, pub polarity: bool, pub cert: u8,
                    pub source: Source, pub ops: SmallVec<[Op; 4]>, pub day: u32 }
pub enum Subject { Kind(u16), Inst(EntityRef) }
pub enum ClaimKey { Feat(u16), Rel { r: RelName, b: u16 }, Exists }
pub enum Op { Amplify { dim: u8, steps: i8 }, Relocate { from: u16, to: u16 }, Described, Cited(PersonId) }
pub struct Proto { pub word: String, pub feats: Vec<u16>, pub source: Source }
```

1. **Genesis:** `words` wypełnij formułą `knows_word`, żeby start był identyczny z makietą. `interest` i `credulity` bierz z cech postaci w genesis, a do czasu ich powstania z tabeli w `world/sample/people.tsv`.
2. **Nauka** (wyniki `learn`):
   - `Synonym` ustawia bit słowa i dodaje leksem `local` w nakładce,
   - `Proto` dodaje proto-pojęcie,
   - `Contradicts` dodaje przekonania `polarity=true`, `source=Told(player)`.
3. **Zapominanie** przy przekroczeniu limitu: usuń przekonanie z najmniejszym `cert × interest[dom] × (1 + dni od)⁻¹`. Licz to na liczbach całkowitych jako `cert * interest * 1024 / (1 + wiek)`.
4. **Zapis gry:** dopisz nakładki do formatu zapisu z nową wersją i w nagłówku `graph().digest()`. Inny digest przy wczytaniu daje ostrzeżenie [ZWERYFIKUJ format zapisu].
5. To rozszerzenie `Held` (wiedza „trzymana” przez postać), a nie nowy magazyn. Odwołania do faktów symulacji zostają w `Held`, a nakładka trzyma tylko wiedzę o grafie.

Sprawdzenie: determinizm (dwa przebiegi z tym samym seedem dają identyczne nakładki) i limity po 30 nocach.

## 8. Check w reakcjach na twierdzenia

Pliki: `crates/town/src/reply.rs` (`react` około linii 2655, `respond_one` około 1486), `crates/town/src/plausible.rs` z Z8, `crates/town/src/request.rs` (`settle` około 311) [ZWERYFIKUJ numery po Z1–Z18].

1. Z `Analysis` aktu `Assert` zbuduj `worldgraph::check::Claim`:

| wypowiedź gracza | Claim |
|---|---|
| „The boar is as big as a house.” | `Feat { subj: Inst(boar), key: "size:house" }` |
| „Dragons don't exist.” | `Exists { kind: dragon, pol: false }` |
| „Wolves came to the mill.” | `Rel { a: wolf, r: "lives_in", b: mill }` |
| „I killed the boar with my bare hands.” | `Did { target: Inst(boar), instr: None }` |

2. Zastąp `worldgraph::sample::World` widokiem na prawdziwy świat. Check potrzebuje tylko:
   - `person(id)`: łatwowierność, wiek, zainteresowania,
   - `trust(listener, source)`,
   - `saw(listener, inst)`,
   - `inst(id).eff` i `inst(id).at`.

   Wyodrębnij to do traitu `CheckWorld` w `worldgraph` i zaimplementuj go w `town` na `Held`, `Minds` i `InstanceView`. Zmiana dotyczy tylko sygnatur w `check.rs` (dziś biorą `&World`).
3. `g.check(world, listener, source, &claim, evidence)` daje wynik.
   - **Przyjęcie** dopisuje przekonanie (pewność = wynik).
   - **Wątpliwość** dopisuje przekonanie z pewnością o połowę mniejszą.
   - **Odrzucenie** nie dopisuje przekonania o treści, ale zapisuje, że źródło powiedziało coś niewiarygodnego (zaufanie −10).
4. Odpowiedź: `g.reply(world, listener, source, &claim, &verdict, alt)`, gdzie `alt = kernel::draw(SALT_REPLY, ...)`. Przenieś ją do `SpeechPlan`, a nie do gotowego stringa, żeby przeszła przez idiolekt i bramkę [ZWERYFIKUJ `SpeechPlan`].
5. **Dowód:** `evidence = true`, gdy gracz pokazuje trofeum (akt `Show` z przedmiotem, którego rodzaj ma `from:<cel>`) albo słuchacz był świadkiem.
6. **Zadanie z dzikiem:** `Did` przyjęte z dowodem przez autora ogłoszenia daje `request::settle` i wypłatę. To zamyka ścieżkę, w której gracz dostawał tylko „I see.” (obserwacja O6 z promptu).

Sprawdzenie: test `check_matches_mockup` przeniesiony na `CheckWorld` daje te same liczby. Scenariusze `v5-claim-*` z sekcji 13 przechodzą.

## 9. Ramy w odpowiedziach i ogłoszeniach

Pliki: `crates/town/src/answers/` (nowy `frame.rs`), `answers/news.rs::request_work` (około 280), `crates/lingua/data/intents.txt`, `world::Person::routine` [ZWERYFIKUJ].

1. Nowa rodzina odpowiedzi `Frame` dla trzech pytań z `frame_qa`:
   - „What do you need to X?”,
   - „Who X around here?”,
   - „What do you get from it?”.

   Czytnik rozpoznaje czynność przez nazwę węzła (`graph.look`) albo przez `understand` na frazie czasownikowej.
2. **Ogłoszenia:** gdy w symulacji powstaje problem z egzemplarzem (dzik niszczy pola), wywołaj `g.quest(world, &g.resolve(hunt))`. Wynik idzie do istniejącego `post_request` (`request.rs` około 172), a autor zapamiętuje ogłoszenie, co poprawia też błąd, w którym autor nie pamiętał ogłoszenia.
3. **„Do you have any jobs?”**: `request_work` czyta też otwarte zadania z ram, nie tylko `Want::Work`. Usuń przepisanie z `intents.txt:799` albo dopisz wyjątek [ZWERYFIKUJ, czy P2 z promptu już to zrobił].
4. **„What do you do tomorrow?”**: rutyna z `Person::routine` mapowana na czynności z ram daje odpowiedź „Tomorrow I bake bread at the bakery.” z ról `agent`, `result` i `place`.

Sprawdzenie: `frames_match_mockup` w `worldgraph` oraz scenariusze `v5-frame-*` i `v5-quest-boar`.

## 10. Plotki w nocnej konsolidacji

Pliki: konsolidacja nocna z Z7 [ZWERYFIKUJ nazwę modułu], `know/src/overlay.rs`.

1. Każdej nocy każda postać przekazuje maksymalnie 3 przekonania osobom, z którymi rozmawiała w dzień. Wybór: najwyższe `cert × interest` słuchacza.
2. Słuchacz robi Check (SPEC 10, krok 2). Odrzucenie gasi plotkę, a wątpliwość obniża pewność o 8.
3. Zniekształcenie to jedna operacja z `kernel::draw(SALT_RUMOUR, noc, mówca, słuchacz)`:
   - wzmocnienie rozmiaru (30%),
   - przesunięcie miejsca (20%),
   - opis zamiast słowa (20%, tylko gdy słuchacz nie zna słowa),
   - bez zmian (30%).

   Operacja trafia do `Belief.ops`.
4. Pewność spada o 6 + los(0..5).
5. Plik `tests/golden/rumour.tsv` pochodzi z losowania makiety. Po wdrożeniu zastąp go snapshotem z Rusta (ten sam seed daje ten sam łańcuch), a test sprawdza snapshot.

Sprawdzenie: plotka „Bran: the boar is as big as a house” gaśnie na Tomie najpóźniej w drugą noc, a nakładka Toma zapisuje Branowi zaufanie niższe o 10.

## 11. Ceny

Pliki: nowy `crates/town/src/economy.rs`, sklep i handel w `town` [ZWERYFIKUJ, czy istnieją].

1. `abundance` per towar i region trzymaj w `town` (stan symulacji, wchodzi do digestu symulacji tylko przy włączonym przełączniku).
2. Zdarzenia symulacji przesuwają dostępność według `world/sample/economy.tsv`: zalany młyn, zły zbiór, przyjazd kupca, upolowany dzik, wilki.
3. Cena: `g.price(world, towar, &aktywne_zdarzenia)`. Dziś bierze zdarzenia z listy, a w grze przekaż dostępność bezpośrednio (zmień sygnaturę na `abundance: i32`).
4. Komentarz postaci przy zmianie od 15% ze zdarzenia (`Flour's dear since the mill flooded.`) jako temat small talku.

Decyzja właściciela: domyślnie funkcja jest gotowa, ale nie jest podpięta do sklepu.

## 12. Zrzut JSON i makieta jako przeglądarka

1. `app-headless`: komenda `graph --dump json --out FILE`. Zrzuca węzły z `eff`, relacje, ramy, egzemplarze i nakładki, w formacie pól jak w makiecie (`nodes[].{id,name,word,parent,R,depth,dom,own,leaf}`).
2. W makiecie (`tools/graf-mockup.html`) dodaj przycisk z `<input type="file">`. Wczytany JSON zastępuje stałe `TREE`, `FEATS` i `RELS` przed parsowaniem. Najprościej zamienić parser na budowę z tablicy `nodes`.

Sprawdzenie: liczby w nagłówku makiety po wczytaniu zrzutu są takie same jak w danych wbudowanych.

## 13. Scenariusze rozmów v5

Format jak w `fixtures/dialogs/gaps.txt` [ZWERYFIKUJ składnię i dopasuj]. Treść:

```
v5-describe-dragon      gracz: What's a dragon?        Mira (nie zna słowa): opis z "lizard" i "breathes fire"
v5-understand-desc      gracz: I saw a huge winged lizard that breathes fire.   NPC: rozumie "dragon", reaguje jak na legendę
v5-ambiguous            gracz: I saw a big bird.        NPC: Do you mean ... or ...?
v5-learn-synonym        gracz: A wyrm is a huge winged lizard that breathes fire.   NPC: Sounds like what we call a dragon.
v5-learn-proto          gracz: A snarg is a big blue dog that eats rocks.   NPC: Never heard of one. (później mówi o nim ze źródłem)
v5-claim-house          Bran mówi Tomowi: the boar is as big as a house.   Tom odrzuca: "No boar gets that big... Bran exaggerates."
v5-claim-hens           gracz do Idy: Hens can fly.     Ida: "My hens? They barely leave the ground."
v5-claim-hands          gracz: I killed the boar with my bare hands.   wszyscy odrzucają, odpowiedź wskazuje na kuszę
v5-quest-boar           tablica ma ogłoszenie, gracz zabija dzika, pokazuje kieł Fennowi, dostaje 58 miedziaków
v5-frame-forge          gracz: What do you need to forge a sword?   NPC: You'll want an anvil and some iron. Go to the smithy.
v5-frame-who            gracz: Who hunts around here?   NPC: Ask Bran, the hunter.
v5-tomorrow             gracz: What do you do tomorrow?   Ida: odpowiedź z rutyny przez ramę bake
v5-rumour-dies          po 2 nocach plotka o dziku jak dom nie dociera dalej niż Tom
v5-price-flood          po zalaniu młyna Tom: Flour's dear since the mill flooded.
```

Uruchomienie: `uknown-headless dialogs --suite fixtures/dialogs/v5.txt --profile dev-talk --out /tmp/v5` i `scripts/check-talk.py` na wyniku.

## 14. Rozbudowa świata po wdrożeniu

Dodanie pojęcia, na przykład gryfa w nowym regionie:

1. W `nodes.tsv` dopisz wiersz (rodzic musi stać wcześniej), w `feats.txt` jego cechy, a w `rels.tsv` relacje.
2. Uruchom `cargo test -p worldgraph`. Test `counts` i pliki golden pokażą różnice.
3. Przejrzyj różnice opisów (`describe.tsv`) i round-trip. Jeśli są zamierzone, odśwież golden z Rusta:

```bash
cargo run -p worldgraph --example golden_dump -- crates/worldgraph/tests/golden
```

4. Popraw liczby w teście `counts`.
5. Nowy pakiet (np. `region_hills`) to katalog `world/packs/region_hills/` z tymi samymi plikami i `pack.ron`. Dziś `lib.rs` czyta tylko `core`. Przy drugim pakiecie dopisz pętlę po pakietach z `pack.ron` (S1, Z19) albo przejdź na `build.rs` z generacją tablic (SPEC 13).
6. Nowe id **nie** wymagają ręcznej edycji `ids.lock`, jeśli działa `build.rs`. Do tego czasu dopisz je ręcznie na końcu.

## 15. Pułapki, które psują zgodność

- **Kolejność kluczy w `eff`** decyduje o remisach. Ustawienie istniejącego klucza zachowuje pozycję, a klucz usunięty i dodany ponownie idzie na koniec (`data::set`). Nie sortuj `eff`.
- **Średnie w cechach wyróżniających** są ułamkami porównywanymi na krzyż (`describe::Distinct`), bez dzielenia.
- **Zaokrąglenia:** `Math.round(x/2)` z makiety to `(2x + 1).div_euclid(2)` po podwojeniu. Ceny: `(base·pct·2 + 100)/200`.
- **IDF** jest w stałym przecinku Q16 (`data::ln_q16`). Podobieństwo różni się od makiety o ±2‰, a kolejność najbliższych jest ta sama.
- **Cechy egzemplarzy** muszą być w grafie (krok 4, punkt 4).
- **Losowanie:** tylko `kernel::draw` z nowymi SALT: `SALT_REPLY`, `SALT_RUMOUR`, `SALT_KNOWS`. Funkcja `fnv` w `worldgraph` służy tylko do zgodności startu z makietą.
- **Concept::ALL zostaje zamrożone.** Nowe pojęcia żyją tylko w grafie, a `maps_to` łączy istniejące.

## 16. Kolejność i definicja ukończenia

Kolejność kroków:
1. Kroki 1–2 (dzień pracy, S1).
2. Krok 3 (S1, po Z3).
3. Równolegle krok 4 (S2) i kroki 5–6 (H3).
4. Krok 7 (S2).
5. Krok 8 (H2) i krok 9 (S1).
6. Na końcu równolegle krok 10 (S2), krok 11 (H1) i krok 12 (H1).

Ukończone, gdy:
- `cargo test --workspace` przechodzi, a przy wyłączonym `worldgraph` żaden istniejący golden się nie zmienia,
- scenariusze `v5-*` przechodzą w 100%,
- round-trip wynosi co najmniej 95% w domenach rzeczowych i 80% w pozostałych (uzupełnianie cech według par mylonych z zakładki Jakość makiety),
- kampania headless 30 dni nie daje `Basis::Unset` i nie łamie bramki round-trip.
