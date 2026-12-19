# Graf świata v5: specyfikacja

> 2026-12-19: format plików (sekcja 2) i rozumienie opisu (sekcja 6) są już inne; obowiązuje [world/FORMAT.md](../world/FORMAT.md) i `crates/worldgraph/src/understand.rs`. Numeru pojęcia nie nadaje już `ids.lock`: liczy się go z nazwy.

Dokument opisuje dane i algorytmy warstwy grafu tak dokładnie, żeby port do Rusta dał te same wyniki co makieta (`mockup/index.html`). Oczekiwane wyniki są w katalogu `crates/worldgraph/tests/golden/`.

Warstwa składa się z trzech części:

| część | co zawiera | gdzie żyje | czy się zmienia w grze |
|---|---|---|---|
| Rodzaje (Kind) | węzły, cechy, relacje, ramy, leksykon | `world/packs`, `world/lex` | nie, dane stałe z digestem |
| Świat (Instance) | konkretne byty z nadpisaniami, stanami, miejscem | symulacja (`world`), przykład w `world/sample` | tak, w symulacji |
| Głowa postaci (Overlay) | znane słowa, przekonania, proto-pojęcia, zaufanie | `know` | tak, w rozmowach i nocą |

## 1. Zasady nadrzędne

1. Pakiety tylko dodają. Pakiet nie usuwa ani nie zmienia węzłów innych pakietów.
2. Identyfikator węzła to stabilny tekst. Numer `NodeId(u16)` nadaje `world/ids.lock`, do którego się tylko dopisuje.
3. Rdzeń jest deterministyczny: bez floatów, bez zegara, bez plików i HashMap w runtime. Losowanie tylko przez `kernel::draw` z własnym SALT.
4. Postać mówi tylko o tym, co jest w grafie albo w jej nakładce. Wszystko, czego nie ma w grafie, ma w nakładce źródło (`Told`, `Legend`, `Inferred`). Nic nie jest zmyślane.
5. Graf jest niezależny od języka. Wszystko angielskie siedzi w `world/lex/en`.
6. Z wyłączonym przełącznikiem `worldgraph` żaden golden ani hash symulacji się nie zmienia.

## 2. Pliki

### 2.1 `nodes.tsv`
`id  parent  reality  maps_to  word`, w kolejności drzewa: rodzic zawsze przed dziećmi.

- `reality`: `S` symulacja, `C` kanon poza sceną, `B` wiara bez potwierdzenia, `F` opowieść. Dziecko bez własnej wartości dziedziczy po rodzicu.
- `maps_to`: istniejący `Concept` z `crates/lingua`, gdy węzeł mu odpowiada. Kolumna jest pusta (`-`) i trzeba ją uzupełnić ręcznie [ZWERYFIKUJ z `Concept::ALL` i `Concept::MORE`].
- Nazwa zdublowana w drzewie (np. `oak` jako drewno i jako drzewo) dostaje prefiks rodzica: `tree.oak`. Pierwsze wystąpienie zostaje bez prefiksu. Lista: walidator w makiecie, zakładka Jakość.

### 2.2 `feats.txt`
`id: klucz waga, klucz waga, ...`

- Klucz to `wymiar:wartość` albo flaga (`magic`, `omen`, `animate`, `edible`).
- Waga 0..100 oznacza typowość dla rodzaju, a nie prawdę o każdym egzemplarzu.
- Waga 0 wyłącza cechę odziedziczoną (np. `ghost: made:flesh 0`).
- Wymiary wyłączne: `size temp danger value age rarity speed strength light sound weight wealth`. Nowa wartość wymiaru wyłącznego usuwa wszystkie odziedziczone wartości tego wymiaru.

### 2.3 `rels.tsv`
`from  rel  to  weight`. Nazwy relacji: `lives_in found_in guards eats hunts rules owns makes sells haunts steals robs serves uses works_at made_of has_part near causes omen_of about from gathers`. Zbiór tylko dopisywany.

### 2.4 `frames.txt` i `acts.tsv`
Rama bazowa ma czasownik, role z typem (przodek w drzewie) i opcjonalnymi cechami wymaganymi (wystarczy jedna; `prefiks:*` pasuje do każdej wartości), warunki wstępne i skutki. Jest 28 ram.

`acts.tsv` to specjalizacje: czynność = rama + ustalone role (`forge make agent=blacksmith material=iron instrument=anvil place=smithy result=sword`). Czynność bez wiersza dostaje ramę grupy (`frame_group craft_act make`).

Z ustalonych ról build wyprowadza cechy czynności (nie są zapisane w `feats.txt`):

| rola | cecha | waga |
|---|---|---|
| zawsze | `frame:<rama>` | 60 |
| agent, healer, teacher, officiant, thief, carrier, giver, buyer (pierwsza obecna) | `agent:<x>` | 70 |
| instrument albo by | `uses:<x>` | 80 |
| place albo to | `at:<x>` | 70 |
| result | `makes:<x>` | 80 |
| material | `needs:<x>` | 60 |
| target | `target:<x>` | 70 |
| theme | `theme:<x>` | 60 |

### 2.5 `rumors.tsv`
Szablony plotek. Slot obsadza tylko węzeł, który istnieje i który mówca zna. W makiecie plotki biegną po relacjach z `rels.tsv` (podzbiór `RUMREL`, sekcja 9), a szablony są katalogiem do rozbudowy w Z23.

### 2.6 `world/lex/en`
| plik | zawartość |
|---|---|
| `words.tsv` | leksemy: forma, typ (`word`, `local`), rejestr, kto zna |
| `feats.tsv` | jak wypowiedzieć cechę: przymiotnik, zdanie względne, przymiotnik do porównań |
| `heads.tsv` | rzeczownik główny dla grupy, gdy brak `like:X` |
| `syn.tsv` | synonimy do rozumienia: słowo → cechy |
| `stop.txt`, `mass.txt`, `plural.tsv`, `prep.tsv`, `redundant.tsv` | słowa pomijane, niepoliczalne, liczba mnoga, frazy miejsca, pary cech wzajemnie zbędnych |

### 2.7 `world/sample`
Przykładowy świat makiety: egzemplarze, postacie, zaufanie, kto co widział, zdarzenia ekonomiczne. W grze te dane pochodzą z symulacji.

## 3. Budowa grafu

1. Wczytaj `nodes.tsv` w kolejności pliku.
2. Wczytaj `feats.txt` do `own` węzła, zachowując kolejność kluczy z pliku.
3. Dopisz cechy czynności z `acts.tsv` (sekcja 2.4), w kolejności: `frame, agent, uses, at, makes, needs, target, theme`.
4. Policz `eff` (cechy efektywne) od korzenia w dół:
   - `eff = kopia eff rodzica` (ta sama kolejność),
   - dla każdego klucza z `own` w kolejności: jeśli wymiar wyłączny i waga > 0, usuń z `eff` wszystkie klucze tego wymiaru; jeśli waga 0, usuń klucz; w przeciwnym razie ustaw wagę.
   - Ustawienie klucza, który już jest, nie zmienia jego pozycji. Klucz usunięty i dodany ponownie trafia na koniec.
5. **Kolejność kluczy w `eff` ma znaczenie** dla remisów w sortowaniu (makieta używa stabilnego sortowania). W Ruście trzymaj `eff` jako `Vec<(FeatId,u8)>` w kolejności wstawiania, a nie posortowane.
6. Domena węzła to najbliższy przodek z listy `creature person place item material food plant activity event state idea time`.
7. Indeks odwrotny `FIDX: cecha → liście` w kolejności drzewa.
8. Indeks wartości `VIDX: rdzeń słowa → cechy`: każdą wartość cechy (część po dwukropku, a dla flag sam klucz) dziel po `_`, pomiń części krótsze niż 3 znaki, licz `stem` (sekcja 6.1).
9. `DF[k]` = liczba liści, które mają cechę `k` w `eff`. `IDF(k) = ln((L+1)/(DF+1))`, gdzie L to liczba liści. W Ruście trzymaj IDF w promilach jako `u16` liczone raz w `build.rs`.

## 4. Cechy wyróżniające

Dla węzła `n` i każdej cechy `k` z `eff(n)` o wadze `w`:

- `avg` = średnia wagi `k` u rodzeństwa (dzieci rodzica bez `n`, brak cechy = 0). Bez rodzeństwa `avg` = waga u rodzica.
- `d = w − avg`, `sc = (w + d) / 2`.
- Sortuj malejąco po `sc`, potem po `w`, remisy w kolejności `eff`.
- Kandydaci do opisu: `w ≥ 40` i `d ≥ 15`.

W Ruście licz `avg` jako ułamek (suma, liczba) i porównuj przez mnożenie na krzyż. Daje to te same wyniki co float bez błędów zaokrągleń.

## 5. `describe(id, level)`

1. **Rzeczownik główny:** cecha `like:X` z najwyższą wagą (przy remisie konkretna wygrywa z `person`). `like:person` daje `someone`. Bez `like` idź w górę drzewa do grupy z `heads.tsv` albo jednej z grup `tool weapon armour tree crop herb metal stone wood grain meat drink spice dish fuel` i weź jej nazwę.
2. **Kandydaci:** cechy wyróżniające (sekcja 4) bez wymiarów wykluczonych (parametr `excl`, używany w plotkach, żeby opis nie powtarzał treści faktu).
3. **Redundancja:** dla par z `redundant.tsv` obecnych obu, odrzuć cechę zdaniową (np. przy `part:wings` odrzuć `moves:flies`).
4. **Przegląd kandydatów** w kolejności sortowania. Dla poziomu 2 limit to 2 przymiotniki i 2 zdania, dla poziomu 1 to 1 i 1:
   - `like:*` pomiń;
   - `part:wings|stripes|spines` (tylko poziom 2, jedna) daje przymiotnik `winged|striped|spiny` tuż przed rzeczownikiem;
   - pierwsza inna `part:*` (tylko poziom 2) daje dopełnienie `with a X` (rzeczownik z listy pojedynczych) albo `with X`;
   - wymiary przymiotnikowe (`value wealth size age strength speed danger mood temp weight light sound texture taste smell colour made magic`) dają przymiotnik z `feats.tsv` albo samą wartość. U osób tylko `wealth age strength mood size magic`. `made:*` tylko u przedmiotów (`wooden`, `iron` itd.). `rarity` tylko `rare`;
   - wymiary zdaniowe dają zdanie względne z `feats.tsv` albo szablon wymiaru. Drugie wystąpienie tego samego wymiaru z listy `used makes eats sells keeps` dokleja się przez `and` do pierwszego (`makes honey and wax`).
5. **Poziom 0:** `some kind of <rzeczownik>` albo `someone, I think`.
6. **Składanie:** przymiotniki posortowane według kolejności wymiarów z punktu 4, potem przymiotnik części, potem rzeczownik. Rodzajnik `a`/`an` po pierwszej literze. Dopełnienie `with ...`, potem ` that ` (albo ` who ` dla `someone`) i zdania połączone `and`.

Szablony wymiarów zdaniowych (gdy brak wiersza w `feats.tsv`):

| wymiar | szablon |
|---|---|
| does | czasownik z `feats.tsv` albo wartość |
| moves | wartość (`flies`, `swims`, ...) |
| lives | `lives` + fraza z `feats.tsv` albo `in the X` |
| eats, keeps, sells | `eats X` itd. |
| makes | `makes X` (liczba mnoga dla policzalnych) |
| uses | `works with X` (u czynności `is done with X`) |
| used | `is used for X` |
| works_at | `works at the X` |
| from | `comes from X`, `comes from far away`, `fell from the sky` |
| at | `is found at the X` (u czynności `is done at the X`) |
| agent, needs, target, theme | tylko czynności: `is done by the X`, `needs X`, `goes after Xs`, `involves X` |
| kin, bond, wants | z `feats.tsv`, `makes you want X` |

Golden: `crates/worldgraph/tests/golden/describe.tsv` (wszystkie liście, trzy poziomy, porównania, podobieństwo).

## 6. `understand(text)`

> Zmienione 2026-12-19, opis poniżej to wersja z makiety. Teraz każde słowo waży tym więcej, im mniej pojęć pasuje; liczą się też znaczenia (`meanings.txt`), podpowiedzi (`hints.txt`) i słowa równoważne (`same.txt`); ostatnie słowo przed pierwszym zdaniem podrzędnym mówi, o jakim rodzaju rzeczy mowa; zaprzeczenie prowadzi przez `opposite`, a „po" i „przed" przez `after` i `before`. Progi: 0,52 zamiast 0,35 i 0,045 zamiast 0,08. Obowiązuje kod w `src/understand.rs`. `describe` na poziomie 2 podaje znaczenie, gdy same cechy prowadzą do innego pojęcia.

### 6.1 Tokeny
Małe litery, usuń `'s`, zostaw tylko `a–z`, spacje i myślniki, podziel po spacjach, pomiń słowa z `stop.txt`.

`stem(w)`: `-ies` → `-y` (dla długości > 4), `-ing` usuń (> 5), `-ed` usuń (> 4), `-es` usuń po `sh ch x s` (> 3), `-s` usuń (> 3, nie `-ss`).

### 6.2 Grupy
Dla każdego tokenu `t` z rdzeniem `s`: cechy = `syn[t] ∪ syn[s] ∪ VIDX[s]`. Jeśli `t` albo `s` jest nazwą liścia, grupa ma `self = ten liść`. Token bez cech i bez `self` trafia do nieznanych (kandydat do nauki słowa).

### 6.3 Wynik
Kandydaci: liście z `self` grup i liście z `FIDX` dla wszystkich cech grup.

`score(n) = Σ po grupach max(waga cechy grupy w eff(n)) / (liczba grup × 100)`, gdzie grupa z `self = n` daje 100.

Wynik > 0,15 wchodzi do listy, która jest sortowana malejąco, a przy remisie po identyfikatorze. Werdykt w rozmowie:
- najlepszy < 0,35: `I'm not sure. Do you mean X?`
- dwa najlepsze bliżej niż 0,08: `Do you mean X or Y?`
- w pozostałych przypadkach postać rozumie.

### 6.4 Nauka przez definicję
Wzorzec `X is|are|means <definicja>`:
- `X` jest liściem: porównaj definicję z węzłem. Grupy, których cechy mają w węźle wagę < 30, to sprzeczności. Trafiają do nakładki jako przekonania `Told(player)`, a sceptycy je korygują.
- `X` nieznane, a najlepsze dopasowanie definicji ≥ 0,70: lokalny synonim (leksem `local`, źródło gracz).
- W pozostałych przypadkach: prywatne proto-pojęcie z pierwszą cechą każdej grupy. Postać mówi o nim tylko ze źródłem (`the stranger told me about a snarg`).

Round-trip: `understand(describe(id, 2))` musi zwrócić `id`. Wynik makiety wynosił 455 z 785 liści z cechami (58%), cel przed wejściem do gry to 95%, a wynik z 2026-12-19 to 99%. Pary mylone i sugestie cech są w zakładce Jakość makiety i w `crates/worldgraph/tests/golden/roundtrip.tsv`.

## 7. Podobieństwo

Ważony Jaccard z IDF, bez flag `animate` i `edible`:

`sim(a,b) = Σ_k min(wa,wb)·IDF(k) / Σ_k max(wa,wb)·IDF(k)`

W `crates/worldgraph/tests/golden/describe.tsv` podobieństwo jest w promilach (float w makiecie). Port na liczbach całkowitych może się różnić o ±2‰, więc test porównuje z tolerancją, ale kolejność trzech najbliższych musi być ta sama.

## 8. Egzemplarze

`Instance { id, kind: NodeId, name, at: NodeId, over: [(FeatId,u8)], states, count, owner }`.

- `eff(inst)` = `eff(kind)` z nadpisaniami według tych samych zasad co dziedziczenie (sekcja 3, krok 4).
- Opis egzemplarza: `the` + jeden przymiotnik z nadpisań + rodzaj + `with ...` z pierwszej nadpisanej części: `the fierce boar with a broken tusk`.
- Kto widział egzemplarz (`seen.tsv`, w grze z pamięci postaci), zna go po nazwie i porównuje twierdzenia z egzemplarzem. Reszta porównuje z rodzajem.

## 9. Nakładka postaci i Check

```
Overlay  { words: bitset<LexId>, beliefs: Vec<Belief> (limit 256), protos: Vec<Proto> (limit 16),
           interest: [u8; 12], credulity: u8, trust: Vec<(PersonId,u8)> }
Belief   { subject: Inst|Kind, claim: Feat|Rel|Exists, polarity: bool, cert: u8,
           source: Saw|Did|Told(p)|Legend|Inferred, ops: SmallVec<Op>, day: u32 }
```

**Znajomość słowa** (makieta, zanim powstanie bitset): `base = 92 (S) | 55 (C) | 45 (B)`, plus `(zainteresowanie domeną − 50)/2`, plus 20 dla starszych przy C i B. Postać zna słowo, gdy `hash(postać|węzeł) % 100 < base` (FNV-1a 32). Bez słowa poziom opisu zależy od zainteresowania: co najmniej 60 daje poziom 2, co najmniej 40 poziom 1, poniżej poziom 0.

**Check**, czyli wiarygodność twierdzenia w liczbach całkowitych:

```
score = 20 + zaufanie/2 + łatwowierność/2 − zaskoczenie + dowód + legenda
dowód   = 60, gdy pokazano dowód (trofeum, sam widział)
legenda = (źródło to legenda) ? 20 dla starszych + 10 dla łatwowierności ≥ 70 : 0
≥ 60 przyjmuje · 30..59 wątpi · < 30 odrzuca i koryguje z własnej wiedzy
```

Zaskoczenie:

| twierdzenie | zaskoczenie |
|---|---|
| cecha skalarna | `kroki = |idx(twierdzone) − idx(oczekiwane)|` na skali wymiaru. 0 kroków daje 0, 1 krok 15, każdy kolejny +30. Brak wartości daje 20 |
| cecha nieskalarna | jawnie wyłączona: 60 dla świadka, 45 dla reszty. Waga ≥ 50 daje 0, waga > 0 daje 15, brak cechy 25 |
| istnienie bytu B | prawda: 30 (łatwowierność ≥ 60) albo 50. Fałsz: 55 (≥ 70), 40 (≥ 60) albo 5 |
| relacja | byt B: jak istnienie. Świadek na miejscu: 70. Zgodna z grafem: 0. Pasuje przez `has_part`: 10. Graf mówi co innego: 40. Brak wiedzy: 25 |
| czyn gracza | `20 + max(0, ryzyko) × 30`, gdzie `ryzyko = zagrożenie celu + (rozmiar ≥ huge ? 1 : 0) − siła narzędzia` |

Skale: `size tiny small medium big huge house`, `danger harmless wary dangerous deadly`, `strength weak strong mighty`, `speed slow quick`, `age young new old ancient`, `temp cold cool warm hot burning`, `value cheap dear precious`, `weight light heavy`, `wealth poor rich`.

Zaufanie: z `trust.tsv`, domyślnie 50. Gracz 50. Legenda 75 dla starszych, 40 dla reszty. Zaufanie rośnie, gdy twierdzenia źródła się potwierdzają, i spada przy kłamstwach (Z24).

Korekta przy odrzuceniu jest wypowiedzią z grafu. Rozmiar daje `No boar gets that big. It'd be about as big as a cow, no more.`, gdzie porównanie bierze zwierzę z oczekiwanym rozmiarem. Relacja daje `No, wolves stay in the forest.`, a czyn `With your bare hands? You'd need a crossbow for that beast.`

Golden: `crates/worldgraph/tests/golden/check.tsv` (9 twierdzeń × 7 postaci, z dowodem i bez).

## 10. Plotki

Fakt to relacja z `rels.tsv` o nazwie z `RUMREL`. Łańcuch to maksymalnie 6 postaci w kolejności losowej.

1. Pierwszy mówca: pewność 80 (S), 62 (C), 38 (B), 25 (F). Dla B mówi `My grandmother used to say ...`.
2. Każdy następny słuchacz najpierw robi Check: `zaskoczenie = kroki wzmocnienia (jak cecha skalarna) + 15 za przesunięcie miejsca + (B ? 15 przy łatwowierności ≥ 60, inaczej 40)`. Poniżej 30 odrzuca, mówi korektę i plotka gaśnie. Od 30 do 59 przyjmuje z wątpliwością (pewność −8).
3. Potem jedna operacja z losowania:
   - wzmocnienie rozmiaru o jeden krok (`as big as a cow`, na końcu `as big as a house`), tylko dla stworzeń;
   - przesunięcie miejsca na jedno z 3 najbardziej podobnych miejsc;
   - opis zamiast słowa, gdy słuchacz nie zna słowa;
   - albo bez zmian.
4. Pewność spada o 6–11. Zwrot zależy od pewności: od 85 bez zwrotu, od 65 `I heard`, od 45 `They say`, od 25 `Folk whisper that`, poniżej `Some fool told me`. Z szansą 35% mówca cytuje poprzednika (`Ida told me ...`).
5. Każda operacja jest zapisana w `Belief.ops`, więc każde przekłamanie ma źródło i powód.

W makiecie losowanie to mulberry32 z ziarnem. W grze zastąp je `kernel::draw` z własnym SALT. Plik `crates/worldgraph/tests/golden/rumour.tsv` jest wtedy tylko wzorem zachowania i trzeba go wygenerować na nowo z Rusta.

## 11. Ramy w rozmowie i zadaniach

**Rozwiązanie roli:** wartość ustalona w specjalizacji wygrywa. W przeciwnym razie kandydaci to liście pod typem roli, a gdy są cechy wymagane, mają co najmniej jedną z wagą ≥ 30. Sortowanie: najpierw `S`, potem malejąco po najlepszej wadze. Bez cech wymaganych tylko liście `S` w kolejności drzewa. Miejsce bez wartości bierze `lives_in` celu, a wynik bez wartości bierze liście z `from:<cel>`.

**Rozmowa z ramy** (`crates/worldgraph/tests/golden/frames.tsv`):
- `What do you need to <czynność> <cel|wynik>?` daje narzędzia (tylko ustalone albo z cechami wymaganymi), materiał, monetę i miejsce;
- `Who <czynność w 3. os.> around here?` daje postać, która ma rolę agenta;
- `What do you get from it?` daje wynik.

**Zadanie:** dla ramy `hunt` albo `fight`, gdy istnieje egzemplarz, którego rodzaj pasuje do celu: `WANTED: someone to hunt the fierce boar with a broken tusk, seen in the fields. Bring the tusk as proof. Reward: N coins.` Nagroda: `10 + 12 × idx(danger) + 6 × idx(size)`.

**Dowód:** skutek ramy daje trofeum (`from:<cel>`). Pokazanie go to `dowód = 60` w Check.

## 12. Ceny

> 2026-12-19: cena bazowa to `coins:` z wpisu pojęcia albo jego rodzaju, w monetach gry; wtedy `chain` się nie liczy. Bez `coins:` baza wynosi 2 dla jedzenia i 5 dla reszty. `value:cheap/dear/precious` wynika z ceny (`band` w `schema.txt`), a nie odwrotnie. Reszta wzoru obowiązuje.

```
base   = coins | 2 (jedzenie bez ceny) | 5 (reszta bez ceny)
chain  = liczba kroków made: / made_of do surowca, maks. 3          (+25% za krok)
scarc  = 60 − dostępność (zwykle 60, zakres 5..100; liczy ją miasto, nie graf)
dist   = +50% dla C albo from:far
season = +20% zimą dla produce i dairy
price  = max(1, round(base × (100 + 25·chain + scarc + dist + season) / 100))
```

Postać komentuje zmianę od 15% (`Flour's dear since the mill flooded.`). Komentuje ta, która towar robi albo sprzedaje, a domyślnie karczmarka. Golden: `crates/worldgraph/tests/golden/prices.tsv`.

## 13. Struktura w Ruście (propozycja dla Z19)

```rust
pub struct NodeId(pub u16); pub struct FeatId(pub u16); pub struct DimId(pub u8);
pub enum Reality { Sim, Canon, Belief, Story }
pub struct Node  { key: &'static str, parent: Option<NodeId>, reality: Reality, depth: u8,
                   dom: Domain, own: &'static [(FeatId,u8)], eff: &'static [(FeatId,u8)] }
pub struct Graph { nodes: &'static [Node], feats: &'static [Feat], by_feat: &'static [&'static [NodeId]],
                   idf: &'static [u16], rels: &'static [Rel], children: &'static [&'static [NodeId]],
                   frames: &'static [Frame], acts: &'static [Act] }
```

`build.rs` czyta pakiety, waliduje je, dopisuje `ids.lock` i generuje statyczne tablice. W runtime nie ma parsowania.
