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
