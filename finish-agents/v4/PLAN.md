# PLAN WYKONAWCZY: Lingua v4 w `uknown-lingua`

Wersja planu: 2026-12-19. Stan kodu: zrzut z 2026-12-19 (830 plików, 297 tys. linii).
Dokument towarzyszący: `PROMPT-lingua-dziury.md` (pakiety P0–P9, tu nazywane Falą 0).
Wzorzec zachowania: makieta „Lingua v4: makieta potoku” (HTML + JS). Odpowiedzi makiety są cytowane w scenariuszach testowych w sekcji Z18.

---

## 0. Jak czytać ten plan

- **Kotwica nadrzędna to nazwa funkcji, typu albo wzorzec `match`.** Numery linii pochodzą ze zrzutu i są pomocnicze.
- Znacznik **[ZWERYFIKUJ]** oznacza miejsce, którego autor planu nie widział w kodzie (głównie `crates/town/src/speech.rs`, pominięty w zrzucie jako zbyt duży, oraz `docs/lingua.md`). Agent najpierw sprawdza stan faktyczny. Jeśli różni się od założenia, **zatrzymuje się i raportuje** zamiast zgadywać.
- Każdy pakiet ma: cel, pliki, kroki, typy i sygnatury, testy, kryterium akceptacji, zakazy.
- Pakiety mają numery Z1–Z18 zgodne z listą zmian. Kolejność wykonania wyznaczają fale (sekcja 3), nie numery.

## 1. Zespół i przydział

| Agent | Model | Wysiłek | Rola |
|---|---|---|---|
| **S1** | Sonnet | medium | Architekt formatu: MCL, kanon świata, uczenie konstrukcji, teoria umysłu, egzekwowanie źródeł. **Integrator `reply.rs`.** |
| **S2** | Sonnet | medium | Architekt umysłu: pamięć decyzji, kontrakt `Basis`, jedno zapytanie do wiedzy, pragmatyka. |
| **H1** | Haiku | high | Ślad potoku, konsolidacja nocna, zasiew wiedzy o kanonie, inicjatywa. |
| **H2** | Haiku | high | Testy i scenariusze, spójność przekonań, wiarygodność treści, zamknięcie golden. |
| **H3** | Haiku | high | Normy i zobowiązania, rodzajnik i odesłania, uczenie pojęć, odpowiedzi o kanonie. |

Zasada przydziału: Sonnet dostaje pakiety, w których trzeba **zaprojektować kontrakt** albo zmienić format używany przez inne crate'y. Haiku dostaje pakiety o zamkniętym zakresie, z podanymi sygnaturami i testami. Żaden pakiet Haiku nie zaczyna się, zanim kontrakt, od którego zależy, nie jest zmergowany.

Limit równoległości: 5 agentów, każdy ma najwyżej jeden pakiet naraz.

## 2. Reguły wspólne (obowiązują wszystkich)

1. **Rdzeń bez floatów, zegara, plików i `HashMap`** w `lingua`, `know`, `kernel` i logice `town` (`crates/lingua/src/lib.rs`, nagłówek).
2. **Determinizm.** Losowość tylko przez `kernel::draw` / `kernel::draw_below` z `kernel::rng::stream` i własną solą pakietu (`const SALT: u64 = 0x....;`, wzór w `crates/town/src/turns.rs`). Nowy pakiet nie może zużywać losowań z istniejących strumieni.
3. **Dopisywanie tylko na końcu**: `enum Concept` i `Concept::MORE` (`crates/lingua/src/concepts.rs`), `CONCEPTS` (`crates/lingua/src/mcl/table.rs`, dziś `[Entry; 333]`), `mcl::Act::ALL` (`[Act; 37]`), `memory::Kind::ALL` (`[Kind; 7]`), `Organic::NAMES` (`[&str; 17]`). **`Concept::ALL` (115) jest nietykalne.**
4. **Każde nowe zachowanie za przełącznikiem** `Organic` (`crates/town/src/features.rs`). Przy wyłączonym przełączniku żaden hash i żaden plik `golden/*` nie może się zmienić. Nowe przełączniki tego planu: `canon`, `norms`, `learning`, `basis` (dopisywane na końcu `NAMES`, w `Organic::all()` i w `field()`).
5. **Bramka czytania zwrotnego.** Każde nowe sformułowanie musi być czytane przez czytnik jako ta sama wiadomość (`crates/lingua/src/english/roundtrip_tests.rs`, `realize::dress` w `realize.rs:1569`).
6. **Antymitomania.** Odpowiedź twierdząca może pochodzić tylko z: przekonania, pamięci, stanu świata, modelu siebie, wniosku oznaczonego jako wniosek albo świadomego kłamstwa z motywem. Od Z5 każda część odpowiedzi niesie `Basis`.
7. **Gałęzie i commity.** Gałąź `v4/Z<nr>-<slug>`. Jeden pakiet = jeden PR. Opis PR według szablonu z sekcji 6.
8. **Pliki gorące** mają właściciela (tabela w sekcji 4). Kto nie jest właścicielem, zmienia taki plik tylko w miejscach wskazanych w swoim pakiecie i mergeuje po właścicielu.
9. **Bramki przed PR**: `cargo test -p lingua -p know -p town -p app-headless`, `python scripts/check-talk.py` (istniejące zestawy), scenariusz pakietu z `docs/dialogs/v4-*.txt`.
10. **Stop i raport**, gdy: kotwica nie istnieje, [ZWERYFIKUJ] się nie potwierdza, zmiana wymagałaby ruszenia `world` poza wskazanym zakresem albo golden przesuwa się przy wyłączonym przełączniku.

## 3. Fale i zależności

```
Fala 0  (P0–P9 z PROMPT-lingua-dziury.md, jeśli jeszcze nie zrobione)
Fala 1  kontrakty:        S1 Z3   S2 Z5   H1 Z17   H2 Z18a   H3 Z13
Fala 2  świat i pamięć:   S1 Z1   S2 Z6a  H1 Z7    H2 Z9     H3 Z16
Fala 3  wiedza i uczenie: S1 Z12  S2 Z6b  H1 Z2    H2 Z8     H3 Z11
Fala 4  zachowanie:       S1 Z10+Z4  S2 Z15  H1 Z14  H2 Z18b  H3 Z2b
```

Zależności twarde:

- Z1 wymaga Z3 (warianty `Ent::Canon`, `Ent::Kind`, `Source::Legend`).
- Z2, Z8, Z2b wymagają Z1.
- Z6a, Z4, Z18a (sprawdzanie źródeł) wymagają Z5 (typ `Basis`).
- Z6b wymaga Z6a. Z4 wymaga Z6b.
- Z10 wymaga Z9. Z14 wymaga Z13. Z15 wymaga Z5.
- Z11 i Z12 dzielą `repertoire.rs`: Z11 merguje pierwszy, Z12 rebase.

Bramka fali: wszystkie PR fali zmergowane, pełne testy zielone, macierz z P0 nie spadła w żadnej komórce. Dopiero wtedy startuje następna fala.

### Fala 0 (jeśli P0–P9 nie są zrobione)

| Agent | Pakiety z `PROMPT-lingua-dziury.md` |
|---|---|
| S1 | P3 (test diagnostyczny i rozliczenie zlecenia ze słów), P9 (adapter zapytań) |
| S2 | P2 (pamięć ogłoszenia, praca u autora), P5 (przyszłość) |
| H1 | P0 (scenariusz właściciela, macierz), P8 (warianty wstępów) |
| H2 | P1 („just” w `recall.rs`), P4 (kalendarz) |
| H3 | P7 (ontologia), P6 (odmowa z powodem) |

Kolejność merge do `reply.rs` w Fali 0: P6 → P2 → P5 → P3 → P9.

## 4. Pliki gorące i właściciele

| Plik | Właściciel | Kto jeszcze dotyka (i gdzie) |
|---|---|---|
| `crates/town/src/reply.rs` | **S1** | S2: `ReplyPart` (206) i nowe ramię zapytań w `respond_one` (1486). H3: ramię `Act::Promise` (ok. 1826). H1: pole `trace` w `Trade` (133). |
| `crates/lingua/src/mcl/*` | **S1** | nikt |
| `crates/town/src/memory.rs` | **S2** | H1: `Memory::consolidate` (nowa funkcja na końcu `impl Memory`) |
| `crates/town/src/answers/*` | **S2** | H3: nowy plik `answers/canon.rs`, helper w `answers/common.rs` |
| `crates/town/src/repertoire.rs` | **H3** (Z11), potem **S1** (Z12) | |
| `crates/town/src/hear.rs` | **H2** | S1 (Z10): gałąź postaw w `normalise_line` (79) |
| `crates/know/src/*` | **H2** | S1 (Z10): `Evidence::Opinion` |
| `crates/town/src/features.rs` | kto pierwszy, dopisuje na końcu | wszyscy; konflikt rozwiązuje się przez rebase |
| `crates/app-headless/src/dialogs/*`, `scripts/check-talk.py`, `docs/dialogs/*` | **H2** | H1: `chatlab/inspect.rs` |
| `crates/world/src/*`, `crates/genesis/src/*` | **S1** | nikt |

---

## 5. Pakiety

### Z3. MCL: odniesienie generyczne, byt kanoniczny, źródło „legenda” — S1, Fala 1

**Cel.** Graf znaczenia musi umieć zapisać „Dragons live in the mountains.” (rodzaj, nie egzemplarz), odwołać się do bytu spoza symulacji (król) i oznaczyć legendę jako źródło.

**Pliki:** `crates/lingua/src/mcl/{mod,text,bytes,valid,canon,gist,ladder,table}.rs`, `crates/lingua/src/concepts.rs`, `crates/lingua/src/english/{adapt,frame,realize,noungroup,entry}.rs`, `docs/mcl-examples.txt`, `scripts/mcl-check.py`.

**Kroki.**

1. `mcl/mod.rs`: `pub const VERSION: u16 = 2;` → `3`. `TEXT_TAG` zostaje `"mcl1"`.
2. `enum Ent` (mod.rs ok. 207): dopisz **na końcu** dwa warianty:
   ```rust
   /// A kind spoken of as a kind: "dragons", "boars".
   Kind(Concept),
   /// An entry of the world's canon that the simulation does not hold.
   Canon(u32),
   ```
3. `enum Source` (mod.rs 123): dopisz na końcu `Legend`.
4. `text.rs`: `ent_text` (41) i `parse` (258): forma tekstowa `K <ConceptName>` i `C <id>`; nagłówek źródła `s:Legend`. Trzymaj konwencję istniejących tokenów (`En speaker`, `En D Apple`).
5. `bytes.rs`: `to_bytes` (159) i `from_bytes` (400): nowe tagi dla obu wariantów i źródła. `from_bytes` **musi nadal czytać wersję 2**.
6. `valid.rs::validate` (33): `Ent::Kind(c)` jest poprawne tylko dla klas `Thing | Animal | Person | Trade | Place | Material` (`legend::Class`, legend.rs 9).
7. `ladder.rs`: szczebel źródła `Legend` = 1 (jak `Rumour`). Szczebel bytu `Kind` = 2, `Canon` = 4.
8. `gist.rs::Gist::of`: `Ent::Kind` i `Ent::Canon` trafiają na listę „czego miasto nie trzyma” w wąskim `Claim::try_from_message` (know/src/claim.rs 161), a są przyjmowane przez `try_from_message_wide` (168).
9. Koncepty na końcu `table.rs` i `Concept::MORE`: `Dragon` (Animal), `King` (Person), `Sea` (Place), `Capital` (Place), `Mountains` (Place), `Legend` (Thing), `Exist` (Event; najpierw sprawdź `legend::concept("Exist")`, jeśli istnieje, nie dubluj), `Animal` (jeśli P7 nie dodał). Relacje w `mcl/dict.rs` (`row!`): `Dragon => [KindOf: "Animal", FoundAt: "Mountains"]`, `King => [KindOf: "Person"]`. Lematy w `english/entry.rs`.
10. Czytnik: podmiot w liczbie mnogiej bez określnika + czas teraźniejszy albo „Do <plural> exist?” → `Ent::Kind` (`english/frame.rs`, `adapt.rs::reading_to_mcl`). „the dragon” bez wcześniejszej wzmianki w kontekście też → `Kind`.
11. Realizer: `Ent::Kind(c)` → goła liczba mnoga („dragons”); w pozycji dopełnienia po `see`/`kill` → „a dragon” (`noungroup.rs`, `realize.rs`).

**Testy.** `mcl/tests.rs`: runda tekst i bajty dla każdego nowego wariantu; bajty v2 nadal się dekodują; `canonical` stabilne. `roundtrip_tests.rs`: „Dragons live in the mountains.”, „Do dragons exist?”, „I have never seen a dragon.”. Zaktualizuj `docs/mcl-examples.txt` i uruchom `scripts/mcl-check.py`.

**Akceptacja.** Wszystkie istniejące testy `lingua` zielone bez zmian oczekiwań (poza licznikami długości tablic). Żaden golden się nie przesuwa.

**Zakazy.** Nie zmieniaj istniejących wariantów `Ent`, `Act`, `Role`. Nie dodawaj aktu „Narrate”: legenda to źródło, nie akt.

---

### Z5. Pamięć własnych wypowiedzi i decyzji, kontrakt `Basis` — S2, Fala 1

**Cel.** Postać pamięta, co sama powiedziała i dlaczego zdecydowała tak, a nie inaczej. Powód jest wiadomością MCL, więc „Why did you refuse?” odpowiada zwykłe zapytanie do pamięci. Każda część odpowiedzi niesie informację, na czym się opiera.

**Pliki:** `crates/town/src/memory.rs`, nowy `crates/town/src/basis.rs`, `crates/town/src/reply.rs` (tylko `ReplyPart`, `Turn::of`, `Turn::one`), `crates/town/src/answers/{requests,own,recall}.rs`, `crates/lingua/src/english/recall.rs`, `crates/town/src/lib.rs` (`mod basis;`).

**Kroki.**

1. `basis.rs`:
   ```rust
   /// What a part of a reply rests on. `Unset` is an error once the switch `basis` is on.
   #[derive(Clone, Copy, PartialEq, Eq, Debug)]
   pub enum Basis {
       Unset,
       Formula,                 // a greeting, thanks, an acknowledgement
       SelfModel,               // name, trade, home, routine of the one who answers
       World(&'static str),     // the clock, the calendar, the weather, the stock in front of them
       Held(u64),               // key of a `know::Held` claim
       Mem(u64),                // fingerprint of a `memory::Mem`
       Canon(u32),              // through a held claim about a canon entry
       Told(kernel::PersonId),  // reported with its teller
       Inferred(&'static str),  // name of the rule
       Lie(&'static str),       // motive
   }
   ```
2. `reply.rs::ReplyPart` (206): dopisz na końcu `pub(crate) basis: Basis` i `pub(crate) why: Option<lingua::mcl::Message>`. `Turn::of` (264) i `Turn::one` ustawiają `Basis::Unset`, `None`. Dodaj `Turn::with_basis(self, Basis) -> Turn` i `Turn::because(self, Message) -> Turn`.
3. `memory.rs`: `enum Kind` (21): dopisz `Decision` na końcu; `ALL` → `[Kind; 8]`, `NAMES` + `"decision"`. `struct Mem` (86): pole `pub why: Option<Message>`. `Mem::line` (130) i `parse_line` (148): nowe pole jako opcjonalny ostatni segment; stare linie `UK-MEM-1|...` muszą się nadal parsować. `fingerprint` (176) bez zmian dla istniejących rodzajów.
4. Nowy konstruktor: `pub fn decision(holder: PersonId, other: PersonId, decided: &Message, why: &Message, when: When, p: &Profile) -> Option<Mem>` (wzór: `memory::talk` 328).
5. **[ZWERYFIKUJ]** w `crates/town/src/speech.rs`: czy własna wypowiedź rezydenta jest notowana jako `Kind::Move` z `Ev::Did` (szukaj wywołań `memory::heard(` i `Memory::note(`). Jeśli notowane są tylko linie usłyszane, dodaj `pub fn said(holder, listener, said: &Message, when, p) -> Option<Mem>` i wywołaj w miejscu dostarczenia odpowiedzi (tam, gdzie `tr.recalled` jest zdejmowane).
6. Powody odmów: w `reply.rs` ramię `Name` + `owner == Addressee` (ok. 1728), `answers/own.rs::withhold` (259), `answers/requests.rs::reply`. Każda odmowa zwraca `why`: wiadomość zbudowaną przez `Say::...message()` (np. `Know`, agent speaker, patient addressee, negative). Przy dostarczeniu zapisz `memory::decision`.
7. Czytnik `english/recall.rs`: nowe kształty całej linii: „Why?”, „Why not?”, „Why did you refuse?”, „Why did you say that?”, „Why won't you tell me?” → wiadomość `AskWh` o rolę `Cause` zdarzenia `Refuse`/`Say` (sprawdź `Role::ALL` w mcl/mod.rs 136; jeśli brak `Cause`, użyj `Wh::Why` po stronie angielskiej tak jak dziś).
8. `answers/recall.rs::answer` (944): jeśli pytanie o przyczynę → ostatni `Mem` rodzaju `Decision` dla pary w tej rozmowie (`a.since`) → „Because ” + realizacja `why`. Brak takiego → „Why what?” (formuła, `Basis::Formula`).

**Testy.** `memory.rs`: runda `line`/`parse_line` z `why`; stara linia bez pola. `answers/recall.rs`: odmowa imienia, potem „Why did you refuse?” → „Because I do not know you.”. Scenariusz `docs/dialogs/v4-name.txt` (Z18a).

**Akceptacja.** Przy przełączniku `basis` wyłączonym: zero zmian w golden. Typ `Basis` dostępny dla pozostałych agentów na koniec Fali 1.

---

### Z17. Jednolity ślad potoku — H1, Fala 1

**Cel.** Jedno polecenie pokazuje, co potok zrobił z linią: czytnik, konstrukcja, wiadomość, intencja, rodzaj dialogu, źródło odpowiedzi, tekst.

**Pliki:** nowy `crates/town/src/trace.rs`, `crates/town/src/reply.rs` (pole w `Trade` + zapis w `respond`), `crates/app-headless/src/chatlab/{inspect,session}.rs`.

**Kroki.**

1. `trace.rs`:
   ```rust
   pub const STAGES: [&str; 8] = ["read", "construction", "message", "intention", "dialogue", "source", "plan", "text"];
   #[derive(Clone, Debug, Default)]
   pub struct Trace { pub stages: Vec<(&'static str, String)> }   // at most 16
   impl Trace { pub fn push(&mut self, stage: &'static str, text: String) { if self.stages.len() < 16 { self.stages.push((stage, text)); } } }
   ```
   Ślad nie wchodzi do żadnego hasha.
2. `reply.rs::Trade` (133): dopisz na końcu `pub trace: Option<&'a std::cell::RefCell<crate::trace::Trace>>`; `Trade::OLD` → `trace: None`.
3. `reply.rs::respond` (872): gdy `tr.trace` jest `Some`, zapisz:
   - `read`: liczba odczytów, `heard.unknown`, `heard.unsupported`;
   - `construction`: `lingua::english::graph::view(text, cx).construction` (graph/mod.rs 309) **[ZWERYFIKUJ]**, czy `respond` ma dostęp do tekstu; jeśli nie, zapis robi wywołujący w `speech.rs`;
   - `message`: `Message::spell()` pierwszego odczytu (`lingua::english::speech::heard(r).0`);
   - `intention`: nazwa reguły z `intention::meant` (intention.rs 293), jeśli zadziałała;
   - `dialogue`: `format!("{dialogue:?}")`;
   - `source`: `recalled` / `family` / `arm` oraz `Basis` pierwszej części (po Z5);
   - `plan`: akt i predykat `turn.plan()`.
4. `chatlab/inspect.rs` (23): `Command::Why` dokleja `Event::Why { key: format!("stage.{name}"), value }` dla każdego etapu.

**Testy.** `chatlab/mod.rs`: skrypt z jedną linią i `/why` zawiera klucze `stage.message` i `stage.dialogue`.

**Akceptacja.** `/why` po każdej linii pokazuje co najmniej 5 etapów. Zero zmian w golden.

---

### Z18a. Scenariusze v4 i sprawdzanie źródeł — H2, Fala 1

**Cel.** Każdy pakiet ma scenariusz czerwony przed i zielony po. Narzędzie dialogowe umie sprawdzić `Basis`.

**Pliki:** `docs/dialogs/v4-*.txt` (nowe), `crates/app-headless/src/dialogs/{scenario,judge,report}.rs`, `scripts/check-talk.py` (`CHECK_KINDS`), `scripts/test_check_talk.py`.

**Kroki.**

1. Format jak `docs/dialogs/gaps.txt` (`suite`, `seed`, `profile dev-talk`, `time`, `scenario`, `resident role`, `say`, `wait`) plus linie sprawdzeń używane w `conversations-50.txt` (`expect`, `reject`).
2. Nowy rodzaj sprawdzenia `basis <wartość>` w `check-talk.py::CHECK_KINDS` i w `dialogs/judge.rs`: porównuje nazwę wariantu `Basis` pierwszej części odpowiedzi (`formula`, `self`, `world`, `held`, `mem`, `canon`, `told`, `inferred`). Do czasu merge Z5 sprawdzenie jest pomijane z ostrzeżeniem.
3. Pliki i treść (oczekiwania wzięte z makiety; `expect` to fragment tekstu, bez rozróżniania wielkości liter):

   **`v4-name.txt`** (rezydent o `character.suspicion >= 65`)
   ```
   say Hi, what is your name?      expect know you          basis mem
   say Why did you refuse?         expect Because           basis mem
   say I am Tom.                   expect Tom               expect My name is
   say What is your name?          expect My name is        basis self
   ```
   **`v4-memory.txt`**
   ```
   say What do you do?             basis self
   say What did I just ask?        expect What do you do    basis mem
   ```
   **`v4-time.txt`**
   ```
   say What day is it?             expect day of            basis world
   say What will you do tomorrow?  expect tomorrow          basis self
   ```
   **`v4-norms.txt`** (rezydent = autor zlecenia dzika; dzik żyje)
   ```
   say Do you have any jobs?       expect kill the boar     expect coins   basis held
   say I will kill the boar.       expect pay               expect when
   say I killed the boar.          expect proof|meat        reject Thank
   place wild ; (zabicie dzika poleceniem sceny) ; place farm
   say I killed the boar.          expect coins             basis held
   ```
   **`v4-canon.txt`**
   ```
   resident (wiek >= 60)   say Have you heard of dragons?   expect grandfather|stories|never   basis told|held
   resident role trader    say Who is the king?             expect king                        basis told
   resident role builder   say Where is the sea?            expect don't know|can't say        expect might know
   resident role builder   say There is a dragon in the forest!   expect doubt|hard to believe
   ```
   **`v4-learning.txt`**
   ```
   say A crossbow is a kind of bow.    expect did not know|remember
   say What is a crossbow?             expect kind of bow      basis told
   (inny rezydent) say What is a crossbow?   expect don't know|What is
   say Fancy a drink?                  expect Do you mean
   say yes                             reject understand
   say Fancy an ale?                   reject Do you mean
   ```
   **`v4-gossip.txt`** (świadek zabicia, noc, inny rezydent)
   ```
   say Who killed the boar?        expect says|told me       basis told
   say What do people say about me?   expect says|told me
   ```
4. Dodaj zestawy do `scripts/gate.ps1` jako nieblokujące do końca Fali 4 (raport: ile sprawdzeń przechodzi).

**Akceptacja.** Pliki się parsują, zestaw uruchamia się w `uknown-headless dialogs --suite ...`, raport pokazuje stan bazowy (większość czerwona).

---

### Z13. Normy: obietnica tworzy zobowiązanie — H3, Fala 1

**Cel.** „I will kill the boar.” powiedziane autorowi zlecenia zawiera umowę. Zobowiązanie warunkowe („zapłacę, gdy zabijesz”) istnieje jako dana, jest rozliczane i widoczne w odpowiedziach o planach i długach.

**Pliki:** nowy `crates/town/src/norms.rs`, `crates/town/src/reply.rs` (ramię `Act::Promise`, ok. 1826), `crates/town/src/request.rs`, `crates/town/src/lib.rs`, `crates/town/src/features.rs` (przełącznik `norms`), `crates/town/src/answers/families.rs` (źródło `Debt`).

**Kroki.**

1. `norms.rs`:
   ```rust
   #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum DutyStatus { Open, Done, Broken, Void }
   #[derive(Clone, Debug)]
   pub struct Duty { pub id: u32, pub debtor: PersonId, pub creditor: PersonId,
       pub content: Message, pub condition: Option<Message>, pub due_day: Option<u32>,
       pub status: DutyStatus, pub made: GameTime, pub request: Option<u32> }
   pub const MAX_DUTIES: usize = 64;
   #[derive(Clone, Debug, Default)] pub struct Duties { list: Vec<Duty> }
   impl Duties {
       pub fn promised(&mut self, speaker: PersonId, listener: PersonId, m: &Message, now: GameTime) -> Option<u32>;
       pub fn between(&self, a: PersonId, b: PersonId) -> Vec<&Duty>;
       pub fn of(&self, debtor: PersonId) -> Vec<&Duty>;
       pub fn settle(&mut self, minds: &know::Minds, today: u32) -> Vec<u32>;   // ids done or broken
       pub fn hash_into(&self, h: &mut Hash64);                                  // nothing when empty
   }
   ```
   `promised` przyjmuje: akt `Promise`, albo `Assert` z agentem `speaker`, czasem `Tense::Future` i modalnością `None | Intend`. `settle`: zobowiązanie jest `Done`, gdy wierzyciel trzyma przekonanie spełniające `crate::claims::does` (claims.rs 183) wobec `Claim::try_from_message_wide(&content)` z pewnością co najmniej 60%; `Broken`, gdy minął `due_day`.
2. `reply.rs`: dzisiejsze ramię `Act::Promise if ... Bring | Give` zwraca `Deed::Promise { what, due_day }`. Rozszerz warunek na każdy predykat, gdy `tr.norms` (nowe pole `bool` w `Trade`, na końcu). **[ZWERYFIKUJ]** gdzie `Deed::Promise` jest stosowany (`grep -rn "Deed::Promise" crates/town/src`); tam dodaj wywołanie `Duties::promised`.
3. Połączenie ze zleceniem: jeśli treść obietnicy pokrywa się z `Request.want` otwartego zlecenia, które słuchacz wspiera (`r.backs(me)`, `claims::does` na `r.deed_by(asker)`), wywołaj istniejące `Life::take_up(taker, with, id, ask = r.reward(), cause, cx)` (request.rs 251) i zapisz `Duty { request: Some(id), condition: Some(deed), .. }` dla autora (zapłata). Odpowiedź: „I will pay you N coins when you kill the boar.” przez `Say` (jeśli realizer nie składa zdania czasowego, dwa zdania: „Good.” + „I will pay you N coins.”).
4. `Life` trzyma `duties: Duties`; `settle` wołane tam, gdzie `request::settle` (request.rs 311). Hash tylko przy włączonym przełączniku.
5. Odpowiedzi: `answers/families.rs` dostaje zobowiązania jako dodatkowe `Debt` (pole `Trade.debts`), żeby „Do I owe you anything?” i „What did I promise?” je widziały.

**Testy.** `norms.rs`: obietnica → zobowiązanie; przyszłe twierdzenie w 1. osobie → zobowiązanie; twierdzenie o kimś innym → nic. `request.rs`: obietnica zgodna ze zleceniem → `terms` z `Answer::Agree`. Scenariusz `v4-norms.txt` (pierwsze trzy linie).

**Zakazy.** Nie zmieniaj `commitment.rs` (rezerwacje i pakty zostają osobnym mechanizmem). Nie wypłacaj nagrody poza istniejącym `request::done`.

---

### Z1. Kanon świata — S1, Fala 2

**Cel.** Świat ma spójny zbiór faktów o tym, czego symulacja nie obejmuje: stolica, król, morze, góry, smoki, przodkowie mieszkańców, legendy. Kanon powstaje z seeda. Byt kanoniczny można później wcielić do symulacji bez sprzeczności.

**Pliki:** nowy `crates/world/src/canon.rs`, `crates/world/src/lib.rs` (`pub mod canon;`, pole w `World`), nowy `crates/genesis/src/canon.rs`, `crates/genesis/src/lib.rs` (`generate_setting`, 62), `crates/genesis/src/rng.rs`, nowy `crates/town/src/canon_claims.rs`.

**Kroki.**

1. `world/src/canon.rs` (crate `world` nie zależy od `lingua`, więc fakty są typowane, nie w MCL):
   ```rust
   #[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)] pub struct CanonId(pub u32);
   #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum CanonKind { Person, Place, Creature, Legend }
   #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Reality { Offstage, Past, Rare }
   #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Dir { North, East, South, West }
   #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Rel { Rules, LivesIn, LiesToward(Dir), Saw, KinOf(crate::Kin) }
   #[derive(Clone, PartialEq, Eq, Debug)]
   pub struct Entry { pub id: CanonId, pub kind: CanonKind, pub concept: &'static str,   // legend name: "King", "Dragon"
       pub name: Option<String>, pub reality: Reality, pub days_away: u8, pub rarity_permille: u16 }
   #[derive(Clone, Copy, PartialEq, Eq, Debug)] pub enum Subject { Canon(CanonId), Person(kernel::PersonId) }
   #[derive(Clone, PartialEq, Eq, Debug)]
   pub struct Fact { pub id: u32, pub subject: Subject, pub rel: Rel, pub object: Option<CanonId>,
       pub years_ago: u16, pub reach: u8 }   // reach 0..=100: how widely known
   #[derive(Clone, PartialEq, Eq, Debug, Default)] pub struct Canon { pub entries: Vec<Entry>, pub facts: Vec<Fact> }
   impl Canon { pub fn entry(&self, id: CanonId) -> Option<&Entry>; pub fn by_concept(&self, c: &str) -> Vec<&Entry>; }
   ```
2. `World` (world/src/lib.rs 327): pole `pub canon: canon::Canon` na końcu. Wszystkie konstruktory `World { .. }` w testach dostają `canon: Default::default()` (`grep -rn "World {" crates`).
3. `genesis/src/canon.rs`: `pub fn generate(params: &Params, world: &World) -> Canon` z **własnym strumieniem losowań** (dodaj stałą w `genesis/src/rng.rs`; nie zużywaj istniejących). Zawartość minimalna: stolica (nazwa z `genesis/src/names.rs`), król (`Rules` stolicę), morze (`LiesToward`), góry (`LiesToward`), smoki (`Creature`, `Reality::Rare`, `rarity_permille <= 5`, `LivesIn` góry), 3–6 legend, oraz dla każdej osoby w wieku co najmniej 60 lat z prawdopodobieństwem 1/3 przodek (`Reality::Past`, `KinOf`) z faktem `Saw` smoka. Wywołanie na końcu `generate_setting`.
4. **Kanon nie wchodzi do digestu symulacji** (`crates/sim/src/digest.rs` bez zmian): jest czystą funkcją seeda. Golden się nie przesuwa.
5. `town/src/canon_claims.rs`: `pub fn message_of(canon: &Canon, f: &Fact) -> Option<lingua::mcl::Message>` (buduje przez `lingua::mcl::edit`; byty jako `Ent::Canon(id)`, rodzaj jako `Ent::Kind`) oraz `pub fn claim_of(...) -> Option<know::claim::Claim>` przez `try_from_message_wide`.
6. Wcielenie (interfejs + test, bez użycia w grze): `pub fn instantiate_person(world: &mut World, id: CanonId) -> Option<PersonId>`: tworzy `Person` o tym samym imieniu, usuwa wpis z `entries`, zamienia `Subject::Canon` na `Subject::Person` w faktach.
7. Rzadkie spotkanie: `pub fn appears(seed: u64, day: u32, e: &Entry) -> bool` przez `kernel::draw` (bez podpinania do symulacji).

**Testy.** `genesis`: ten sam seed daje ten sam kanon; inny seed inne imię króla; generacja reszty świata identyczna z i bez kanonu (porównaj `World` z wyzerowanym polem `canon`). `canon_claims`: każdy fakt daje poprawną wiadomość (`Message::validate`).

**Akceptacja.** `cargo test` w całym workspace zielone, golden bez zmian.

---

### Z6a. Jedno zapytanie do wiedzy, część 1 — S2, Fala 2

**Cel.** Pytanie to wiadomość z rolą pytaną. Odpowiedź to dopasowanie do rekordów z dowolnego magazynu. Pierwsze rodziny przechodzą na wspólny tor.

**Pliki:** `crates/town/src/answers/query.rs` (z P9; jeśli brak, utwórz), nowy `answers/selfmodel.rs`, `answers/{own,people}.rs`, `reply.rs::respond_one` (jedno nowe ramię), `answers/families.rs` (`AnswerFamily`, `Modes`).

**Kroki.**

1. Kontrakt:
   ```rust
   pub struct Found { pub message: Message, pub basis: Basis, pub certainty: Certainty, pub day: Option<u32>, pub teller: Option<PersonId> }
   pub struct Query<'a> { pub me: PersonId, pub asker: PersonId, pub now: GameTime, pub g: &'a Ground<'a>, pub tr: &'a Trade<'a> }
   pub fn ask(q: &Query, question: &Message) -> Vec<Found>;   // best first; ties by canonical bytes
   pub fn answer(q: &Query, question: &Message, reg: Register) -> Option<Turn>;
   ```
2. Źródła w stałej kolejności: (1) `selfmodel` (imię, zawód, dom, praca, wiek, rodzina, slot rutyny teraz i jutro jako wiadomości), (2) `Memory::recall` (memory.rs 806), (3) `Minds::held_of` (know/src/lib.rs 242) z dopasowaniem przez `Gist`, (4) `PlayerFacts::of`, (5) `g.requests` i `Duties`, (6) `chain`/`episodes` z `Trade`. Dopasowanie: ten sam koncept zdarzenia, każda rola podana w pytaniu pokrywa się (`Who::covers`, `Site::covers`, gist.rs 114/138), rola pytana jest w rekordzie wypełniona.
3. `answer`: z najlepszego `Found` buduje plan przez `Say`. Rekord z `teller` jest mową zależną („Mara told me that…”, wzór w `answers/news.rs`). Nic nie znaleziono → `None` (dalej działa drabina `answers/fallback.rs`).
4. `AnswerFamily` (families.rs): dopisz `Own`, `People`. `respond_one`: nowe ramię zaraz po bloku `family` (ok. 1553): jeśli `tr.modes.get(AnswerFamily::Own) == Mode::Selected` i pytanie dotyczy adresata → `query::answer`. Stare ramiona `answers::own` (1677) i `answers::people` (1676) zostają jako tryb `Legacy`.
5. Testy różnicowe (wzór `crates/talk/tests/talk_diff.rs`): dla każdej linii z `docs/dialogs/gaps.txt` w scenariuszach `id-*` tekst w trybie `Selected` jest taki sam jak w `Legacy` albo różnica jest wpisana do `docs/measures/query-diff.txt` z uzasadnieniem.

**Akceptacja.** Rodziny `Own` i `People` w trybie `Selected` przechodzą swoje scenariusze; każda odpowiedź ma `Basis != Unset`.

---

### Z7. Konsolidacja nocna — H1, Fala 2

**Cel.** Z powtarzających się epizodów powstaje uogólnienie („you come every morning”), a stare szczegóły zanikają.

**Pliki:** `crates/town/src/memory.rs` (nowa funkcja w `impl Memory`), miejsce porannego wywołania przy `cx.soc.minds.fade(...)` (`crates/town/src/board.rs` 356), `answers/recall.rs` (użycie `Kind::Summary`).

**Kroki.**

1. `pub fn consolidate(&mut self, who: PersonId, today: u32, p: &Profile) -> u32`: wśród rekordów starszych niż 2 dni grupuj po `(kind, druga osoba, koncept zdarzenia, miejsce)`. Grupa o liczności co najmniej 3 → jeden rekord `Kind::Summary` z aspektem `Aspect::Habit` w wiadomości i licznikiem powtórzeń (pole „how often” już istnieje w `Mem`, sprawdź nazwę w strukturze, 86). Rekordy źródłowe starsze niż 7 dni są usuwane. Zwraca liczbę utworzonych podsumowań. Kolejność deterministyczna: sortuj po fingerprincie.
2. Wywołanie raz dziennie dla każdej osoby z `Memory::people()` (546), przed zanikaniem. Tylko przy `Organic.memory`.
3. `answers/recall.rs`: pytania o częstość („How often do I come here?”, obsługa `lead::often_said`) najpierw sprawdzają `Summary`.

**Testy.** Trzy wizyty w trzech dniach → jedno `Summary` po czwartym poranku; dwie wizyty → brak. Runda `line`/`parse_line` dla `Summary`.

**Akceptacja.** Hash `Memory` (`hash_into`, 603) zmienia się tylko, gdy powstało podsumowanie; istniejące golden z pamięcią (`golden/know-*`, `town-pin-*`) bez zmian w scenariuszach krótszych niż 3 dni, a dłuższe zaktualizowane z opisem.

---

### Z9. Spójność przekonań po zdemaskowaniu — H2, Fala 2

**Cel.** Gdy ktoś okaże się kłamcą, wszystko, co postać ma od niego, traci na pewności.

**Pliki:** `crates/know/src/{held,withdraw,evidence}.rs`, `crates/town/src/request.rs` (ścieżka „found out”, ok. 422–445), `crates/town/src/deceit.rs`.

**Kroki.**

1. `know`: `pub fn discredit(&mut self, listener: PersonId, teller: PersonId, keep_permille: u16, now: GameTime) -> u32`: dla każdego przekonania `listener`, którego `teller == Some(teller)` albo `via == Some(teller)` i `evidence` to `Told | Hearsay`, mnoży pewność przez `keep_permille / 1000` (całkowitoliczbowo, przez `Unit`). Używa `Source::set_confidence` i `recompute_confidence` (evidence.rs 148, 178). Przekonania potwierdzone z niezależnego źródła (`Origins::adds_independent`, 88) tracą połowę tej korekty. Emituje `BeliefChange`. Zwraca liczbę zmienionych.
2. Wywołania: w `request.rs`, gdzie fałszywe zgłoszenie jest wykrywane i zapamiętywane jako kłamstwo (`Op::remember(p, &lie)`), dla każdego backera `discredit(backer, liar, 500, now)`. W `deceit.rs` po udanym przyłapaniu (`grep -n "challenge\|caught" crates/town/src/deceit.rs`).
3. Zaufanie: `Minds::adjust(from, to, 0, 0, -N)` (know/src/lib.rs 266) już istnieje; nie dubluj, tylko upewnij się, że jest wołane w tych samych miejscach.

**Testy.** `know/tests/provenance.rs`: trzy przekonania od A, jedno potwierdzone przez B; po `discredit` dwa spadają o połowę, trzecie o ćwierć. `request.rs`: po wykryciu kłamstwa plotka od kłamcy ma niższą pewność.

---

### Z16. Rodzajnik z wiedzy wspólnej i odesłania — H3, Fala 2

**Cel.** „a boar” przy pierwszej wzmiance, „the boar” przy kolejnej albo gdy byt jest jedyny w świecie rozmówców.

**Pliki:** `crates/town/src/answers/common.rs`, `answers/{news,place,holdings,work}.rs` (tylko miejsca budowy `Np`), `crates/town/src/context.rs` (odczyt wzmianek).

**Kroki.**

1. `common.rs`: `pub(crate) fn np_for(concept: Concept, thing: Option<u32>, ctx: &Context, unique: bool) -> Np`: zwraca `Np::The(concept)` / `Np::Det(concept, Det::The, id)`, gdy `ctx` ma wzmiankę tej rzeczy lub konceptu (`ctx.mention(RefKind::...)` zapisuje; znajdź odczyt w `context.rs` lub `lingua::english::reference::Mention`, reference.rs 35), albo `unique`; inaczej `Np::A(concept)`.
2. `unique`: prawda, gdy w `g.sim.world()` jest dokładnie jeden obiekt tego rodzaju (jeden dzik, jedna kuźnia) albo koncept jest w kanonie jako pojedynczy wpis (po Z1: `world.canon.by_concept(..).len() == 1`).
3. Zastąp bezpośrednie `Np::A(...)` / `Np::The(...)` w czterech wskazanych plikach wywołaniem helpera. Nie ruszaj `reply.rs`.
4. Zaimki osób trzecich: **nie wprowadzaj** „he/she” (świat nie modeluje płci; decyzja właściciela otwarta). Druga wzmianka tej samej osoby w jednej turze = imię.

**Testy.** `answers/news.rs`: pierwsza odpowiedź o dziku „a boar”, druga w tej samej rozmowie „the boar”. Runda czytania zwrotnego dla obu.

---

### Z12. Uczenie konstrukcji od gracza — S1, Fala 3

**Cel.** Gracz mówi „Fancy a drink?”. Postać nie zna konstrukcji, dopytuje, po potwierdzeniu ją rozumie, a po kilku użyciach sama stosuje.

**Decyzja projektowa.** Nie kompilujemy gramatyki w czasie działania. Wyuczona konstrukcja to **reguła parafrazy przypisana do osoby**, w formacie `data/intents.txt` (`wzorzec > linia kanoniczna`), dopasowywana istniejącym matcherem `english/intents.rs`. Dzięki temu wyuczona forma zawsze wskazuje znaczenie, które model już ma.

**Pliki:** `crates/lingua/src/english/intents.rs`, `crates/lingua/src/english/mod.rs` (`LanguageContext`), `crates/town/src/repertoire.rs`, `crates/town/src/reply.rs` (`Dialogue::CheckWord` / nowy `Dialogue::CheckMeaning`), `crates/town/src/variants.rs`.

**Kroki.**

1. `intents.rs`: wydziel publiczną funkcję `pub fn match_extra(line: &str, rules: &[(String, String)]) -> Option<String>` używającą tego samego kompilatora wzorców co plik (`{x}` jako slot 1–3 słów). `LanguageContext` dostaje `pub learned: &'a [(String, String)]` **[ZWERYFIKUJ]** kształt `LanguageContext` i miejsce, gdzie `intents` jest wołane w `Engine::analyze`; reguły osoby są próbowane po regułach z pliku.
2. `repertoire.rs`: `pub const MAX_LEARNED: usize = 8;` `pub struct Learned { pub pattern: String, pub canonical: String, pub uses: u16, pub from: u32, pub day: u32 }`, pole `learned: Vec<Learned>` w `Repertoire`, metody `learn_pattern`, `learned_rules() -> Vec<(String, String)>`, `used(pattern)`. Hash tylko, gdy niepuste.
3. Hipoteza: linia nieprzeczytana, zakończona „?”, z dokładnie jednym nieznanym słowem na początku i czytelną grupą rzeczownikową po nim. Kandydaci kanoniczni w stałej kolejności: „Do you want {x}?”, „Do you have {x}?”, „Do you like {x}?”. Wybór: pierwszy, którego odczyt jest czysty i którego rama pasuje do rodzaju rzeczy (jedzenie i napój → `Want`).
4. Dopytanie: `Dialogue::CheckMeaning { head: u64, pattern, canonical }` (dopisz na końcu `enum Dialogue`, reply.rs 77). Odpowiedź: „Do you mean, do I want a drink?”. Na „yes” → `learn_pattern` i odpowiedź na pierwotne pytanie; na „no” → „Then I don't follow.”.
5. Produktywność: postać sama użyje wzorca, gdy `uses >= 3` przy wysokiej otwartości (pole w `world::Character`, **[ZWERYFIKUJ]** nazwę) albo `>= 6` w pozostałych przypadkach, i tylko jeśli `realize` + `analyze` dają rundę zwrotną.
6. Rozchodzenie: po zrozumianym użyciu przez słuchacza wzorzec przechodzi jak wariant `Domain::Saying` (variants.rs), z tymi samymi krokami wzmocnienia.

**Testy.** `repertoire.rs`: pojemność, kolejność usuwania. `og_tests.rs`: scenariusz „Fancy a drink?” → dopytanie → „yes” → „Fancy an ale?” czytane bez dopytania. Inny rezydent nadal nie rozumie.

**Zakazy.** Nie zmieniaj `crates/grammar`. Wzorzec, którego linia kanoniczna nie ma czystego odczytu, nie jest zapisywany.

---

### Z6b. Jedno zapytanie do wiedzy, część 2 — S2, Fala 3

**Cel.** Pozostałe rodziny pytań na wspólnym torze; stary `match` zostaje jako tryb `Legacy`.

**Kroki.**

1. Kolejne rodziny w `AnswerFamily` i w `query`: `Place` (answers/place.rs), `News` (news.rs, w tym tablica i zlecenia), `Time` (time.rs jako źródło `Basis::World("calendar")`), `Holdings` (reply.rs::have, 1923), `Plans` (z P5).
2. Źródło kanonu: przekonania o `Ent::Canon` i `Ent::Kind` wchodzą przez `Minds::held_of` jak każde inne; `Basis::Canon(id)`.
3. Dla każdej rodziny test różnicowy jak w Z6a na `gaps.txt`, `reach.txt`, `talk-memory.txt`.
4. W grze (`app-game`) tryb `Selected` dla rodzin, których test różnicowy nie pokazuje regresji; pozostałe zostają `Legacy` i trafiają na listę w `docs/measures/query-diff.txt`.

**Akceptacja.** Co najmniej 5 rodzin w trybie `Selected` bez spadku w macierzy z P0.

---

### Z2. Cząstkowa wiedza postaci o kanonie — H1, Fala 3

**Cel.** Kowal wie, że król istnieje. Kupiec zna jego imię i stolicę. Starzec zna opowieść dziadka o smoku. Nikt nie wie wszystkiego.

**Pliki:** `crates/town/src/lore_seed.rs`, `crates/town/src/features.rs` (przełącznik `canon`).

**Kroki.**

1. `pub fn seed_canon(minds: &mut Minds, world: &World, now: GameTime)` obok `seed_residents` (97), wołane w tym samym miejscu, tylko przy `Organic.canon`.
2. Dla każdej osoby i każdego faktu kanonu: szansa poznania w procentach = `fact.reach` + premie: zawód handlowy (`trade == "trader"`) +40 dla faktów o miejscach odległych, wiek co najmniej 60 lat +20, fakt o własnym przodku (`Subject::Person(p)` lub `KinOf`) = 100. Losowanie: `kernel::draw(seed, stream::<własny>, person, fact.id, SALT)`.
3. Przekonanie: `Held { claim: canon_claims::claim_of(..), evidence: Evidence::Hearsay (Told dla faktu o przodku), teller: None albo krewny, hops: 1..=3, confidence }`. Pewność: 90% przy 1 przeskoku, 65% przy 2, 40% przy 3. Dla każdego przeskoku powyżej pierwszego zastosuj `Minds::worn_in_telling_claim` (know/src/fading.rs 43), żeby treść się rozmyła.
4. Legendy i fakty `Reality::Rare`: źródło wiadomości `Source::Legend`, pewność najwyżej 55%.

**Testy.** Ten sam seed → te same przekonania. W mieście testowym: handlarz ma fakt `Rules`, przeciętny mieszkaniec tylko istnienie króla, osoba z przodkiem-świadkiem ma `Saw` z `teller` = krewny.

---

### Z8. Wiarygodność treści przy przyswajaniu — H2, Fala 3

**Cel.** Pewność usłyszanego twierdzenia zależy nie tylko od zaufania do mówiącego, ale też od tego, czy treść jest prawdopodobna.

**Pliki:** nowy `crates/town/src/plausible.rs`, `crates/town/src/hear.rs` (`normalise_with`, 60), `crates/town/src/reply.rs::react` (tylko wywołanie istniejącej odpowiedzi z wątpliwością).

**Kroki.**

1. `pub fn plausible(claim: &Claim, listener: PersonId, speaker: PersonId, g: &Ground) -> (u8, &'static str)` (procent i nazwa reguły). Reguły w stałej kolejności, pierwsza pasująca wygrywa:
   - `contradicts-own`: słuchacz ma sprzeczne przekonanie `Witnessed`/`Own` (`Minds::contradicting_held`) → 5;
   - `evidence-carried`: twierdzenie o zabiciu zwierzęcia, a mówiący trzyma mięso lub skórę (`Things`, `At::Held`, patrz `answers/holdings.rs`) → 95;
   - `rare-out-of-place`: twierdzenie o istocie `Reality::Rare` poza jej siedliskiem z kanonu → 5; w siedlisku → 40;
   - `beast-gone`: twierdzenie o zabiciu, a `sim.trouble()` jest `None` → 70;
   - domyślnie → 60.
2. `hear.rs::normalise_with`: po zbudowaniu `Heard` ustaw `heard.held.confidence = trust × plausible / 100` (arytmetyka na `Unit`, bez floatów). Tylko przy `Organic.canon || Organic.norms`; inaczej stare zachowanie.
3. `react` (reply.rs 2655): gdy wynik poniżej 20, odpowiedz przez istniejące `listening::doubt_reply` / `plan_for_contrary_held` albo formułę „I doubt it.” (`Basis::Inferred(nazwa reguły)`).

**Testy.** Każda reguła osobno. Scenariusz `v4-canon.txt` (ostatnia linia) i `v4-norms.txt` (zgłoszenie bez dowodu kontra z dowodem).

---

### Z11. Uczenie pojęć — H3, Fala 3

**Cel.** „A crossbow is a kind of bow.” tworzy u tej postaci nowe pojęcie. Zostaje ono jej wiedzą, nie faktem świata.

**Pliki:** `crates/town/src/repertoire.rs`, `crates/lingua/src/english/graph/inventory.rs` (rozpoznanie nieznanego rzeczownika), `crates/town/src/answers/` (nowy `coined.rs`), `crates/town/src/features.rs` (przełącznik `learning`).

**Kroki.**

1. `repertoire.rs`: `pub const MAX_COINED: usize = 16;` `pub struct Coined { pub key: u64, pub text: String, pub parent: Concept, pub from: u32, pub day: u32 }`; pole `coined: Vec<Coined>`; metody `coin(text, parent, from, day) -> Gain`, `coined_of(key) -> Option<&Coined>`. Klucz przez istniejące `word_key` (75).
2. Wejścia uczące (wszystkie wymagają `learning`):
   - pełna definicja: „A X is a kind of Y.”, „A X is a Y.”, gdzie X to nieznane słowo klasy `N` (inventory.rs daje `class_only`), a Y to znany koncept;
   - odpowiedź na dopytanie: po „What is a X?” (istniejące `Repertoire::may_ask`, 149) fragment „A Y.” lub „A kind of Y.” wiąże się z zapamiętanym słowem.
3. Skutek: `coin(...)`, a w `know` przekonanie od gracza („told”) o relacji rodzaju (wiadomość `Be`/`KindOf` przez `try_from_message_wide`).
4. Czytanie później: słowo z `coined` jest traktowane jak znany rzeczownik o koncepcie rodzica (przekaż listę przez `LanguageContext`, tak jak słownictwo receptywne **[ZWERYFIKUJ]** pole).
5. `answers/coined.rs`: „What is a X?” dla słowa z `coined` → „You told me a X is a kind of Y.” (`Basis::Told(gracz)`). Dla słowa nieznanego → istniejąca klaryfikacja.

**Testy.** Pojemność i wypieranie najstarszego. Postać A zna, postać B nie. Scenariusz `v4-learning.txt` (trzy pierwsze linie).

**Zakazy.** Nie dopisuj nic do `Concept` ani `CONCEPTS` w czasie działania.

---

### Z10. Teoria umysłu na dwa poziomy — S1, Fala 4

**Cel.** „Alta thinks Tom stole the bread.” zapisuje się jako opinia Alty usłyszana od gracza, nie jako fakt. „What do people say about me?” zbiera to, co postać słyszała o graczu od innych.

**Pliki:** `crates/know/src/` (`Evidence`), `crates/town/src/hear.rs::normalise_line` (79), `crates/town/src/answers/people.rs`, czytnik: `crates/lingua/src/english/constructions/read/reported.rs`.

**Kroki.**

1. `Evidence` (know): dopisz na końcu `Opinion`. Pewność przekonania z `Opinion` nie przekracza 40%. Wszystkie `match` po `Evidence` (`grep -rn "Evidence::" crates`) dostają gałąź: traktuj jak `Hearsay`, ale nigdy nie podnoś do `Sure`.
2. Czytnik: czasowniki postawy `think`, `believe`, `suppose` z podmiotem innym niż mówiący → zdanie wewnętrzne z `source = Told(holder)` i znacznikiem postawy (dziś mowa zależna „said/told” daje `certainty Heard`; opinia ma dawać `Guess`).
3. `hear.rs`: taki odczyt → `Held { evidence: Opinion, teller: Some(mówiący), via: Some(holder), hops: 2, .. }`.
4. Głębokość: najwyżej dwa poziomy („X myśli, że Y myśli…” jest odrzucane z powodem dopisanym do `hear::REASONS`, 18).
5. `answers/people.rs`: nowe pytania „What do people say about me?”, „What have you heard about me?” → przekonania, w których gracz jest uczestnikiem, a `teller` to ktoś inny niż gracz; odpowiedź mową zależną z imieniem źródła. Brak → „Nobody says much about you.” (`Basis::Inferred("nothing-held")`).

**Testy.** Opinia nie spełnia `claims::does` (nie rozlicza zlecenia). Scenariusz `v4-gossip.txt`.

### Z4. Egzekwowanie źródeł — S1, Fala 4 (po Z6b)

1. `Turn::of` / `Turn::one`: przy `tr.basis` (przełącznik) `debug_assert!` że żadna część z aktem `Assert` nie ma `Basis::Unset`.
2. Uzupełnij `Basis` we wszystkich ramionach `respond_one` i w `conversation` (reply.rs 1056), które zostały w trybie `Legacy`.
3. `dialogs/judge.rs`: reguła zbiorcza: odsetek twierdzeń bez źródła w kampanii (`docs/dialogs/campaign.json`) = 0. Wynik w raporcie.

**Akceptacja.** Kampania dialogowa: 0 twierdzeń z `Basis::Unset`.

---

### Z15. Pragmatyka: otwarte pytania, elipsa, akty pośrednie — S2, Fala 4

**Pliki:** `crates/town/src/speech/expect.rs`, `crates/lingua/src/english/moves.rs`, `crates/town/src/intention.rs` + `data/intentions.txt` **[ZWERYFIKUJ]** ścieżkę pliku danych.

**Kroki.**

1. `expect.rs`: `Suspended` trzyma jedno pytanie. Zamień na stos najwyżej 3 elementów `Open { asked: Message, role: Role, at: GameTime }` z tym samym interfejsem `after` / `resumes` (38, 47) dla najnowszego elementu.
2. Fragmenty: odpowiedź będąca samą grupą rzeczownikową, nazwą własną albo słowem czasu („Tom”, „Tomorrow”, „A fish”) jest wiązana z najnowszym otwartym pytaniem, którego rola pytana ma zgodny typ. Wynik: pełna wiadomość z wypełnioną rolą, dalej zwykłym torem.
3. Akty pośrednie jako reguły na wiadomości (format pliku w nagłówku `intention.rs`):
   ```
   intent jobs-here
     from    AskIf Have agent:addressee theme:Job
     to      AskIf Be theme:Job
     example Do you have any jobs?
   intent offer-thing
     from    AskIf Want agent:addressee
     when    !sells
     to      Offer Give agent:speaker recipient:addressee
     example Do you want the meat?
   ```
   Po dodaniu usuń odpowiadające wzorce tekstowe z `crates/lingua/data/intents.txt`, jeśli P2 je tam wstawił.
4. Zamknięcie wątku: gdy fragment albo zdanie na ten sam temat zaspokaja otwarte pytanie rezydenta, `turns.rs` nie wystawia `Kind::Prompt` ani `Kind::Close`.

**Testy.** `turns_tests.rs`, `stage9-focus.txt`, scenariusz `v4-memory.txt` rozszerzony o „Hello” → „What is your name?” → „Tom”.

---

### Z14. Inicjatywa z potrzeb — H1, Fala 4

**Pliki:** `crates/town/src/turns.rs`, `crates/town/src/norms.rs` (odczyt).

**Kroki.**

1. `turns::Kind` (50): dopisz na końcu `Remind(u32)` (id zobowiązania) i `Check(u32)` (id zlecenia). `plan_of` (224): `Remind` → „You still owe me N coins.” albo „You said you would kill the boar.”; `Check` → „Is the boar dead yet?”.
2. Warunki: `Remind`, gdy `Duties::between(me, other)` ma otwarte zobowiązanie drugiej strony starsze niż 1 dzień; `Check`, gdy `me` jest autorem zlecenia, a rozmówca ma umowę (`Request.terms`, `Answer::Agree`). Najwyżej raz na parę i dzień (licznik w `Turns`, hash tylko przy niepustym).
3. Moment: przy powitaniu albo jako „afterthought” (`Kind::After`), istniejącym mechanizmem kolejki (`Turns::items`, `due`).

**Testy.** `turns_tests.rs`: przypomnienie pojawia się raz; nie pojawia się po spełnieniu zobowiązania.

---

### Z2b. Odpowiedzi o kanonie i „kto może wiedzieć” — H3, Fala 4

**Pliki:** nowy `crates/town/src/answers/canon.rs`, `crates/town/src/answers/fallback.rs`, `answers/mod.rs`.

**Kroki.**

1. `canon.rs` (wzór struktury: `answers/own.rs`): `asks(act, content)` dla pytań, których uczestnikiem jest `Ent::Canon` albo `Ent::Kind` rodzaju z kanonu: „Is there a king?”, „Who is the king?”, „Where is the sea?”, „Have you heard of dragons?”, „Do dragons exist?”. `reply`: wyłącznie z przekonań (`Minds::held_of`). Jedno przekonanie = jedno zdanie, z mową zależną według źródła: krewny („My grandfather said…”), `Source::Legend` („The old stories say…”), bez nazwanego źródła („…, they say.”). Jeśli postać ma też własne doświadczenie przeczące („I have never seen one.”), dodaj je jako drugie zdanie.
2. Brak przekonania: „I have never heard of X.” dla rodzaju; dla miejsca lub osoby drabina z `fallback.rs`.
3. `fallback.rs`: tabela „kto może wiedzieć” dziś wskazuje zawody z miasta („Ask the smith.”). Dopisz: pytania o miejsca odległe i osoby spoza miasta → osoba o zawodzie handlowym, jeśli taka mieszka w mieście (reguła „nic nie wymyślam”: tylko istniejąca osoba).
4. Jeżeli Z6b włączył rodzinę kanonu w `query`, ten plik staje się cienką warstwą słów nad `query::ask`.

**Testy.** Scenariusz `v4-canon.txt` w całości. Postać bez przekonań nigdy nie podaje kierunku ani imienia.

---

### Z18b. Zamknięcie: scenariusze, golden, macierz — H2, Fala 4

1. Wszystkie `v4-*.txt` zielone; zestawy stają się blokujące w `scripts/gate.ps1`.
2. Macierz pokrycia z P0 uruchomiona na końcu każdej fali; wyniki w `docs/measures/matrix-fala<N>.txt`.
3. Przegląd golden: lista plików, które przesunęły się przy włączonych przełącznikach, każdy z jednozdaniowym uzasadnieniem w `docs/measures/golden-v4.md`.
4. Raport końcowy: liczba twierdzeń bez źródła (cel 0), liczba komórek macierzy przed i po, lista rodzin nadal w trybie `Legacy`.

---

## 6. Szablon raportu pakietu (opis PR)

```
Pakiet: Z<nr> <nazwa>            Agent: <S1|S2|H1|H2|H3>
Zmienione: <plik:funkcja>, ...
Nowe typy/sygnatury publiczne: ...
[ZWERYFIKUJ] rozstrzygnięte: <co sprawdzono, co zastano>
Testy dodane: ...
Scenariusz: <plik> przed X/Y, po X/Y
Golden: bez zmian | zmienione: <pliki> bo <powód>
Przełącznik: <nazwa>, domyślnie wyłączony
Odstępstwa od planu: <brak | opis i powód>
```

## 7. Definicja ukończenia całości

1. Scenariusze `v4-*.txt`: 100% sprawdzeń.
2. Kampania dialogowa: 0 twierdzeń z `Basis::Unset`.
3. Macierz pokrycia: żadna komórka niżej niż po Fali 0, wynik łączny wyżej.
4. Przy wszystkich nowych przełącznikach wyłączonych: żaden golden nie różni się od stanu sprzed Fali 1.
5. `/why` w chatlab pokazuje ślad dla każdej linii.

## 8. Decyzje właściciela, które blokują fragmenty planu

| Decyzja | Blokuje | Domyślnie, jeśli brak decyzji |
|---|---|---|
| Zaimek gracza i płeć postaci w trzeciej osobie | Z16 krok 4 | imię zamiast zaimka |
| Nazwy dni tygodnia (P4) | Fala 0 | angielskie Monday–Sunday |
| Czy kanon ma wchodzić do zapisu gry i digestu | Z1 krok 4 | nie wchodzi, jest funkcją seeda |
| Czy rzadkie spotkania (smok) mają się zdarzać w symulacji | Z1 krok 7 | tylko funkcja, bez podpięcia |
| Wycięcie starych czytników (pakiet 19) | poza planem | nie robimy w v4 |
</pasted_content id="292e">

 <- dobrze teraz to, pracujesz 4x sonnet medium, bez testow na razie potem bedziemy je robic, sam kod, pracujesz tylko na main bez worktrees