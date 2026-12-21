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
