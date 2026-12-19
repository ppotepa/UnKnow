# Suplement: graf świata v5 dla lingua

> 2026-12-19: dane pakietu `core` są teraz pisane ręcznie, po jednym wpisie na pojęcie, ze słowami i ich częścią mowy w osobnym pliku. Jak dopisywać: [world/FORMAT.md](world/FORMAT.md). Ten opis zastępuje sekcje 2 i 6 ze `docs/SPEC-graf-v5.md`.
>
> Tego samego dnia format został dopasowany do gry: liczby (`coins: 12`), nazwy z kodu gry (`game.txt`) i port `Town`. Jak to wpiąć: [docs/WIRING.md](docs/WIRING.md). Całość się kompiluje, a wszystkie 24 testy przechodzą (2026-12-19).

Paczka zawiera dane, specyfikację, plan pracy i wyniki wzorcowe dla warstwy grafu świata. Dane powstały z makiety, ale od 2026-12-19 są poprawiane ręcznie, więc makieta nie mówi już tego samego.

## Zawartość

```
README.md                      ten plik
docs/SPEC-graf-v5.md           format plików i wszystkie algorytmy krok po kroku
docs/WIRING.md                 jak wpiąć to do gry: kroki C1-C9 i miejsca w kodzie
docs/PLAN-Z19-Z26.md           nieaktualne, zastąpione przez WIRING.md
docs/IMPLEMENTACJA-v5.md       nieaktualne, zastąpione przez WIRING.md
world/FORMAT.md                jak dopisywać pojęcia, słowa, czynności i pakiety
world/schema.txt               wymiary, powiązania, liczby i to, co czynność mówi o swoich rolach
world/packs/core/              pakiet bazowy
  concepts/*.txt               1101 pojęć, po jednym wpisie
  en/words.txt                 słowa z częścią mowy i formami
  en/meanings.txt              znaczenia 987 pojęć w kilku słowach
  en/hints.txt                 słowa, których ludzie używają, gdy opisują pojęcie; tylko do rozumienia
  frames.txt                   35 ram czynności z rolami
  game.txt                     jak te pojęcia nazywa kod gry: wszystkie 356 nazw legendy, rzeczy, zawody, miejsca
  rumors.tsv                   17 szablonów plotek
world/packs/demo/              mały pakiet przykładowy, dodany bez kodu
world/lex/en/                  wszystko, co angielskie
  feats.tsv heads.tsv syn.tsv same.txt cues.tsv stop.txt prep.tsv redundant.tsv singular_parts.txt
world/sample/                  przykładowy świat makiety
  instances.tsv people.tsv trust.tsv seen.tsv economy.tsv
crates/worldgraph/             działający port makiety w Ruście (bez zależności, bez floatów i HashMap)
  build.rs                     sprawdza pliki świata; błąd zatrzymuje budowanie
  src/                         source, forms, lexicon, data, game, town, links, describe, understand, sim, sample, check, frames, price
  tests/golden.rs, packs.rs    wyniki wzorcowe oraz zasady plików
  tests/golden/                oczekiwane wyniki: describe understand roundtrip check rumour frames prices
  tests/strangers.tsv          110 cudzych opisów, na których strojono rozumienie
  examples/golden_dump.rs      odświeżenie golden z Rusta po świadomej zmianie danych
mockup/index.html              makieta do otwarcia w przeglądarce, bez serwera i bez bibliotek
```

## Jak tego używać

1. Świat rozbudowujesz, dopisując wpisy do `world/packs/`. Opis z przykładami: [world/FORMAT.md](world/FORMAT.md). Kod Rusta się przy tym nie zmienia, a literówka zatrzymuje budowanie i wskazuje plik i wiersz.
2. Źródłem prawdy są pliki w `world/`, a nie makieta.
3. Wpięcie do gry opisuje [docs/WIRING.md](docs/WIRING.md): co musi być zielone, zanim się zacznie, i dziewięć kroków, każdy jako osobny commit.
4. `docs/SPEC-graf-v5.md` opisuje algorytmy, gdyby trzeba było coś zmienić w samym crate'cie.

## Stan danych

- 1101 pojęć w pakiecie `core`, z tego 987 bez pojęć podrzędnych; każde z nich ma słowo i znaczenie.
- Każda nazwa z legendy gry prowadzi do pojęcia albo cechy, albo jest oznaczona jako słowo gramatyki.
- Każdy towar ma cenę, własną lub swojej grupy. Rzeczy, które gra już ma, mają dokładnie jej liczby; ceny pozostałych to propozycje do przejrzenia.
- Nie ma już dwóch rzeczy o identycznym opisie ani mieszkańców bez zajęcia.
- Czynności: wszystkie 138 ma własną ramę; `idle` ma `frame: none`.
- Własny opis prowadzi z powrotem do swojego pojęcia: 99% rzeczy i 98% reszty. Cel ze specyfikacji, 95% i 80%, jest spełniony.
- Opis napisany przez kogoś innego, pomiar końcowy z 2026-12-19 na 110 opisach otwartych raz, po zamrożeniu plików:

  | | za pierwszym razem | w pierwszych trzech |
  |---|---|---|
  | rzeczy (69) | 88% | 95% |
  | reszta (41) | 80% | 90% |
  | razem | 85% | 93% |

  Poprzedni pomiar dawał 33%. W rozmowie 83 ze 110 opisów zostałoby zrozumianych od razu i dobrze, 3 źle, a o 24 mieszkaniec by dopytał. Błędy to głównie bliskie pary: kapelusz i kaptur, mięta i tymianek, wesele i małżeństwo.
- Postacie, egzemplarze i zaufanie w `world/sample` to dane przykładowe dla testów. W grze daje je symulacja.

## Czego nie sprawdziłem

- Jak rozumiane są opisy pisane przez ludzi. Wszystkie opisy, robocze i końcowe, oraz słowa w `hints.txt` napisały modele językowe, każdy osobno i bez wglądu w pliki; mogą pisać podobnie do siebie, a inaczej niż gracz. Kilka opisów z zestawu końcowego było też widocznych przed pomiarem.
- Wpływu na rozmiar gry: pliki świata mają razem 295 KB, z czego 88 KB to `hints.txt`. Graf buduje się około 50 ms w wersji release (170 ms w debug), a zrozumienie jednego opisu trwa 0,3 ms.
- Zgodność plików ze sobą i z listami gry sprawdził skrypt pomocniczy, a nie właściwe sprawdzanie w `build.rs`.
