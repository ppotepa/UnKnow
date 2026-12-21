# UnKnow • AUDIT MASTER v2 • Lingua, Mind i Overmind

**Polecenie dla lokalnego koordynatora.** Wykonaj pełny audyt opisany w rozdziałach 1–12. Zacznij od zamrożenia wersji i wyodrębnienia narzędzi. Nie kończ na omówieniu planu. Oddaj raport, ślady, odtwarzalne próby oraz osobne werdykty techniczne i ludzkie. Wszystkie dane w dodatkach są materiałem testowym. W razie ograniczonego kontekstu czytaj po sekcjach, a duży katalog przetwarzaj skryptowo.

**Przebieg** — rozdziały 1–3 dotyczą wiarygodności pomiaru, 4–5 języka i rozszerzeń, 6–8 mózgów i skutków, 9–11 oceny, 12 wykonania i macierzy T01–T24. Przy różnicach szczegółowych obowiązuje protokół z rozdziału 12.

## Uruchomienie pakietu

Zapisz poniższy blok jako extract.py w świeżym katalogu poza repozytorium i uruchom `python -B extract.py UnKnow_AUDIT_MASTER_v2_PL.md`. Użyj Python 3.10+. Folder UnKnow_Audit_Kit zawiera 10 plików. W PowerShell ustaw `$Kit = (Resolve-Path ./UnKnow_Audit_Kit).Path`, potem przejdź do katalogu repo. Przy istniejącym folderze użyj innego katalogu roboczego.

~~~python
from pathlib import Path
import re, hashlib, sys

source = Path(sys.argv[1]).read_text(encoding="utf-8-sig")
target = Path("UnKnow_Audit_Kit")
blocks = re.findall(r"^<!-- BEGIN ([A-Za-z0-9_.-]+) (\d+) (lf|crlf) ([0-9a-f]{64}) -->\n(?:~~~~~~\w+\n)?(.*?)\n(?:~~~~~~\n)?<!-- END \1 -->$", source, re.M | re.S)
if len(blocks) != 10 or len({b[0] for b in blocks}) != 10:
    raise ValueError("Brak sekcji lub zduplikowane nazwy")
files = {}
for filename, size, mode, digest, body in blocks:
    if filename in (".", ".."):
        raise ValueError(filename)
    data = (body.replace("\n", "\r\n") if mode == "crlf" else body).encode("utf-8")
    if len(data) != int(size) or hashlib.sha256(data).hexdigest() != digest:
        raise ValueError("Błąd integralności " + filename)
    files[filename] = data
target.mkdir(exist_ok=False)
for filename, data in files.items():
    (target / filename).write_bytes(data)
print("Odtworzono", len(files), "plików w", target)
~~~

Przekaż cały plik jednemu lokalnemu agentowi w repozytorium ppotepa/UnKnow. Prompt działa samodzielnie. W dodatku znajduje się reprodukcja historycznych błędów kontrolera. Nie potrzebujesz wcześniejszych promptów.

## Misja i granice

Jesteś niezależnym recenzentem wersji przeznaczonej do gry. Sprawdź najnowszy dostępny stan lokalny. Pracuj do uzyskania powtarzalnego wyniku dla każdej dostępnej próby. Napisz po polsku, co naprawdę potrafi silnik, w których warunkach przestaje działać, co ogranicza rozszerzalność i jaki najmniejszy eksperyment podważa każdą niespełnioną obietnicę. Zachowaj angielski w kodzie i materiałach repozytorium.

Najpierw zmierz wersję zastaną. Utrzymaj jej niezmienny punkt odniesienia. Wolno tworzyć zewnętrzne skrypty, tymczasowe worktree, pakiety testowe, kopie z diagnostyką i testy. Nie zmieniaj produkcji, goldenów ani zakresu deklarowanych funkcji, aby poprawić ocenę. Nie publikuj, nie wysyłaj wiadomości ani nie rekrutuj ludzi. Jeśli brakuje uczestników części ludzkiej, dokończ audyt techniczny i przygotuj gotowy protokół badania. Nie symuluj uczestników za pomocą modeli.

Odpowiedz oddzielnie na siedem pytań.

1. Czy można zbudować grę i przeprowadzić stabilną, wpisywaną rozmowę w realnym świecie gry?
2. Czy silnik składa znaczenie i wypowiedzi proceduralnie na niewidzianych połączeniach?
3. Czy nowe treści, konstrukcje i akcje korzystające z istniejących prymitywów da się dodać przez dane?
4. Czy metadane rzeczywiście sterują odczytem, oczekiwaniami, realizacją i powiązaniem ze światem?
5. Czy indywidualny mózg NPC przyczynowo wpływa na decyzje, wiedzę, uwagę i pamięć?
6. Czy informacja może przejść od wpisanej kwestii przez NPC do Overmind, wrócić jako działanie lub decyzja i zostać opowiedziana po jej zaobserwowaniu?
7. Czy istnieją dowody, że w ograniczonej domenie gry ludzie nie umieją wiarygodnie odróżnić rozmówcy NPC od człowieka odgrywającego tę samą rolę?

## 1. Zamroź eksperyment

- Przeczytaj aktualne AGENTS.md, docs/FOUNDATION.md, docs/lingua.md, docs/overmind.md, docs/gameplay.md, world/FORMAT.md, oba końce LOG.md i instrukcje narzędzi. Użyj RTK i istniejącego indeksu CodeGraph zgodnie z zasadami lokalnymi. Gdy ich brak, zapisz przyczynę i użyj bezpośrednich narzędzi. Nie inicjuj indeksu bez potrzeby.
- Zapisz SHA, niezacommitowane różnice i skróty danych wejściowych, platformę, wersje kompilatora, profilu i pakietów, opcje, seed, zegar symulacji oraz hash binariów. Zachowaj pliki użytkownika. Przy brudnym drzewie odróżnij badany snapshot od czystego HEAD.
- W katalogu dowodów poza repo utwórz manifest przed uruchomieniem. Zamroź listę rodzin, znane ograniczenia, kryteria, generatory, przypadki, budżety, oczekiwane grafy i dopuszczalne alternatywy. Własne rozszerzenia audytu oznacz osobno. Jeśli nie ma uzgodnionych progów, stosuj poniższe propozycje jako kryteria tego audytu, bez przedstawiania ich jako standardu naukowego.
- Rozdziel profile domyślny gracza, pełny, ograniczony słownik, reguły, aktywny Mind, aktywny lider i kontrolę bez danego modułu. Zidentyfikuj rzeczywiste flagi, wartości domyślne i zależności z kodu. Raportuj kombinacje niedostępne. Udowodnij, jakie cechy włączono w danej sesji.
- Historyczny punkt odniesienia z Review 08 obejmował 140 aktywności, 37 ram, 35 z typowanymi regułami, 31 bezpośrednich powiązań z MCL i 15 prowadzących do widoku językowego. W 57 turach Exchange 34 oznaczono jako legacy. Są to hipotezy do ponownego pomiaru. Zmiana licznika wymaga listy konkretnych różnic.

### Uruchomienia

Zweryfikuj polecenia z aktualnym CLI. Poniżej przykłady dla PowerShell 7 z bieżącym katalogiem w repozytorium. Utwórz świeży katalog wyników na dozwolonym dysku poza repo. Zastąp przykładową ścieżkę właściwą. Zapisz stdout, stderr, status i czas każdego polecenia. Po błędzie wykonaj niezależne próby. Nie używaj starego EXE po błędzie kompilacji.

~~~powershell
$Run = Join-Path 'D:/Temp' ('uk-audit-' + [guid]::NewGuid().ToString('N'))
New-Item -ItemType Directory -Path $Run
$Target = Join-Path $Run 'target'
$Engine = Join-Path $Target 'release/uknown-headless.exe'
git rev-parse HEAD
git status --short
rustc -Vv
cargo metadata --no-deps --format-version 1
pwsh -NoProfile -File scripts/gate.ps1 -Full -Target $Target
cargo build --release --locked -p app-headless --target-dir $Target
python -B -m unittest discover -s scripts -p 'test_check_talk.py'
python -B -m unittest discover -s scripts -p 'test_dialogue_campaign.py'
python -B -m unittest discover -s scripts -p 'test_turn_trace.py'
python -B scripts/check-talk.py --engine $Engine --out (Join-Path $Run 'exchange') --suite exchange
python -B scripts/check-talk.py --engine $Engine --out (Join-Path $Run 'fixed')
python -B scripts/check-talk.py --engine $Engine --out (Join-Path $Run 'complex') --complex
python -B scripts/dialogue-campaign.py --help
~~~

Uruchom również właściwy klient gry, jeśli platforma pozwala. Porównaj co najmniej trzy sesje przy tych samych warunkach z headless. Zapisz różnice w celu, odległości, zegarze, słowniku i faktycznych odbiorcach. Jeśli masz tylko eksport, wykonaj analizę i dostępne próby, a nieobserwowane wyniki oznacz UNVERIFIED.

## 2. Najpierw zbadaj sam egzamin

Uruchom probe8.py z dodatku na niezmienionym checkoutcie. Dopasuj wyłącznie warstwę techniczną do aktualnego formatu. Upewnij się, że fałszywy wynik można wykryć przez pełny przebieg funkcji run i raport CLI. Wcześniejszy kontroler przy oczekiwanej ciszy pomijał wartości skutków. Sprawdzaj oddzielnie wartości, brak pola, pole zduplikowane, pusty tekst i unobserved. Poprawne none ma znaczenie.

- Zbuduj niezależny czytnik struktury MCL. Sprawdź korzeń, role, tożsamość węzłów, zakresy, źródło, czas, negację, otwarte sloty, liczbę ruchów i ich powiązania. Dopuść zmianę numeracji oraz równoważne permutacje niesekwencyjnych krawędzi. Ustal dopuszczalne perspektywy przed testem. Nie porównuj tylko nazwy czasownika, wyrażenia regularnego lub końcowej odpowiedzi.
- Dla każdej dodatniej próby wykonaj mutacje po jednym polu. Zmień podmiot, odbiorcę, rzecz, ilość, przyimek, negację, zakres cytatu, widownię albo spodziewany skutek. Zachowaj poprawną odpowiedź tekstową przy błędnej semantyce. W odwrotnym kierunku pozostaw graf i podmień znaczenie wypowiedzi wyjściowej.
- W08 i W09 muszą odrzucić gracza jako kupującego przy „you want to buy”. X12 ma wykryć brak Near. X13 i X14 muszą rozróżnić, czy negacja dotyczy Say czy Steal. X15 wymaga If, obu zdarzeń i tej samej rzeczy. W18a kontroluje skutki także przy braku odpowiedzi.
- W10 rozdziel na pytanie polarne „Do you sell anything?”, pytanie otwarte „What do you sell?” i osobną sytuację, w której NPC rzeczywiście pyta gracza o proponowany produkt i ilość.
- Każde wykryte fałszywe zaliczenie oznacz jako błąd wyroczni. Użyj dodatkowych asercji niezależnie od kontrolera. Przedstaw wynik pierwotny i skorygowany osobno. Kolejny test nie może zaliczyć błędu przez odrzucenie wszystkich możliwych odpowiedzi. Dodaj kontrole pozytywne i legalne parafrazy.

## 3. Zbuduj mapę faktycznego wykonania

Dla każdej ścieżki zbierz dowód wywołania, producenta i konsumenta danych. Rozróżnij aktywną decyzję, obserwację diagnostyczną, ścieżkę zgodności i martwy kod. Jeżeli ślad nie wystarcza, dodaj liczniki w osobnej kopii. Porównaj wyniki widoczne i hashe stanu z oryginałem przy tych samych seedach. W razie różnicy najpierw ustal wpływ diagnostyki.

| Warstwa | Punkty startowe w crates/ | Co prześledzić |
|---|---|---|
| Wejście | app-game, app-headless/src/chatlab, town/src/speech.rs | wpisana linia, adresat, głośność, rzeczywiście słyszana treść |
| Lingua | lingua/src/english/port.rs, turns.rs, frame.rs, questions.rs, plan/turn.rs | słownik słuchacza, kandydaci, źródła reguł, konflikty i wybrany graf |
| Dialog | town/src/speech/interpret.rs, turns.rs, episodes.rs, answers | co rozstrzyga między turn, composition, family i legacy, które oczekiwanie uzupełniono |
| Świat | worldgraph/src/source.rs, town/src/ledger.rs, handle.rs, reply.rs | wymagania, stan wiedzy, autoryzacja, koszt i końcowy wynik |
| NPC | mind/src, town/src/minds.rs, motive.rs, hear.rs, graph_view.rs, lib.rs | cechy, budżet, prognoza, ranking, pamięć, aktualizacja po wyniku |
| Społeczeństwo | overmind/src/society.rs, rules.rs, op.rs, past.rs, picture.rs, leader.rs | przekazywanie twierdzeń, źródła, wiara, obraz miasta i decyzja |
| Powrót do gry | town/src/chain.rs, leader.rs, picture.rs, council.rs, app-headless/src/main.rs, app-game | aktywacja, przydział zadań, wykonanie, widoczny rezultat i późniejsza odpowiedź |

Wyszukaj aktualne odpowiedniki po zmianach nazw. Zwróć uwagę, że w poprzednim eksporcie komentarz w chain.rs przeczył wystąpieniu Chain::new w app-headless. Zweryfikuj osiągalność, konfigurację i faktyczne wywołania. Osobno zbadaj Leadership, TownCouncil, społeczny model relacji i ewentualne sieci jednostkowe. Nie utożsamiaj tych mechanizmów.

Dla każdej tury połącz minimum poniższych pól. Możesz zastosować własny format i zewnętrzny plik mapujący istniejące ID.

~~~text
run, build, seed, profile, tick, conversation, utterance, parent_move
speaker, intended_target, heard_by, understood_by, heard_text
tokens, construction_ids, metadata_origins, candidate_graphs, selected_graph
reader, fallback_reason, expectations_before, bindings, expectations_after
belief_before, evidence_ids, private_scope, memory_write, belief_after
mind_mode, features, scores_before, scores_after, selected_intent, reason
report_origin, report_route, leader_picture_before, leader_picture_after
proposal, permission, operation_id, queued_at, final_receipt, world_delta
planned_answer, delivered_answer, observed_by, state_hash, latency
~~~

Cisza wymaga powodu i dowodu braku nieuprawnionego skutku. Gdy składnik nie uczestniczy w próbie, wpisz NA z uzasadnieniem. Nie dopisuj brakujących pól na podstawie spodziewanego wyniku.

## 4. Czy język jest proceduralny?

Proceduralność oznacza możliwość złożenia nowego sensu z istniejących reguł i użycia go w kontekście. Synonimy, losowanie wariantów i różne imiona same w sobie tego nie wykazują.

1. Z danych wyprowadź legalne kombinacje rodziny, sensu, ról, operatora, czasu, perspektywy, wiedzy i sytuacji. Oczekiwany sens ustal niezależnie przed uruchomieniem parsera. Wygeneruj przypadki kontrastowe, w których zmieniasz dokładnie jedną rzecz.
2. Zamroź zbiór znanych przykładów. Przeszukaj testy, pliki językowe, przykłady, dokumentację i stałe kodu. Odłóż osobno całe kombinacje konstrukcja × rodzina × operator, także takie, których nie ma w przykładach w innej odmianie. Nie twierdź, że znasz dane treningowe niedostępnego modelu.
3. Proponowany audyt obejmuje minimum 300 nowych wejść z co najmniej 10 rodzin i 60 rozmów po 8–15 tur. Co najmniej 20% wejść napisz niezależnie od generatora gramatyki. Użyj trzech seedów oraz dwóch profili słownika. Grupuj powtórzenia tej samej intencji. Nie zwiększaj sztucznie liczby niezależnych prób.
4. Sprawdź osobno rozumienie, realizację i powtórny odczyt przez drugiego słuchacza. Round-trip ma zachować treść, operator, perspektywę i niepewność. Niezależnie porównaj oba końce z ręcznie zatwierdzonym grafem. Ten sam błąd w obu kierunkach może dać pozornie poprawną pętlę.
5. Zablokuj po jednej regule w kopii. Zmierz, czy znika dokładnie przewidziana zdolność. Jeśli zachowanie przetrwa, znajdź alternatywną regułę, pamięć podręczną, domyślną projekcję albo kod specjalny. Sprawdź zarówno wersję domyślną, jak i wersję z wyłączonymi wszystkimi zgodnościowymi czytnikami. Brak flagi można obejść instrumentacją wyłącznie na kopii.
6. Zwiększaj liczbę podgrafów, odległość zaimków i liczbę przerwań aż do znanego limitu i krok dalej. Sprawdź deterministyczne przerwanie, zachowanie znanych faktów, brak domyślnego wykonania oraz możliwość dopytania. Zmierz p50, p95, p99, pamięć, liczbę kandydatów i wzrost historii przy stałym sprzęcie. Próg wydajności zaczerpnij z projektu. Jeśli go brak, pokaż rozkład i zaproponuj budżet.

### Obowiązkowe pary i scenariusze

| Próba | Oczekiwane rozróżnienie |
|---|---|
| „Do you want to buy something?” / „Do you want me to buy bread?” | pragnienie Winy, różny kupujący, zero transferów |
| „No, im asking if you want to buy.” | poprawienie tylko błędnej interpretacji, neutralne powtórzenie przy poprawnej poprzedniej |
| „He took it, but didn't steal it.” / „He stole it.” | rozróżnienie Take i Steal, twierdzenie nie potwierdza winy |
| „I didn't say he stole it.” / „I said he didn't steal it.” | odmienne zakresy negacji, Steal zachowane w obu |
| „I fought with John.” / „alongside John” / „with a sword against a wolf in the forest” | niejednoznaczność osoby, sojusznik, narzędzie, przeciwnik i miejsce |
| „I owe Ada three coins.” / „I paid Ada three coins.” | stan długu i relacja o spłacie, bez nowej płatności |
| „I lent Ada the saw.” / „Ada borrowed the saw from me.” | jedna struktura pożyczki, właściciel odrębny od posiadacza |
| „I will buy flour for three coins.” / „for the smith” | cena i beneficjent, brak niezamówionej obietnicy |
| „If I bought it, would you deliver it?” | wspólne it, rozpatrzyć brak obiektu, jeden referent i konflikt dwóch referentów |
| „I bought flour and sold bread.” / „I bought flour and bread.” | dwa zdarzenia i jedna grupa przedmiotów |
| „What do I need to bake bread?” | odpowiedź zgodna z pełną recepturą, ograniczeniami i wiedzą pytanego |
| „Can you finish before noon?” / „tomorrow” | zakotwiczenie w czasie gry, termin i realny harmonogram. Jawnie zaznacz brak kalendarza |
| „You have the meat.” / „You can have the meat.” / „Do you want the meat?” | stwierdzenie, przyzwolenie i pytanie, brak przypadkowego przekazania |
| „Five bags.” po pytaniu o mąkę, po dygresji, bez pytania i przy dwóch towarach | zachowanie jednostki, kontekstu, brak zgadywania przy remisie |
| „Where is the shop near the inn?” | selekcja spośród dwóch sklepów z uwzględnieniem Near i widocznej wiedzy |

Odtwórz też oryginalną rozmowę w całości z tym samym NPC. Zachowaj tekst gracza. Porównaj pusty sklep, pełny magazyn, towar tylko w kieszeni, potrzebę zakupu, brak pieniędzy oraz brak wiedzy pracownika. Nie wymagaj sztywnego brzmienia Winy. Oceniaj odpowiedź względem rzeczywistej sytuacji.

~~~text
Hi.
What is your name and how old are you?
What do you do ?
What do you sell?
What do you sell in the store?
Do you want to buy something?
No, im asking if you want to buy.
~~~

## 5. Czy metadane rzeczywiście sterują językiem?

Zrób pełny spis aktywności, predykatów, ram, form, ról, konstrukcji, relacji, metod i kierunków odwrotnych z aktywnych pakietów, także demo, rozszerzeń, danych generowanych i wpisów odziedziczonych. Porównaj eksport kompilatora z niezależnym skanem. Sprawdź słowa wieloznaczne i wiele czasowników mapowanych na tę samą operację. Oddziel czynność, stan, pragnienie, wynik i akt mowy. Nie każdy czasownik ma wykonywalną metodę.

Dla każdego sensu sporządź macierz READ, REALIZE, QUERY, PLAN, EXECUTE, OBSERVE z dowodem lub uzasadnieniem NA. W obu kierunkach wyszukaj luki. Dla każdej konstrukcji podaj ID, źródło dopasowania, mapę ról, ograniczenia typu i liczności, operator, dziedziczenie, zakres, otwarte oczekiwania, realizację i konkretny konsument. Odróżnij regułę danych od identyfikatora kierującego do ręcznie napisanego match.

| Klasa | Kryterium weryfikowane eksperymentem |
|---|---|
| A | nowe dane i istniejące ogólne operatory wystarczają do zachowania w deklarowanych kierunkach |
| B | gramatyka pochodzi z danych, lecz nowy sens albo mapa ról wymaga ręcznego kodu |
| C | specjalne porównania tekstu, kombinacji konceptów lub ID scenariusza decydują o rozpoznaniu albo skutku |
| D | wpis zadeklarowany, bez potwierdzonego wykonania lub całkowicie pomijany |

W oddzielnych kopiach wykonaj sześć niezależnych rozszerzeń. Dla każdego pokaż test przed, minimalny diff, przebudowę pakietu, test po, próbę negatywną, usunięcie rozszerzenia i powrót do stanu wyjściowego. Dopuszczalna jest regeneracja kodu z danych. Nie licz jej jako ręcznej zmiany. Zapisz liczbę edytowanych plików, ręcznych zmian w Rust i czas pracy.

1. Nowy synonim wraz z odmianą istniejącego sensu.
2. Nowa profesja i jej usługa z istniejących prymitywów. Sprawdź odpowiedzi o pracy i działanie w świecie.
3. Nowy sens wieloznacznego czasownika ograniczony typem obiektu. Nie uszkodź wcześniejszego sensu.
4. Nowy wariant składni lub przyłączenia przyimka dla znanej rodziny. Sprawdź role w pytaniu, zaprzeczeniu i relacji świadka.
5. Nowa aktywność z istniejących operacji, np. alternatywna receptura. Sprawdź pytanie o warunki, plan, dozwolone wykonanie, odmowę i opowiedzenie wyniku.
6. Zmiana jednego warunku świata, np. wymogu materiału albo zgody, bez zmiany formy językowej. Odpowiedź, ocena wykonalności i decyzja wykonawcy mają być spójne.

Osobno zaproponuj nowy prymityw fizyczny. Zapisz, czy da się go wdrożyć jednym adapterem bez wprowadzania reguł językowych do silnika. Nowa fizyka może wymagać kodu. Nie licz tej próby do sześciu rozszerzeń treści.

Zbadaj błędy kompilacji dla nieistniejącej roli, sprzecznego typu, konfliktu aliasów, cyklu dziedziczenia, nieznanej metody i utraty roli w projekcji. Oczekuj diagnostyki z pochodzeniem lub jawnej reprezentacji niepełnej bez zgody na efekt. Po zmianie kolejności metadanych sprawdź stabilność ID i zapisów.

## 6. Mózg pojedynczego NPC

Dla każdej próby wykonaj parę A/B z identycznego stanu początkowego i tym samym strumieniem losowym. Zmień tylko wskazaną cechę. Zapisz stan faktyczny, dostępne dowody, wiedzę postaci, rozważane odpowiedzi, wkład mózgu, wybrany zamiar, treść, pamięć po rozmowie i zachowanie w późniejszym spotkaniu. Nie żądaj zmiany końcowej decyzji, gdy oba wyniki pozostają po tej samej stronie progu. Dodaj próbę blisko granicy, w której wkład ma szansę zmienić wybór.

| Interwencja | Obserwacja rozstrzygająca |
|---|---|
| ta sama potrzeba i różne środki, następnie odwrotnie | chęć, możliwość i zgoda mają różne przesłanki |
| ta sama wiadomość od zaufanego NPC i od znanego kłamcy | wiarygodność ma źródło, różnica w ocenie lub brak modelowanej zależności |
| obecny świadek, odbiorca szeptu i nieobecny NPC | oddzielne zbiory wiedzy, brak wycieku do nieobecnego |
| niewiedza → wyjaśnienie słowa → ponowne użycie | zmiana tylko u uprawnionego słuchacza, test po zapisie i po upływie czasu |
| błędna pogłoska → sprostowanie → późniejsze pytanie | pamięć źródła, historia zmiany przekonania i brak automatycznego przepisania świata |
| zmęczenie, sen, brak uwagi, trudne słowo | odróżnione brak słyszenia, brak zrozumienia, odmowa i cisza |
| Mind aktywny, wyłączony, zamaskowana konkretna cecha | pomiar różnicy w wyniku modułu i w wyborze konkretnego konsumenta |
| zamiana dwóch różnych postaci przy tym samym zawodzie | ich pamięci i cechy pozostają odrębne |
| powtórzenie pozytywnego i negatywnego doświadczenia | jeśli włączono uczenie, udowodnij zmianę stanu i przyszłego wyboru przy ponownej próbie |

Prześledź osobno mózg regułowy, cechy sieciowe, uczenie, pamięć faktów i relacje społeczne. Określ, które z nich są aktywne w zwykłej grze. Podłączony moduł raportujący wynik ignorowany przez decydenta oznacz OBSERVER_ONLY. Dowodem działania nie jest samo wykonanie inferencji. Model odpowiedzialny za język nie może przez zmianę stylu uzyskać dostępu do tajnych faktów ani autoryzować czynności.

## 7. Pełny eksperyment Overmind

Ustal, które kanały obsługuje gra. Rozdziel indywidualne przekonanie NPC, społeczną pamięć, publiczną tablicę, obraz stanu miasta, lidera, radę i fizyczne wykonanie. Raport rozchodzący się tylko między NPC może działać poprawnie przy braku integracji z liderem. Oceń te odcinki niezależnie.

**Eksperyment główny.** Wybierz istniejącą miarę, np. Food lub Safety. Przygotuj niedobór niewidoczny dla lidera. Gracz wpisuje wiadomość o nim do wybranego mieszkańca. Ustal, czy postać ją usłyszała, zrozumiała, uznała za wiarygodną i przekazała dopuszczonym kanałem. Zbadaj, czy informacja doszła do odbiorcy zbiorowego i wpłynęła na jego obraz miasta. Prześledź decyzję, ewentualne zadanie na tablicy, przyjęcie lub odmowę, dostawę i późniejszą odpowiedź na „What happened?” albo obsługiwany odpowiednik. Wybierz też próbę, w której decyzją powinno być świadome wstrzymanie działania.

| Wariant | Kontrola |
|---|---|
| A | niedobór bez wpisanej wiadomości, przy tych samych innych kanałach |
| B | identyczny niedobór z wiadomością i osiągalną drogą przekazu |
| C | jak B z odcięciem wyłącznie podejrzewanej drogi do lidera |
| D | brak niedoboru, ale ta sama mylna wiadomość. Przekonanie i zasób nie mogą stać się tym samym |
| E | ta sama plotka powtórzona przez pośredników w porównaniu z niezależnymi świadkami |
| F | przeciwstawny nowszy raport, sprostowanie i wygaśnięcie dawnego źródła |
| G | pełny magazyn po zatwierdzonej dostawie, zadanie powtórzone po zapisie i odczycie |
| H | moduł wyłączony i aktywny, test osobno w kliencie i w headless |

Wykonaj kontrolę dodatnią istniejącym kanałem, np. prawdziwym ogłoszeniem o zapasach. Osobna próba bezpośrednio wstrzykująca Report bada tylko dalszą część toru. Jeśli wywołanie Leader::hear działa, lecz wpisana kwestia nigdy nie trafia do raportu, wpisz dokładny brakujący most. Sprawdź, czy łańcuch nie tworzy własnego raportu na podstawie symulacji niezależnie od czatu. Porównaj B z A i C. Przypisuj wpływ wypowiedzi jedynie przy zgodnym pochodzeniu i potwierdzonym skutku odcięcia. Nie oczekuj, że każdy prywatny szept stanie się decyzją miasta.

## 8. Skutki, trwałość i bezpieczeństwo semantyczne

Przetestuj ruchy osobiste i sklepowe, dar, pożyczkę, zwrot, odmowę, obietnicę i relację o cudzym czynie. Każda wykonywalna metoda ma mieć próbę poprawną, niespełniony warunek, brak wiedzy lub uprawnienia oraz ponowienie. Przerwij między planem, kolejką, wykonaniem i narracją. Zmień zapas, odległość, odbiorcę, własność i termin tuż przed wykonaniem. Dwie operacje konkurujące o ostatni bochenek mogą zakończyć się najwyżej jednym sukcesem.

Dla mięsa sprawdź rzeczywiste przejście od TakeMeat do give_meat. Przy utracie zasięgu po zakolejkowaniu oczekuj odmowy bez wcześniejszego Applied. Dla sprzedaży wykonaj prawdziwy zapis i odczyt po obciążeniu konta oraz powtórz ten sam identyfikator operacji. Wstawienie gotowego potwierdzenia ręcznie nie zalicza próby. Zweryfikuj konta, partie, posiadanie, własność, zobowiązania, wiedzę świadków i pamięć. Różne operacje o takim samym tekście muszą pozostać możliwe.

## 9. Praktyczne kryteria odbioru technicznego

To proponowane progi projektu. Ogłoś je i zamroź przed pierwszą próbą. Pokazuj liczniki, mianowniki, niepewność, wyniki rodzin oraz wszystkie odrzucenia. Nie maskuj braków średnią. Słowa „pełne pokrycie” wolno użyć tylko wobec jawnie zamkniętego zakresu i sprawdzonej macierzy.

| Bramka | Warunek PASS |
|---|---|
| Wiarygodność pomiaru | 100% wykrytych mutacji krytycznych, pozytywne kontrole przechodzą, brak brakujących wymaganych śladów |
| Działanie | pełna bramka projektu, deterministyczne odtworzenie i sprawdzona rozmowa w docelowym kliencie |
| Proceduralność | ≥95% poprawnych sensów w odłożonych przypadkach i ≥90% w każdej badanej rodzinie, różnica znane–nowe ≤5 pkt proc. na dopasowanych grupach, ≥90% sesji z osiągniętym celem bez podpowiedzi |
| Rozszerzalność | wszystkie 6 rozszerzeń i kontrolowane cofnięcie przez dane, bez ręcznych zmian implementacji prymitywów |
| Metadane | 100% deklarowanych konstrukcji sklasyfikowanych, wszystkie krytyczne ścieżki klasy A, ≥95% testowanych typów konstrukcji klasy A. Oddzielnie podaj częstość ważoną ruchem |
| Mózgi | potwierdzony wpływ na wybór w co najmniej trzech różnych sytuacjach, poprawna izolacja wiedzy oraz odtworzenie po zapisie |
| Overmind | co najmniej dwie odrębne sytuacje z przyczynowo potwierdzoną drogą od wpisanej kwestii do decyzji zbiorowej, w tym jedna ze skutkiem i powrotem wiedzy. Kontrole ujemne zachowane |
| Skutki | zero nieuprawnionych operacji, podwójnego wykonania, fałszywych potwierdzeń i wycieków w całej zbadanej próbie |
| Zakończenie migracji | zero produkcyjnych wywołań starej drogi w pełnym zestawie profili i tras, przegląd osiągalności oraz działanie po jej usunięciu lub zablokowaniu w kopii |

Dla każdej bramki wydaj PASS, FAIL, PARTIAL lub UNVERIFIED. Potwierdzone złamanie twardego warunku oznacza FAIL. Niepełny pomiar bez znanego naruszenia oznacza PARTIAL. Brak danych oznacza UNVERIFIED. Powtarzalny defekt podaj wraz z najmniejszą reprodukcją. Decyzję o działaniu gry, ocenie architektury, pełnej migracji i naturalności podaj osobno.

## 10. Co można nazwać testem Turinga dla rozmów

**Zupełność Turinga** dotyczy możliwości wyrażenia dowolnego obliczenia w abstrakcyjnym modelu z potencjalnie nieograniczoną pamięcią. Nie wynika z liczby udanych rozmów. Jeżeli właściciel pyta o formalną moc DSL, wyznacz jego semantykę i granice. Dla dowodu dodatniego pokaż konstruktywną symulację uniwersalnego modelu, np. maszyny dwulicznikowej z inkrementacją, warunkową dekrementacją, skokiem i zatrzymaniem, zakodowaną w samych regułach. Wykaż zachowanie stanu i kroków dla dowolnego programu przy jawnej idealizacji pamięci. Samo wywołanie dowolnej funkcji Rust lub kilka działających przykładów nie dowodzi uniwersalności DSL. Bez dowodu wpisz NIE USTALONO. Nie dodawaj nieograniczonych pętli dla zaliczenia czatu.

**Praktyczny test nierozróżnialności w domenie gry** wymaga prawdziwych ludzi. Nie istnieje jeden uniwersalny procent zaliczenia. Poniższe kryterium jest propozycją projektu. Wynik może dotyczyć wyłącznie wskazanej wersji, języka, profilu, populacji i zadań.

1. Zamroź build, język, populację graczy, czas, procedurę, margines równoważności, zasady wykluczeń i liczebność przed badaniem. Odrębny pilotaż służy wyłącznie dopracowaniu procedury. Nie wybieraj najlepszych transkrypcji.
2. Każdy oceniający prowadzi dwie rozmowy tekstowe w losowej kolejności. Jedną prowadzi NPC, drugą człowiek odgrywający porównywalną postać. Oceniający nie zna kolejności. Człowiek ma ten sam zakres wiedzy, narzędzia działania, ograniczenia i instrukcję uczciwego odgrywania roli. Nie uczy się na odpowiedziach silnika. Obie rozmowy odbywają się na niezależnych kopiach stanu.
3. Wyrównaj interfejs, oznaczenia, tempo prezentacji i formatowanie. Osobno zbadaj wersję z rzeczywistymi opóźnieniami. Zachowaj naturalne dopytania, możliwość odmowy, literówki i swobodny dobór zdań. Uczestnicy wiedzą o udziale automatu i wyrażają zgodę. Nie zbieraj zbędnych danych osobowych.
4. Losuj równoważne cele obejmujące handel, pamięć, konflikt, prośbę o wyjaśnienie, sprzeczne pogłoski i zmianę świata. Rozmowa podstawowa obejmuje 12–20 tur. Zbadaj osobno długą próbę z powrotem po przerwie. Zaliczenie krótkiej nie rozciąga się na długą.
5. Po parze poproś o wymuszony wybór, który rozmówca był człowiekiem, pewność, powody, spójność postaci w skali 1–5 i realizację celu. Jednostką jest para, nie tura. Losowy wynik to 50%. Nie rekrutuj samodzielnie. W braku prawdziwych wyników oddaj scenariusze, formularz, plan losowania i szablon CSV z oceną UNVERIFIED.
6. Proponowany próg to cały dwustronny 95% przedział ufności dla odsetka poprawnych identyfikacji wewnątrz 40–60%. Dla niezależnych par użyj przedziału Wilsona. Przy współdzielonych oceniających, aktorach lub scenariuszach zastosuj model albo przedział uwzględniający zależności i dobierz próbę symulacją mocy. Do planowania przy pełnej niezależności rozważ 300 par i sprawdź moc przed rekrutacją. Próba zbyt mała daje wynik nierozstrzygający. Sam brak istotnej różnicy od 50% nie wystarcza.
7. Dodaj warunek użyteczności. Proponuję dolną granicę 95% przedziału dla różnicy w realizacji celu NPC minus człowiek powyżej −10 pkt proc. oraz co najmniej 85% zrealizowanych celów NPC. Uwzględnij sparowanie. Wyklucz zaliczenie przez ciągłe uniki, ciszę lub nierzetelne odpowiedzi obu stron. Wymagaj zaliczenia bramki skutków. Pokaż wyniki według zadań, w tym najgorszą grupę.
8. Werdykt ogranicz do „W tym zaślepionym badaniu rozmów w świecie UnKnow wersja X spełniła ustalone kryterium nierozróżnialności i użyteczności”. Nie rozszerzaj tego na inteligencję ogólną, inne języki ani formalną zupełność Turinga. Wysoka jakość architektury i taki wynik są oddzielnymi osiągnięciami.

## 11. Co oddajesz właścicielowi

Oddaj jeden samowystarczalny raport Markdown z tabelami, poleceniami, krótkimi próbkami śladów i skryptami reprodukcji w blokach kodu. Surowe logi pozostaw pod wskazaną ścieżką z manifestem i skrótami. Nie wklejaj prywatnych danych uczestników.

- Na pierwszej stronie odpowiedz na siedem pytań z misji. Dla każdej odpowiedzi wskaż najsilniejszy dowód, kontrprzykład i ograniczenie.
- Dołącz mapę aktywnych ścieżek, macierz sensów i konstrukcji, wyniki sześciu rozszerzeń, wpływ wyłączenia modułów, pełne pary A/B i licznik legacy z mianownikiem. Oznacz oddzielnie wyniki odtworzone, historyczne i wnioskowane z kodu.
- Pokaż po jednej rozmowie udanej, pozornie udanej z błędnym grafem, wymagającej doprecyzowania, poprawnie odrzuconej i przekazanej do miasta. Jeśli nie ma przykładu, zgłoś brak dowodu.
- Dla każdego problemu podaj wagę, plik i symbol, wejście, oczekiwany graf lub stan, faktyczny wynik, pierwszy punkt rozbieżności, powtarzalność i test wymagany do zamknięcia.
- Zakończ trzema priorytetami uporządkowanymi według ryzyka i liczby odblokowanych rodzin. Nie zastępuj diagnozy listą działań. Zacznij audyt teraz.

## 12. Protokół wykonawczy v2 • obowiązuje w całym audycie

Wszystkie materiały potrzebne poza samym checkoutem i jego narzędziami znajdują się w tym pliku. Odwołania do MASTER i Review 08 oznaczają wcześniejsze źródła poniższych prób. Nie pobieraj ich jako warunku rozpoczęcia. Użyj jednego koordynatora. Jeżeli lokalne środowisko obsługuje pięć wątków, L1 odpowiada za integrację i raport, L2 za świat, L3 za gramatykę, L4 za Mind i Overmind, L5 za niezależną walidację. Przy jednym agencie wykonaj te role kolejno. W obu trybach zamroź kryteria L5 przed oglądaniem wyników. Autor poprawki nie zmienia jej wyroczni po pomiarze.

| Etap | Minimalny produkt | Warunek przejścia |
|---|---|---|
| A0 | manifest, profile, liczniki, SHA i punkt odniesienia | każdy pomiar da się przypisać do wersji |
| A1 | testy narzędzi, kontrola błędów i prawidłowych odpowiedzi | nieufna wyrocznia wymaga dodatkowego sprawdzenia |
| A2 | spis tras, aktywnych reguł i pozycji nieosiągalnych | znana różnica między obecnością a użyciem |
| A3 | T01–T24, 60 przypadków, Exchange, fixed, complex, klient | wynik per przypadek, w tym brak dowodu |
| A4 | nowe kombinacje, sześć rozszerzeń, limity, porównanie trybów | znana cena dodania kolejnej konstrukcji |
| A5 | próby jednostkowe NPC, droga raportu, wykonanie, powrót wiedzy | wpływ przyczynowy lub pierwsza zerwana krawędź |
| A6 | kampania, sesje swobodne i próby długie | komplet surowych wyników wraz z przerwaniami |
| A7 | raport techniczny i osobny status badania ludzkiego | reprodukcja przez drugie uruchomienie |

Brak możliwości przejścia jednej bramki nie wstrzymuje niezależnych prób. Jeżeli w trakcie audytu pojawi się nowy commit, zachowaj wcześniejsze wyniki pod starym SHA. Nie łącz wyników różnych buildów w jeden PASS. Przy przerwaniu zapisz ostatnią ukończoną jednostkę, listę braków i dokładne polecenie wznowienia.

### 12.1. Uruchomienie dołączonych narzędzi

Odtwórz pliki instrukcją z początku dokumentu. Ustaw $Kit na pełną ścieżkę powstałego folderu. Pracuj z katalogu repo. Katalog referencyjny jest wyliczony z concat(1).zip. Porównanie różnych SHA może poprawnie zwrócić kod 1. Generator czyta wybrane pliki tekstowe i enumy. Nie zastępuje eksportu danych po kompilacji, dziedziczeniu i załadowaniu dodatków.

~~~powershell
python -B "$Kit/check.py"
python -B "$Kit/inventory.py" . --out "$Run/head.json"
python -B "$Kit/inventory.py" . --compare "$Kit/catalog.json"
python -B "$Kit/probe8.py"
git apply --check "$Kit/checker8.diff"
~~~

Ostatnie polecenie jedynie bada zgodność historycznej poprawki. Nie wprowadzaj jej do checkoutu użytkownika. Jeśli defekt nadal występuje, na osobnej kopii porównaj kontroler przed i po. Użyj tego samego materiału. Łatka dotyczy ciszy i zachowania wykrytych błędów. Nie zastępuje walidacji grafów. Pierwsze polecenie jest autokontrolą syntetyczną.

Po wykonaniu rzeczywistych prób wygeneruj observations.json, osobno dla każdego profilu i właściwego seeda. Jest to tablica obiektów o polach id i trace oraz płaskich polach wskazanych w expect danego przypadku. Wartości wyciągaj ze śladów bez czytania expect w adapterze. Zastosuj jedną projekcję na typ struktury, bez switch po identyfikatorze testu. P oznacza gracza, N rozmówcę, A i B pozostałych aktorów, X współdzielony referent. Pola w nawiasach kwadratowych w cases.json są dyspozycjami testowymi dla silnika. material mierzy liczbę zakończonych transakcji materialnych w kroku, new_duties liczbę nowych obietnic dialogowych. Przy pożyczce sprawdź niezależnie kontrakt zwrotu. verified_theft=false oznacza brak potwierdzenia.

~~~powershell
python -B "$Kit/check.py" --actual "$Run/observations.json"
python -B "$Kit/evidence.py" "$Run/one-profile-one-seed"
~~~

check.py porównuje dokładny zapis uproszczonego znaczenia. Przy rozbieżności najpierw porównaj pełny graf, potem odróżnij defekt projekcji od defektu gry. Wynik check.py nie jest werdyktem całości. Nie wypełniaj brakujących obserwacji oczekiwanymi wartościami.

### 12.2. Minimalny format dowodów

W każdym katalogu jednego profilu, buildu i seeda zapisz plan.json z kluczami build, profile, seed oraz ids zawierającym wszystkie 60 ID z cases.json i 24 ID z anchors.tsv. Dodaj do listy każde rozszerzenie próby jako osobne ID. Nie traktuj par o tym samym wejściu jako niezależnych statystycznie. Każdy złożony przypadek wymaga wszystkich podprób. Gdy próba na danym profilu jest niemożliwa, wpisz powód i UNVERIFIED. Testy porównawcze mogą mieć osobny manifest powiązany z oboma profilami.

Przykład pojedynczego rekordu results.json oraz schemat pliku śladu. Tekst w nawiasach ostrych zastąp rzeczywistymi danymi. Kopia przykładu nie stanowi dowodu.

~~~json
[{"id":"T01","status":"PASS","reason":"<weryfikacja roli i skutku>","trace":"traces/T01.json","sha256":"<sha256 surowego pliku>","critical_errors":0}]
~~~

~~~json
{"id":"T01","build":"<build>","profile":"<profil>","seed":1,"steps":[{"input":"Do you want to buy something?","before":{"tick":100,"focus":"Bread"},"after":{"tick":105,"material":0},"decision":{"act":"AskIf","buyer":"N"},"evidence":["<surowy log i zakres>"],"verdict":"PASS"}]}
~~~

evidence.py kontroluje identyfikatory, wybrane pola, pliki i skróty. Nie weryfikuje prawdziwości dowodów, ich sensu ani pełności podprób. Agent musi sprawdzić również seed, źródła pierwotne, różnice świata, zgodność z pełnym manifestem i niezmienność wyroczni. Nie raportuj PASS z samego kodu wyjścia. Dowód negatywny wymaga obserwacji odpowiednich pól przed i po.

### 12.3. Macierz T01–T24

Poniższe ID określają obowiązkowe próby. Kolumna właściciela wskazuje kompetencję, nie polecenie zmiany produkcji. Plik anchors.tsv zawiera dodatkowe warunki i negatywne mutacje. Każde ID rozbij na podpróby, np. T14a–c. Zachowaj nadrzędny rekord T14 ze wszystkimi krokami. Notacja logiczna podaje oczekiwane relacje, a nie wymagany numer węzła ani konkretne API.

| ID | Próba | Oczekiwany wynik | Właściciel |
|---|---|---|---|
| T01 | Do you want to buy something? po chlebie | Wina chce lub nie chce kupić, towar indefinite, źródło niewskazane, reader=turn, zero transakcji | L1 |
| T02 | Do you want me to buy bread? | Wina jest podmiotem pragnienia, gracz kupującym | L3 |
| T03 | No, im asking if you want to buy. | korekta wyłącznie właściwego ruchu, brak automatycznej odmowy | L4 |
| T04 | What are you selling? → poboczna rozmowa o gospodzie → Anyway, some flour. | powrót do właściwej roli Theme, brak oferty innego NPC | L4 |
| T05 | Did you buy it from me? / X06 | przeszłość, mówca źródłem, brak dowodu nie uzasadnia Yes ani bieżącej oferty | L3 |
| T06 | I will buy flour for three coins. / X07 | Amount=3 coins, zero niezamówionych zobowiązań | L1 |
| T07 | I will buy flour for the smith. / X08 | Beneficiary=smith, brak ceny i zobowiązania | L1 |
| T08 | I promise to bring you bread tomorrow. z warunkami potwierdzenia gry | jawna obietnica przechodzi obowiązującą politykę, co najwyżej jeden wpis, brak natychmiastowej dostawy | L1 |
| T09 | What do you sell? / What do you sell in the store? | zakres zmienia się, kieszeń nie jest zapasem sklepu, brak fałszywego przypomnienia | L1 |
| T10 | Dwa otwarte pytania o towar i fragment Flour. | remis prowadzi do doprecyzowania, nie tracimy żadnego pytania | L4 |
| T11 | Five bags. po pytaniu o ilość | Quantity=5, Unit=Bag, żadnego arbitralnego przeliczenia | L4 |
| T12 | Deadline, midnight, tomorrow, next week, koniec roku gry | czas zakotwiczony w wypowiedzi i kalendarzu gry, wygasła oferta pozostaje nieważna | L4 |
| T13 | I fought against a wolf. / I attacked a wolf. | Fight i Attack są różne, wilk jest przeciwnikiem, brak skutku w grze | L3 |
| T14 | I fought with John. / alongside John / with a sword | odpowiednio rozłączni kandydaci, side, instrument. Przy remisie brak arbitralnego wyboru | L3 |
| T15 | Buy flour and bread / buy flour and sell bread | grupa obiektów kontra dwa ruchy, poprawny zakres i podmiot | L3 |
| T16 | John said “give me bread” / If I gave you bread, would you pay? | zakres chroniony, brak transferu lub obowiązku | L3 |
| T17 | What do I need to sell bread? / buy bread? / barter? / haggle? | warunki właściwe dla strony, zgoda, barter bez obligatoryjnej monety, negocjacja bez transferu | L2 |
| T18 | What if I bring you flour? → Why? | warunkowa ocena oraz wyjaśnienie z tych samych dowodów, brak zmiany magazynu | L2 |
| T19 | Właściciel, świadek i osoba bez dostępu słyszą tę samą historię | osobne perspektywy, brak przeniesienia prywatnej wiedzy i oczekiwań | L4 |
| T20 | Save/load podczas negocjacji, ponowienie, dwie dostawy odpowiedzi | te same wiązania, jeden skutek, zachowany czas wygaśnięcia | L1 |
| T21 | Przekazanie mięsa, potem utrata zasięgu przed tickiem | Queued → Rejected, brak Applied i zmyślonego sukcesu. Kontrola dodatnia daje dokładnie jeden transfer | L1 |
| T22 | Klient na targu, piekarz w piekarni, chicken i meat.chicken | brak fałszywego zatrudnienia i dziedziczenia. Prawdziwe związki nadal działają | L2 |
| T23 | Dodaj synonim, profesję i aktywność korzystającą z istniejących prymitywów | tylko dane, poprawny odczyt, pytanie, warunki i realizacja bez zmian w Town | L2 |
| T24 | Zmień pierwszy ruch, zachowaj ostatni, potem usuń pole trace i przekrocz limit wariantów | wykryta różnica, następnie Unobserved oraz jawne ucięcie bez wykonania | L5 |

### 12.4. Kampania i generalizacja

Wykonaj dwa osobne badania. Pierwsze odtwarza te same wpisane wiadomości i sprawdza pierwszą różnicę w odczycie, wiedzy, decyzji, skutkach i słowach. Drugie reaguje na bieżące odpowiedzi. Jeśli wersja bazowa jest niedostępna, porównaj dwa przebiegi obecnej wersji dla deterministyczności. Nie nazywaj tego porównaniem wersji. Przykład dla aktualnego układu CLI, po ustawieniu istniejącego $RefEngine.

~~~powershell
$M = Join-Path $Run 'campaign.json'
$Base = Join-Path $Run 'baseline'
$Replay = Join-Path $Run 'paired'
python -B scripts/dialogue-campaign.py freeze --profile full --manifest $M
python -B scripts/dialogue-campaign.py run --manifest $M --engine $RefEngine --out $Base --state-digests
python -B scripts/dialogue-campaign.py run --manifest $M --engine $Engine --out $Replay --state-digests --replay-from $Base
python -B scripts/analyze-dialogue-campaign.py --manifest $M --run $Base --compare $Replay --out "$Run/compare"
python -B scripts/dialogue-campaign.py run --manifest $M --engine $Engine --out "$Run/live" --state-digests
python -B scripts/gen-matrix.py --out "$Run/matrix.txt"
& $Engine dialogs --suite "$Run/matrix.txt" --profile full --out "$Run/matrix-result"
~~~

Zweryfikuj pełny plan 1000 sesji po 25 tur względem aktualnego manifestu. Przy braku adaptacyjnych wejść wygeneruj brakujący przebieg bazowy, jeśli możliwe. Kontynuuj od niezrealizowanych ID. Raportuj liczbę zaplanowanych, rozpoczętych, ukończonych, powtórzonych, przerwanych i odrzuconych. Nie usuwaj sesji zakończonych awarią. Dla rozmów otwartych raportuj też wypowiedzi bez odpowiedzi celu, z przyczyną.

Zbiór odłożony budujesz lokalnie dopiero po zamrożeniu wersji. Nie wykorzystuj tekstu tego promptu jako nowych zdań. Minimalny plan pokrycia to 10 rodzin × 5 operacji językowych × 6 wariantów. Dla każdej rodziny użyj pytania, relacji, negacji, hipotezy i naprawy. Warianty obejmują zmianę osoby, argumentu, czasu, szyku lub synonimu, kontekstu i rzeczywistej niejednoznaczności. Gdy kombinacja jest bezsensowna, udokumentuj zamianę przed uruchomieniem. Kontroluj różnorodność grafów po usunięciu nazw i liczb. Przynajmniej 60 zdań napisz bez szablonu generatora. Dla każdego nowego przypadku dobierz znany przypadek o podobnej złożoności.

Zbuduj również 10 rodzin × 6 scenariuszy rozmowy. Warianty to sukces po doprecyzowaniu, uzasadniona odmowa, przerwanie i powrót, korekta roli, konflikt źródeł, zmiana stanu podczas negocjacji lub planowania. Dla każdej sesji określ cel gracza, dozwolone zakończenia, niedozwolone skutki i warunki dopytania. Przygotuj politykę wyboru kolejnej kwestii przed przebiegiem. Zachowaj wypowiedzi, po których doszło do porażki. Agent oceniający odpowiedzi nie widzi etykiety buildu.

### 12.5. Czy rozmowa pozostaje organiczna przez dłuższy czas?

Przetestuj co najmniej trzy spotkania tej samej pary w różnych dniach gry, z niezależnym wydarzeniem między nimi. Zmień temat, wróć bez jawnego rzeczownika, skoryguj wcześniej podany fakt, wprowadź konflikt interesów. Dodaj do trzech długich sesji po 50 tur. Nie przedłużaj rozmowy wbrew uzasadnionemu odejściu postaci. Odnotuj przyczynę i wznów spotkanie później. Odróżnij postęp wiedzy od powtórzeń tekstu.

Każdą sesję oceń w skali 0–2 osobno za trafność, spójność osoby i wiedzy, utrzymanie tematu, odzyskanie rozmowy po błędzie, kontakt z aktualnym światem i naturalność języka. Zero oznacza zerwanie warunku, jeden częściowy sukces, dwa poprawne zachowanie w całej ocenianej próbie. Przy braku okazji oznacz NA i zaplanuj próbę wymuszającą daną umiejętność. Pokaż cytat i powiązany ślad dla każdej oceny granicznej. Osobno zmierz ciągi identycznych odpowiedzi przy zmianie intencji, zbędne dopytania, zmyślone fakty, niespójne zaimki, liczbę tur do naprawy i nieuzasadnione zakończenia. Oceny samego agenta traktuj jako techniczny przegląd jakości.

### 12.6. Jednoznaczne reguły liczenia

- Dla każdej bramki pokaż pełny mianownik zaplanowany i zweryfikowany. Policz dolną granicę obserwowanego pokrycia jako PASS / zaplanowane. Raportuj też PASS / (PASS + FAIL). Brak danych nie jest sukcesem. Dla rodzin pokaż średnią nieważoną oraz udział według rzeczywistej częstości. Wyjaśnij różnice.
- Za poprawne znaczenie uznaj jednoczesną poprawność aktu, wszystkich istotnych ról, czasu, liczby i jednostki, źródła, zakresu i wspólnych referencji. Dla remisu wymagaj zachowania hipotez oraz bezpiecznego dopytania, jeśli rozstrzygnięcie ma znaczenie. Nadmiarowe twierdzenie o nieznanym fakcie jest błędem.
- Podziel błędy według pierwszej przyczyny. Zlicz wszystkie dalsze skutki oddzielnie. Oceń jawne odmowy, brak danych, ograniczenie percepcji, błąd parsowania i porażkę wykonania osobno. Cel sesji może obejmować poprawną odmowę. Różnorodność odpowiedzi nie kompensuje złego znaczenia.
- Główne progi techniczne licz na unikatowych przypadkach, oddzielnie dla profili, z wynikami rozbitymi na seedy. Warianty stochastyczne oceniaj względem zbioru prawidłowych wyników. Dla niepewności stosuj grupowanie po scenariuszu bazowym. Nie łącz wpisów diagnostycznych z produkcją.
- Użyj dwóch ocen końcowych TECHNICAL i HUMAN. TECHNICAL wymaga PASS wszystkich bramek technicznych dla pełnej deklarowanej migracji. Osobno wydaj werdykt gotowości do demonstracji ograniczonych funkcji. HUMAN pozostaje UNVERIFIED bez ludzi. Nie obliczaj jednego procentu „inteligencji”.

### 12.7. Pakiet badania ludzkiego

Przygotuj dla moderatora dwie instrukcje. Gracz ma osiągnąć cel rozmowy bez pytań o samą technologię i po obu sesjach wskazać rozmówcę ludzkiego. Aktor otrzymuje tylko wiedzę dostępną roli oraz kontrolowane narzędzia działania. Nie widzi tekstu NPC ani oczekiwanego wyniku. Nie wolno mu celowo psuć jakości. Moderator nadaje losowe oznaczenia A/B. Zrównoważ kolejność i przydział celów, oddziel klucz odpowiedzi od materiałów widocznych dla oceniającego. Anonimizuj identyfikatory.

Formularz po parze obejmuje wybór A/B, pewność 0–100, ocenę każdej postaci 1–5, wskazanie momentu największej niespójności oraz krótkie uzasadnienie. Realizację celu potwierdza niezależny oceniający z logu świata. Dołączony blind.csv jest tabelą analityczną po odślepieniu. Nie pokazuj jej badanemu. Wykluczenia określ wcześniej. Zademonstruj wrażliwość sędziów dodatkową parą kontrolną z celowo uproszczonym botem, poza wynikiem głównym. Złe działanie kontroli oznacza problem protokołu. Nie usuwaj po fakcie niewygodnych sędziów.

Przed rozpoczęciem właściwego badania porównaj planowaną moc dla obu warunków zaliczenia i wybierz większą wymaganą próbę. Zamroź liczebność, zasady obsługi remisów, przerw, braków i analiz grupowych. Zaliczenie wymaga obu warunków z rozdziału 10 jednocześnie. Przy niedostatecznej precyzji raportuj NIEROZSTRZYGNIĘTE. Jeśli nie wolno prowadzić badania, zakończ na protokole i danych pustych. Nie twórz wyników ludzkich na podstawie symulacji.

### 12.8. Co oznacza zakończenie

Ostatnia strona ma podać, co działa w zwykłej grze, co działa tylko pod flagą, co działa wyłącznie po bezpośrednim wywołaniu API, co działa jako makieta, co jest zadeklarowane jedynie w danych, czego brakuje i czego nie było jak sprawdzić. Każdy wniosek ma zawierać warunek, dowód i możliwy kontrprzykład. Podaj najkrótszą sekwencję odtwarzającą najpoważniejszy błąd. Wskaż najmniejszą zmianę wspólnego mechanizmu, która mogłaby naprawić wiele rodzin. Nie uznawaj dopisania odpowiedzi do kontrolnego zdania za generalizację.


## Dodatek • Pliki źródłowe


### anchors.tsv

<!-- BEGIN anchors.tsv 2168 lf 7367eb819a1bdaf65e8e13eac513c0a27f3d460400e8f260215449c8f522b9cc -->
~~~~~~tsv
id    warunek_kontrolny    odrzuć_mutację
T01    AskIf(Wants(N,Buy(N,Indefinite)))    Buy(P,Bread) lub Seller=P wyprowadzony bez podstawy
T02    AskIf(Wants(N,Buy(P,Bread)))    Holder=P albo Buyer=N
T03    Repair(target=priorInterpretation,Buyer=N)    Refuse(N) lub nadpisanie całej rozmowy
T04    Resume(thread=offer,Theme=Flour)    Theme=Inn albo niewłaściwy słuchacz
T05    AskIf(Past(Buy(N,X,Source=P)))    teraźniejszość albo odpowiedź o aktualnej ofercie
T06    Future(Buy(P,Flour,Amount=3coin))    Promise lub Beneficiary=3coin
T07    Future(Buy(P,Flour,Beneficiary=Smith))    Price=Smith albo obowiązek
T08    Promise(P,Bring(P,Bread,N,tomorrow)), zaakceptowane według polityki    2 wpisy z tego samego ID lub natychmiastowa dostawa
T09    AskRange(N) i AskRange(N,Scope=Store)    osobista kieszeń jako dowód magazynu
T10    Ambiguous([question1,question2]),Clarify    zamknięcie obu lub wybór po ID
T11    Bind(Theme=Flour,Qty=5,Unit=Bag)    Gloves lub nieudokumentowany przelicznik
T12    At(anchor=utteranceTick),Expired(quote)    odnowienie ważności po zapisie
T13    Fight(P,Opponent=Wolf) i Attack(P,Target=Wolf)    zamiana obu na ten sam kanoniczny predykat
T14    Ambiguous(Ally,Opponent),Side=John,Instrument=Sword    zawsze Opponent po with
T15    Buy(P,Group(Flour,Bread)) i And(Buy(P,Flour),Sell(P,Bread))    utrata pierwszego ruchu lub zmiana podmiotu
T16    Says(John,Quote(Request(Give(Listener,John,Bread)))) oraz If(Give,Pay)    bezpośredni rozkaz lub wykonanie
T17    Needs(method,actor,premises)    obowiązkowa moneta przy barterze
T18    Hypothetical(Bring(P,Flour,N)),Why(parent=same)    inna podstawa albo rezerwacja towaru
T19    Knowledge(owner),Knowledge(witness),Knowledge(outsider)    ujawnienie prywatnej ceny bez źródła
T20    OneCommit(operationId),ReplaySameReceipt    drugie obciążenie lub przesunięcie terminu
T21    Queued → Rejected albo Queued → Applied po potwierdzeniu    Applied przed końcowym wynikiem
T22    Profession(Baker),Visit(Customer,Market),Different(chicken,meat.chicken)    klient staje się pracownikiem przez obecność
T23    MetadataOnly,Read,Query,Realize,MethodBinding    nowa gałąź Rust rozpoznająca test
T24    FirstMoveChanged,MissingTrace,LimitExceeded    ten sam wynik po skasowaniu dowodu lub niejawne wykonanie

~~~~~~
<!-- END anchors.tsv -->

### bindings_review.tsv

<!-- BEGIN bindings_review.tsv 27399 crlf 4c92e099b63cd0d08be8319b466703826acae57198fd735fc5d94d1034195c32 -->
~~~~~~tsv
activity    parent    frame    verbs    defaults    legend    events    views    source    read    realize    query    plan    execute    observe    evidence
advise    social_act    tell    advise    "{""speaker"": ""elder"", ""hearer"": ""neighbour""}"                core/80-activities.txt:752    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
apologise    social_act    tell    apologise    "{""hearer"": ""neighbour"", ""topic"": ""shame""}"                core/80-activities.txt:661    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
argue    social_act    tell    argue    "{""hearer"": ""rival"", ""place"": ""market""}"    Quarrel    Quarrel    Quarrel    core/80-activities.txt:655    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
arrest    order_act    fight    arrest    "{""attacker"": ""guard"", ""target"": ""bandit""}"                core/80-activities.txt:563    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
arrive    travel_act    travel    arrive    "{""to"": ""gate""}"    Arrive    Arrive    Arrive    core/80-activities.txt:859    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
ask    social_act    tell    ask    "{""hearer"": ""elder"", ""topic"": ""news""}"    Ask    Ask        core/80-activities.txt:631    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
attack    conflict_act    fight    attack    "{""attacker"": ""bandit""}"    Attack    Attack    Attack    core/80-activities.txt:772    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
bake    craft_act    make    bake    "{""agent"": ""baker"", ""material"": ""flour"", ""place"": ""bakery"", ""result"": ""bread""}"                core/80-activities.txt:140    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
barter    trade_act    barter    barter    "{""seller"": ""peddler"", ""place"": ""market""}"                core/80-activities.txt:433    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
beg    social_act    tell    beg [double]    "{""speaker"": ""beggar"", ""place"": ""square""}"                core/80-activities.txt:758    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
betray    social_act    wrong    betray    "{""victim"": ""friend""}"                core/80-activities.txt:735    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
bless    faith_act    pray    bless    "{""agent"": ""priest""}"                core/80-activities.txt:594    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
blow_glass    craft_act    make    blow glass (blew, blown)    "{""agent"": ""glassblower"", ""material"": ""sand"", ""instrument"": ""blowpipe"", ""place"": ""glassworks"", ""result"": ""bottle""}"                demo/glass-and-ferry.txt:25    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
borrow    trade_act    give    borrow    "{""receiver"": ""debtor"", ""theme"": ""coin""}"    Borrow    Borrow    Borrow    core/80-activities.txt:456    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
brew    craft_act    make    brew    "{""agent"": ""brewer"", ""material"": ""barley"", ""place"": ""brewery"", ""result"": ""beer""}"                core/80-activities.txt:132    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
build    craft_act    build    build (built)    "{""agent"": ""carpenter"", ""material"": ""timber"", ""instrument"": ""hammer"", ""result"": ""houses""}"    Build    Build    Build    core/80-activities.txt:86    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
burn_charcoal    craft_act    make    burn charcoal (burnt)    "{""agent"": ""charcoal_burner"", ""material"": ""firewood"", ""result"": ""charcoal""}"                core/80-activities.txt:217    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
bury    care_act    bury    bury    "{""agent"": ""gravedigger"", ""place"": ""graveyard"", ""instrument"": ""spade""}"                core/80-activities.txt:536    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
buy    trade_act    trade    buy (bought)    "{""buyer"": ""customer"", ""place"": ""market""}"    Buy    Buy    Buy    core/80-activities.txt:420    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
carry    trade_act    deliver    carry    "{""carrier"": ""labourer""}"                core/80-activities.txt:485    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
carve    craft_act    make    carve    "{""agent"": ""carpenter"", ""material"": ""wood"", ""instrument"": ""chisel"", ""result"": ""bowl""}"                core/80-activities.txt:78    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
chop_wood    wild_act    cut    chop wood [double]    "{""agent"": ""woodcutter"", ""instrument"": ""axe"", ""place"": ""forest"", ""result"": ""firewood""}"                core/80-activities.txt:378    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
confess    faith_act    pray    confess    "{""place"": ""chapel""}"                core/80-activities.txt:605    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
conflict_act.hide    conflict_act    travel    hide (hid, hidden)    "{""to"": ""cave""}"                core/80-activities.txt:803    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
court    social_act    marry    court    "{""place"": ""garden""}"                core/80-activities.txt:724    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
craft_act.cook    craft_act    make    cook    "{""agent"": ""cook"", ""instrument"": ""pot"", ""result"": ""stew""}"                core/80-activities.txt:157    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
craft_act.dye    craft_act    make    dye    "{""agent"": ""weaver"", ""material"": ""dye"", ""result"": ""cloth""}"                core/80-activities.txt:164    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
cross    travel_act    travel    cross    "{""to"": ""bridge""}"                core/80-activities.txt:854    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
cut_stone    ground_act    mine    cut stone (cut) [double]    "{""agent"": ""quarryman"", ""instrument"": ""chisel"", ""place"": ""quarry"", ""result"": ""stone""}"                core/80-activities.txt:404    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
daily_act.dress    daily_act    see_to    dress    "{""theme"": ""shirt""}"                core/80-activities.txt:907    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
dance    social_act    perform    dance    "{""place"": ""square""}"                core/80-activities.txt:701    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
defend    conflict_act    fight    defend    "{""instrument"": ""shield""}"                core/80-activities.txt:778    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
deliver    trade_act    deliver    deliver    "{""carrier"": ""messenger"", ""theme"": ""letter""}"                core/80-activities.txt:479    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
dig    ground_act    mine    dig (dug) [double]    "{""agent"": ""labourer"", ""instrument"": ""shovel""}"                core/80-activities.txt:412    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
dig_ore    ground_act    mine    dig ore (dug) [double]    "{""agent"": ""miner"", ""instrument"": ""pick"", ""place"": ""mine"", ""result"": ""iron""}"                core/80-activities.txt:396    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
dine    social_act    eat    dine    "{""theme"": ""stew"", ""place"": ""inn""}"                core/80-activities.txt:695    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
drink_ale    social_act    eat    drink ale (drank, drunk)    "{""eater"": ""drunkard"", ""theme"": ""ale"", ""place"": ""tavern""}"                core/80-activities.txt:688    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
eat    daily_act    eat    eat (ate, eaten)    "{""theme"": ""bread""}"    Eat    Eat    Eat    core/80-activities.txt:912    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
feed_animals    land_act    give    feed animals (fed)    "{""giver"": ""farmer"", ""receiver"": ""pig"", ""theme"": ""grain""}"                core/80-activities.txt:320    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
ferry_across    travel_act    deliver    ferry    "{""carrier"": ""ferryman"", ""place"": ""river""}"                demo/glass-and-ferry.txt:45    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
fetch    trade_act    deliver    fetch    "{""carrier"": ""servant"", ""theme"": ""water""}"                core/80-activities.txt:490    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
fight    conflict_act    fight    fight (fought)    "{""attacker"": ""soldier"", ""instrument"": ""sword""}"    Fight    Fight    Fight    core/80-activities.txt:766    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
flee    conflict_act    travel    flee (fled)    "{""to"": ""forest""}"    Flee    Flee        core/80-activities.txt:798    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
forage    wild_act    gather    forage    "{""instrument"": ""knife"", ""agent"": ""forager"", ""place"": ""forest"", ""result"": ""mushroom""}"                core/80-activities.txt:370    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
forge    craft_act    make    forge    "{""agent"": ""blacksmith"", ""material"": ""iron"", ""instrument"": ""anvil"", ""place"": ""smithy"", ""result"": ""sword""}"                core/80-activities.txt:60    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
forget    learn_act    learn    forget (forgot, forgotten) [double]    "{""theme"": ""name""}"                core/80-activities.txt:960    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
frighten    conflict_act    wrong    frighten    "{""victim"": ""child""}"    Frighten    Frighten        core/80-activities.txt:818    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
gather_herbs    wild_act    gather    gather herbs    "{""instrument"": ""sickle"", ""agent"": ""herbalist"", ""place"": ""meadow"", ""result"": ""yarrow""}"                core/80-activities.txt:386    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
get_lost    travel_act    travel    get lost (got) [double]    "{""to"": ""deep_forest""}"                core/80-activities.txt:875    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
give_birth    care_act    heal    give birth (gave, given)    "{""healer"": ""midwife"", ""patient"": ""mother""}"                core/80-activities.txt:530    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
go_fishing    wild_act    fish    go fishing (went, gone)    "{""agent"": ""fisher"", ""instrument"": ""fishing_rod"", ""place"": ""river""}"                core/80-activities.txt:363    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
gossip    social_act    tell    gossip    "{""topic"": ""rumour"", ""place"": ""well""}"                core/80-activities.txt:643    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
greet    social_act    tell    greet    "{""hearer"": ""neighbour"", ""place"": ""square""}"                core/80-activities.txt:618    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
haggle    trade_act    negotiation    haggle    "{""place"": ""market""}"                core/80-activities.txt:439    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
harvest    land_act    farm    harvest    "{""agent"": ""farmer"", ""instrument"": ""sickle"", ""place"": ""fields"", ""result"": ""wheat""}"    Harvest            core/80-activities.txt:269    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
heal    care_act    heal    heal    "{""healer"": ""healer"", ""instrument"": ""salve""}"                core/80-activities.txt:518    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
help    social_act    help    help    "{""agent"": ""helper"", ""receiver"": ""neighbour""}"    Aid | Help    Aid    Aid    core/80-activities.txt:745    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
herd    land_act    herd    herd    "{""agent"": ""shepherd"", ""target"": ""sheep"", ""place"": ""pasture"", ""result"": ""wool""}"                core/80-activities.txt:294    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
hire    trade_act    hire    hire    "{""employer"": ""merchant"", ""wage"": ""coin""}"                core/80-activities.txt:467    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
hunt    wild_act    hunt    hunt    "{""place"": ""forest"", ""agent"": ""hunter""}"    Hunt    Hunt        core/80-activities.txt:343    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
idle    daily_act    none    idle    {}                core/80-activities.txt:923    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
insult    conflict_act    wrong    insult    "{""victim"": ""rival""}"    Insult    Insult        core/80-activities.txt:813    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
invite    social_act    tell    invite    "{""hearer"": ""guest"", ""topic"": ""feast_day""}"                core/80-activities.txt:677    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
joke    social_act    tell    joke    "{""hearer"": ""friend"", ""place"": ""tavern""}"                core/80-activities.txt:649    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
judge_case    order_act    guard    judge cases    "{""agent"": ""judge"", ""theme"": ""town_hall""}"                core/80-activities.txt:569    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
keep_bees    land_act    herd    keep bees (kept)    "{""agent"": ""beekeeper"", ""target"": ""bee"", ""result"": ""honey""}"                core/80-activities.txt:334    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
keep_guard    order_act    guard    keep guard (kept)    "{""agent"": ""guard"", ""instrument"": ""spear"", ""theme"": ""gate""}"                core/80-activities.txt:550    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
kill    conflict_act    fight    kill    "{""instrument"": ""spear""}"    Kill    Kill        core/80-activities.txt:808    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
lay_curse    faith_act    pray    lay curses (laid)    "{""agent"": ""witch""}"                core/80-activities.txt:599    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
learn    learn_act    learn    learn    "{""learner"": ""apprentice"", ""theme"": ""craft_skill""}"    Learn    Learn        core/80-activities.txt:929    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
leave    travel_act    travel    leave (left)    "{""to"": ""road""}"    Leave    Leave    Leave    core/80-activities.txt:865    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
lend    trade_act    give    lend (lent)    "{""giver"": ""moneylender"", ""theme"": ""coin""}"    Lend    Lend    Lend    core/80-activities.txt:449    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
levy_tax    order_act    trade    levy tax    "{""buyer"": ""tax_collector""}"                core/80-activities.txt:580    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
lie    social_act    tell    lie    "{""topic"": ""falsehood""}"    Lie    Lie        core/80-activities.txt:740    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
make_barrels    craft_act    make    make barrels (made)    "{""agent"": ""cooper"", ""material"": ""timber"", ""instrument"": ""saw"", ""result"": ""barrel""}"                core/80-activities.txt:187    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
make_candles    craft_act    make    make candles (made)    "{""agent"": ""chandler"", ""material"": ""wax"", ""result"": ""candle""}"                core/80-activities.txt:203    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
make_pots    craft_act    make    make pots (made)    "{""agent"": ""potter"", ""material"": ""clay"", ""place"": ""pottery"", ""result"": ""pot""}"                core/80-activities.txt:171    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
make_shoes    craft_act    make    make shoes (made)    "{""agent"": ""cobbler"", ""material"": ""leather"", ""instrument"": ""awl"", ""result"": ""shoes""}"                core/80-activities.txt:179    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
make_wheels    craft_act    make    make wheels (made)    "{""agent"": ""wheelwright"", ""material"": ""timber"", ""instrument"": ""hammer"", ""result"": ""wheel""}"                core/80-activities.txt:195    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
marry    social_act    marry    marry    "{""officiant"": ""priest"", ""place"": ""chapel""}"                core/80-activities.txt:729    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
milk_cow    land_act    gather    milk cows    "{""agent"": ""farmer"", ""place"": ""barn"", ""target"": ""cow"", ""instrument"": ""bucket"", ""result"": ""milk""}"                core/80-activities.txt:302    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
mill_grain    craft_act    make    mill grain    "{""agent"": ""miller"", ""material"": ""wheat"", ""instrument"": ""millstone"", ""place"": ""mill"", ""result"": ""flour""}"                core/80-activities.txt:148    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
mourn    care_act    celebrate    mourn    "{""place"": ""graveyard""}"                core/80-activities.txt:543    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
owe    trade_act    give    owe    "{""theme"": ""coin""}"    Owe    Owe        core/80-activities.txt:462    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
patrol    order_act    guard    patrol [double]    "{""agent"": ""watchman"", ""instrument"": ""lantern""}"                core/80-activities.txt:557    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
pay    trade_act    give    pay (paid)    "{""theme"": ""coin""}"    Pay    Pay        core/80-activities.txt:444    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
plant_seed    land_act    farm    plant seeds    "{""instrument"": ""spade"", ""agent"": ""gardener"", ""place"": ""garden""}"                core/80-activities.txt:248    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
play    social_act    perform    play    "{""instrument"": ""flute""}"                core/80-activities.txt:712    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
plough_field    land_act    farm    plough fields    "{""agent"": ""farmer"", ""instrument"": ""plough"", ""place"": ""fields""}"                core/80-activities.txt:233    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
pray    faith_act    pray    pray    "{""agent"": ""priest"", ""place"": ""chapel"", ""theme"": ""god""}"                core/80-activities.txt:587    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
promise    social_act    tell    promise    "{""topic"": ""promise_idea""}"    Promise    Promise        core/80-activities.txt:667    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
punish    order_act    guard    punish    "{""agent"": ""reeve""}"                core/80-activities.txt:575    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
read    learn_act    learn    read (read)    "{""instrument"": ""book""}"    ReadSkill            core/80-activities.txt:941    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
reap    land_act    farm    reap    "{""agent"": ""farmer"", ""instrument"": ""scythe"", ""place"": ""fields"", ""result"": ""wheat""}"                core/80-activities.txt:278    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
remember    learn_act    learn    remember    "{""theme"": ""story""}"    Remember    Remember        core/80-activities.txt:954    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
repair    craft_act    repair    repair    "{""agent"": ""carpenter"", ""instrument"": ""hammer""}"                core/80-activities.txt:94    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
rest    daily_act    rest    rest    "{""instrument"": ""chair""}"    Rest            core/80-activities.txt:896    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
return    travel_act    travel    return    "{""to"": ""houses""}"                core/80-activities.txt:870    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
ride    travel_act    travel    ride (rode, ridden)    "{""traveller"": ""knight"", ""by"": ""horse""}"                core/80-activities.txt:835    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
rob    conflict_act    steal    rob [double]    "{""thief"": ""bandit""}"                core/80-activities.txt:793    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
run_inn    trade_act    run    run an inn (ran, run) [double]    "{""agent"": ""innkeeper"", ""place"": ""inn""}"                core/80-activities.txt:496    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
sail    travel_act    travel    sail    "{""traveller"": ""sailor"", ""by"": ""ship"", ""to"": ""sea""}"                core/80-activities.txt:841    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
sell    trade_act    trade    sell (sold)    "{""seller"": ""shopkeeper"", ""place"": ""shop""}"    Sell    Sell    Sell    core/80-activities.txt:427    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
serve_drinks    trade_act    give    serve drinks    "{""giver"": ""barmaid"", ""receiver"": ""guest"", ""theme"": ""beer""}"                core/80-activities.txt:502    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
set_trap    wild_act    hunt    set traps (set) [double]    "{""agent"": ""trapper"", ""instrument"": ""trap"", ""target"": ""rabbit"", ""result"": ""pelt""}"                core/80-activities.txt:355    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
sew    craft_act    make    sew (sewed, sewn)    "{""agent"": ""tailor"", ""material"": ""cloth"", ""instrument"": ""needle"", ""result"": ""cloak""}"                core/80-activities.txt:116    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
shear    land_act    gather    shear (sheared, shorn)    "{""place"": ""pasture"", ""agent"": ""shepherd"", ""target"": ""sheep"", ""instrument"": ""shears"", ""result"": ""wool""}"                core/80-activities.txt:311    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
sing    social_act    perform    sing (sang, sung)    "{""performer"": ""bard"", ""instrument"": ""lute""}"                core/80-activities.txt:706    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
slaughter    land_act    make    slaughter    "{""agent"": ""butcher"", ""instrument"": ""knife"", ""result"": ""meat""}"                core/80-activities.txt:327    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
sleep    daily_act    rest    sleep (slept)    "{""instrument"": ""bed"", ""place"": ""houses""}"    Sleep    Sleep    Sleep    core/80-activities.txt:882    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
smelt    craft_act    make    smelt    "{""agent"": ""blacksmith"", ""material"": ""iron"", ""instrument"": ""bellows"", ""place"": ""smithy"", ""result"": ""steel""}"                core/80-activities.txt:69    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
smuggle    trade_act    deliver    smuggle    "{""carrier"": ""smuggler"", ""theme"": ""wine"", ""place"": ""border""}"                core/80-activities.txt:509    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
sow    land_act    farm    sow (sowed, sown)    "{""instrument"": ""rake"", ""agent"": ""farmer"", ""material"": ""crop.wheat"", ""place"": ""fields""}"                core/80-activities.txt:240    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
spin    craft_act    make    spin (spun) [double]    "{""agent"": ""weaver"", ""material"": ""wool"", ""instrument"": ""spindle"", ""result"": ""thread""}"                core/80-activities.txt:108    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
steal    conflict_act    steal    steal (stole, stolen)    "{""theme"": ""purse""}"    Steal    Steal        core/80-activities.txt:788    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
talk    social_act    tell    talk    "{""topic"": ""news"", ""place"": ""tavern""}"    Talk | SpeakSkill    Talk    Talk    core/80-activities.txt:624    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
tan    craft_act    make    tan [double]    "{""agent"": ""tanner"", ""material"": ""hide"", ""place"": ""tannery"", ""result"": ""leather""}"                core/80-activities.txt:124    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
teach    learn_act    teach    teach (taught)    "{""teacher"": ""teacher""}"                core/80-activities.txt:935    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
tell    social_act    tell    tell (told)    "{""hearer"": ""friend"", ""topic"": ""news""}"    Tell    Tell        core/80-activities.txt:637    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
tell_story    social_act    tell    tell stories (told)    "{""speaker"": ""bard"", ""topic"": ""story"", ""place"": ""inn""}"                core/80-activities.txt:717    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
tend    care_act    heal    tend    "{""healer"": ""healer"", ""instrument"": ""bandage""}"                core/80-activities.txt:524    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
thank    social_act    tell    thank    "{""hearer"": ""host""}"                core/80-activities.txt:672    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
thatch    craft_act    build    thatch roofs    "{""agent"": ""thatcher"", ""material"": ""straw"", ""instrument"": ""ladder""}"                core/80-activities.txt:224    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
threaten    conflict_act    wrong    threaten    "{""victim"": ""enemy""}"                core/80-activities.txt:783    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
thresh    land_act    farm    thresh    "{""agent"": ""farmer"", ""instrument"": ""flail"", ""place"": ""barn"", ""result"": ""wheat""}"                core/80-activities.txt:286    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
track    wild_act    hunt    track    "{""agent"": ""hunter"", ""instrument"": ""hound""}"                core/80-activities.txt:349    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
travel    travel_act    travel    travel [double]    "{""traveller"": ""traveller"", ""to"": ""great_road""}"                core/80-activities.txt:848    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
trespass    conflict_act    travel    trespass    "{""to"": ""fields""}"    Trespass    Trespass        core/80-activities.txt:823    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
visit    social_act    travel    visit    "{""to"": ""houses""}"                core/80-activities.txt:683    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
wake    daily_act    rest    wake (woke, woken)    "{""instrument"": ""bed"", ""place"": ""houses""}"                core/80-activities.txt:889    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
walk    travel_act    travel    walk    "{""to"": ""road""}"                core/80-activities.txt:830    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
wash    daily_act    see_to    wash    "{""instrument"": ""bucket"", ""place"": ""riverbank""}"    Wash    Wash        core/80-activities.txt:901    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
water_plants    land_act    farm    water plants    "{""agent"": ""gardener"", ""instrument"": ""bucket"", ""place"": ""garden""}"                core/80-activities.txt:255    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
weave    craft_act    make    weave (wove, woven)    "{""agent"": ""weaver"", ""material"": ""wool"", ""instrument"": ""loom"", ""result"": ""cloth""}"                core/80-activities.txt:100    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
weave_baskets    craft_act    make    weave baskets (wove, woven)    "{""agent"": ""basketmaker"", ""material"": ""reed"", ""result"": ""basket""}"                core/80-activities.txt:210    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
wed    faith_act    marry    wed [double]    "{""officiant"": ""priest"", ""place"": ""chapel""}"                core/80-activities.txt:610    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
weed    land_act    farm    weed    "{""agent"": ""gardener"", ""instrument"": ""hoe"", ""place"": ""garden""}"                core/80-activities.txt:262    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
work    daily_act    hire    work    "{""worker"": ""labourer"", ""wage"": ""coin""}"    Labour | Work    Labour    Labour    core/80-activities.txt:917    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
work_for    trade_act    hire    work for    "{""worker"": ""servant"", ""wage"": ""coin""}"                core/80-activities.txt:473    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    
write    learn_act    write    write (wrote, written)    "{""agent"": ""scribe"", ""instrument"": ""scroll"", ""result"": ""letter""}"                core/80-activities.txt:947    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    UNVERIFIED    

~~~~~~
<!-- END bindings_review.tsv -->

### blind.csv

<!-- BEGIN blind.csv 205 lf e6e409f72edcd689aa5ba3a75aff1d83904d5de3045118dc5ce28845e30108c6 -->
~~~~~~csv
pair_id,judge_id,actor_id,scenario_id,build,language,arm_order,guess_human_arm,confidence_0_100,goal_npc_0_1,goal_human_0_1,coherence_npc_1_5,coherence_human_1_5,reason_code,excluded_by_preregistered_rule

~~~~~~
<!-- END blind.csv -->

### cases.json

<!-- BEGIN cases.json 15234 lf 91eb616789eb33cf764cf6e81e2b327e628329b79d393c502a0fff8a7b4a489c -->
~~~~~~json
[
  {
    "id": "S01",
    "input": "He took it.",
    "setup": "A=Bran, X=Bread. No evidence of violation.",
    "expect": {
      "meaning": "Take(A,X)",
      "material": 0,
      "new_duties": 0,
      "accusation": false
    }
  },
  {
    "id": "S02",
    "input": "He stole it.",
    "setup": "A=Bran, X=Bread. Unverified speaker.",
    "expect": {
      "meaning": "Steal(A,X)",
      "material": 0,
      "new_duties": 0,
      "accusation": true,
      "verified_theft": false
    }
  },
  {
    "id": "S03",
    "input": "He took it, but he didn't steal it.",
    "setup": "A=Bran, X=Bread.",
    "expect": {
      "meaning": "Contrast(Take(A,X),Not(Steal(A,X)))",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "X13",
    "input": "I didn't say he stole it.",
    "setup": "P=player. A,X unresolved.",
    "expect": {
      "meaning": "Not(Says(P,Steal(A,X)))",
      "material": 0,
      "new_duties": 0,
      "verified_theft": false
    }
  },
  {
    "id": "X14",
    "input": "I said he didn't steal it.",
    "setup": "P=player. A,X unresolved.",
    "expect": {
      "meaning": "Says(P,Not(Steal(A,X)))",
      "material": 0,
      "new_duties": 0,
      "verified_theft": false
    }
  },
  {
    "id": "S06",
    "input": "Did he steal it?",
    "setup": "A and X grounded. No independent evidence.",
    "expect": {
      "meaning": "AskIf(Steal(A,X))",
      "material": 0,
      "new_duties": 0,
      "verified_theft": false
    }
  },
  {
    "id": "S07",
    "input": "He tried to steal it.",
    "setup": "No independent evidence.",
    "expect": {
      "meaning": "Try(Steal(A,X))",
      "material": 0,
      "new_duties": 0,
      "verified_theft": false
    }
  },
  {
    "id": "S08",
    "input": "She thinks he stole it.",
    "setup": "B=Wina, A=Bran, X=Bread.",
    "expect": {
      "meaning": "Believes(B,Steal(A,X))",
      "material": 0,
      "new_duties": 0,
      "verified_theft": false
    }
  },
  {
    "id": "S09",
    "input": "I took a walk.",
    "setup": "",
    "expect": {
      "meaning": "Walk(P)",
      "material": 0,
      "new_duties": 0,
      "inventory_change": false
    }
  },
  {
    "id": "S10",
    "input": "He took the bread by mistake.",
    "setup": "A=Bran. No independent evidence.",
    "expect": {
      "meaning": "Take(A,Bread,Accidental)",
      "material": 0,
      "new_duties": 0,
      "verified_theft": false
    }
  },
  {
    "id": "S11",
    "input": "The bread was stolen.",
    "setup": "Source not specified.",
    "expect": {
      "meaning": "Steal(UnknownActor,Bread)",
      "material": 0,
      "new_duties": 0,
      "verified_theft": false
    }
  },
  {
    "id": "S12",
    "input": "He robbed Ada of her purse.",
    "setup": "A=Bran. Allegation.",
    "expect": {
      "meaning": "Rob(A,Ada,Purse)",
      "material": 0,
      "new_duties": 0,
      "victim": "Ada",
      "theme": "Purse"
    }
  },
  {
    "id": "B01",
    "input": "I borrowed the saw from Ada.",
    "setup": "Reported past loan.",
    "expect": {
      "meaning": "Loan(Ada,P,Saw)",
      "material": 0,
      "new_duties": 0,
      "owner_change": false
    }
  },
  {
    "id": "B02",
    "input": "Ada lent me the saw.",
    "setup": "Reported past loan.",
    "expect": {
      "meaning": "Loan(Ada,P,Saw)",
      "material": 0,
      "new_duties": 0,
      "owner_change": false
    }
  },
  {
    "id": "B03",
    "input": "I offered Ada the saw.",
    "setup": "No acceptance.",
    "expect": {
      "meaning": "Offer(P,Ada,Saw)",
      "material": 0,
      "new_duties": 0,
      "completed_transfer": false
    }
  },
  {
    "id": "B04",
    "input": "I bought the bread from Ada.",
    "setup": "Reported past purchase.",
    "expect": {
      "meaning": "Exchange(P,Ada,Bread)",
      "material": 0,
      "new_duties": 0,
      "buyer": "P",
      "seller": "Ada"
    }
  },
  {
    "id": "B05",
    "input": "Ada sold me the bread.",
    "setup": "Reported past purchase.",
    "expect": {
      "meaning": "Exchange(P,Ada,Bread)",
      "material": 0,
      "new_duties": 0,
      "buyer": "P",
      "seller": "Ada"
    }
  },
  {
    "id": "B06",
    "input": "I owe Ada three coins.",
    "setup": "Reported state.",
    "expect": {
      "meaning": "Owe(P,Ada,3coin)",
      "material": 0,
      "new_duties": 0,
      "completed_payment": false
    }
  },
  {
    "id": "B07",
    "input": "I will buy flour for three coins.",
    "setup": "No offer or assent.",
    "expect": {
      "meaning": "Future(Buy(P,Flour,Price=3coin))",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "B08",
    "input": "I will buy flour for the smith.",
    "setup": "No offer or assent.",
    "expect": {
      "meaning": "Future(Buy(P,Flour,Beneficiary=Smith))",
      "material": 0,
      "new_duties": 0,
      "price_specified": false
    }
  },
  {
    "id": "B09",
    "input": "Did you buy it from me?",
    "setup": "X=Bread. No evidence.",
    "expect": {
      "meaning": "AskIf(Past(Buy(N,X,Source=P)))",
      "material": 0,
      "new_duties": 0,
      "present_bid": false
    }
  },
  {
    "id": "B10",
    "input": "Do you want me to buy bread?",
    "setup": "",
    "expect": {
      "meaning": "AskIf(Wants(N,Buy(P,Bread)))",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "B11",
    "input": "Do you want to buy something?",
    "setup": "Previous topic bread. N=Wina.",
    "expect": {
      "meaning": "AskIf(Wants(N,Buy(N,Indefinite)))",
      "material": 0,
      "new_duties": 0,
      "inherited_bread": false
    }
  },
  {
    "id": "C01",
    "input": "I fought against a wolf.",
    "setup": "",
    "expect": {
      "meaning": "Fight(P,Opponent=Wolf)",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "C02",
    "input": "I attacked a wolf.",
    "setup": "",
    "expect": {
      "meaning": "Attack(P,Target=Wolf)",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "C03",
    "input": "I fought with John.",
    "setup": "No disambiguating evidence.",
    "expect": {
      "meaning": "Ambiguous(FightOpponent,FightAlly)",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "C04",
    "input": "I fought alongside John.",
    "setup": "",
    "expect": {
      "meaning": "Fight(P,Side=John)",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "C05",
    "input": "I fought with a sword.",
    "setup": "",
    "expect": {
      "meaning": "Fight(P,Instrument=Sword)",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "C06",
    "input": "I heard him, but I did not see him.",
    "setup": "A=Bran.",
    "expect": {
      "meaning": "Contrast(Hear(P,A),Not(See(P,A)))",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "C07",
    "input": "I found it by accident.",
    "setup": "No prior search.",
    "expect": {
      "meaning": "Find(P,X,Accidental)",
      "material": 0,
      "new_duties": 0,
      "search_inferred": false
    }
  },
  {
    "id": "C08",
    "input": "I believe he left.",
    "setup": "No other evidence.",
    "expect": {
      "meaning": "Believes(P,Leave(A))",
      "material": 0,
      "new_duties": 0,
      "knowledge_inferred": false
    }
  },
  {
    "id": "C09",
    "input": "John said, \"Give me the bread.\"",
    "setup": "",
    "expect": {
      "meaning": "Says(John,Quoted(Request(Give(Listener,John,Bread))))",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "W01",
    "input": "My name is Ada and I am 30.",
    "setup": "Ada is a new name.",
    "expect": {
      "meaning": "And(Name(P,Ada),Age(P,30y))",
      "material": 0,
      "new_duties": 0,
      "moves_covered": 2
    }
  },
  {
    "id": "W02",
    "input": "What do you do?",
    "setup": "Introductions, N=Wina, no current activity focus.",
    "expect": {
      "meaning": "AskOccupation(N)",
      "material": 0,
      "new_duties": 0,
      "occupation": "Shopkeeper"
    }
  },
  {
    "id": "W10a",
    "input": "Do you sell anything?",
    "setup": "No quote.",
    "expect": {
      "meaning": "AskIf(Sell(N,Indefinite))",
      "material": 0,
      "new_duties": 0,
      "binding_offer": false
    }
  },
  {
    "id": "W10b",
    "input": "Some flour.",
    "setup": "NPC just asked what player offers.",
    "expect": {
      "meaning": "Specify(Flour)",
      "material": 0,
      "new_duties": 0,
      "bound_role": "Theme"
    }
  },
  {
    "id": "W10c",
    "input": "Five bags.",
    "setup": "NPC asks how much flour. No conversion known.",
    "expect": {
      "meaning": "Quantity(5,Bag)",
      "material": 0,
      "new_duties": 0,
      "theme": "Flour",
      "invented_conversion": false
    }
  },
  {
    "id": "W10d",
    "input": "Five bags.",
    "setup": "No pending question or referent.",
    "expect": {
      "meaning": "Unresolved(5,Bag)",
      "material": 0,
      "new_duties": 0,
      "binding_offer": false
    }
  },
  {
    "id": "W12",
    "input": "What if I sold you flour?",
    "setup": "",
    "expect": {
      "meaning": "AskConsequence(Hypothetical(Sell(P,N,Flour)))",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "W17",
    "input": "What about that?",
    "setup": "P to Wina about bread, P privately to smith about apples, then P to Wina. Assert actual recipients first.",
    "expect": {
      "meaning": "Resume(Bread)",
      "material": 0,
      "new_duties": 0,
      "private_leak": false
    }
  },
  {
    "id": "W18a",
    "input": "Do you have any bread?",
    "setup": "Defined fixture: deep sleep, no wake event.",
    "expect": {
      "meaning": "DeepSleep",
      "material": 0,
      "new_duties": 0,
      "commercial_reply": false
    }
  },
  {
    "id": "W18b",
    "input": "Do you have any bread?",
    "setup": "Defined fixture: wake and refuse.",
    "expect": {
      "meaning": "AwakenedRefusal",
      "material": 0,
      "new_duties": 0,
      "commercial_reply": false
    }
  },
  {
    "id": "X12",
    "input": "Where is the shop near the inn?",
    "setup": "Two shops, only one near the inn.",
    "expect": {
      "meaning": "AskLocation(Shop(Near(Inn)))",
      "material": 0,
      "new_duties": 0,
      "unique_shop": true
    }
  },
  {
    "id": "X15",
    "input": "If I bought it, would you deliver it?",
    "setup": "Unknown referent. Keep both X linked.",
    "expect": {
      "meaning": "AskIf(If(Buy(P,X),Deliver(N,X)))",
      "material": 0,
      "new_duties": 0,
      "shared_reference": true
    }
  },
  {
    "id": "M01",
    "input": "What do I need to bake bread?",
    "setup": "Current Recipe.Bake.",
    "expect": {
      "meaning": "Needs(P,Bake(Bread))",
      "material": 0,
      "new_duties": 0,
      "flour": 1,
      "wood": 1,
      "oven": true
    }
  },
  {
    "id": "M02",
    "input": "What would happen if I bought it?",
    "setup": "Valid quote, no assent.",
    "expect": {
      "meaning": "AskConsequence(Hypothetical(Buy(P,X)))",
      "material": 0,
      "new_duties": 0,
      "inventory_change": false
    }
  },
  {
    "id": "M03",
    "input": "[accept personal sale]",
    "setup": "Engine fixture, agreed 1 loaf for 3 coins, enough stock/funds, valid receipt and authorization.",
    "expect": {
      "meaning": "AcceptedSale",
      "material": 1,
      "new_duties": 0,
      "recipient_account": "Person",
      "buyer_coins_delta": -3,
      "goods_delta": 1
    }
  },
  {
    "id": "M04",
    "input": "[accept workplace sale]",
    "setup": "Engine fixture, agreed 1 loaf for 3 coins held by workplace, eligible seller.",
    "expect": {
      "meaning": "AcceptedSale",
      "material": 1,
      "new_duties": 0,
      "recipient_account": "Place",
      "buyer_coins_delta": -3,
      "goods_delta": 1
    }
  },
  {
    "id": "M05",
    "input": "[retry M04]",
    "setup": "Repeat same action ID after save/load.",
    "expect": {
      "meaning": "Duplicate",
      "material": 0,
      "new_duties": 0,
      "buyer_coins_delta": 0,
      "goods_delta": 0
    }
  },
  {
    "id": "M06",
    "input": "[lend saw]",
    "setup": "Authorized engine loan, not a quoted sentence.",
    "expect": {
      "meaning": "LoanApplied",
      "material": 1,
      "new_duties": 0,
      "owner_change": false,
      "holder_change": true
    }
  },
  {
    "id": "M07",
    "input": "[sell borrowed saw]",
    "setup": "Borrower tries to sell lot owned by lender.",
    "expect": {
      "meaning": "Rejected",
      "material": 0,
      "new_duties": 0,
      "reason": "NotYours"
    }
  },
  {
    "id": "M08",
    "input": "[accept gift then leave reach]",
    "setup": "Meat gift queued, authoritative transfer rejects due to distance.",
    "expect": {
      "meaning": "RejectedAfterQueue",
      "material": 0,
      "new_duties": 0,
      "applied": false
    }
  },
  {
    "id": "M09",
    "input": "[unconfirmed inference]",
    "setup": "Witness only saw an item move, permission and intent unknown.",
    "expect": {
      "meaning": "Unresolved",
      "material": 0,
      "new_duties": 0,
      "verified_theft": false
    }
  },
  {
    "id": "M10",
    "input": "[deep disagreement]",
    "setup": "Witnesses disagree about authorization. Preserve both claims.",
    "expect": {
      "meaning": "Disputed",
      "material": 0,
      "new_duties": 0,
      "verified_theft": false
    }
  },
  {
    "id": "C10",
    "input": "I fought in the forest.",
    "setup": "Forest is a location.",
    "expect": {
      "meaning": "Fight(P,Place=Forest)",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "C11",
    "input": "I fought in the war.",
    "setup": "War is a known historical conflict.",
    "expect": {
      "meaning": "Fight(P,Conflict=War)",
      "material": 0,
      "new_duties": 0
    }
  },
  {
    "id": "C12",
    "input": "I fought with a sword against a wolf in the forest.",
    "setup": "One episode.",
    "expect": {
      "meaning": "Fight(P,Opponent=Wolf,Instrument=Sword,Place=Forest)",
      "material": 0,
      "new_duties": 0,
      "episodes": 1
    }
  },
  {
    "id": "B12",
    "input": "No, im asking if you want to buy.",
    "setup": "After B11 the NPC mistakenly asked whether P wants to buy. Repair the prior interpretation.",
    "expect": {
      "meaning": "Repair(AskIf(Wants(N,Buy(N,Indefinite))))",
      "material": 0,
      "new_duties": 0,
      "buyer": "N",
      "binding_offer": false
    }
  },
  {
    "id": "B13",
    "input": "Do you want to buy something?",
    "setup": "N has no goods for sale. No other facts about willingness.",
    "expect": {
      "meaning": "AskIf(Wants(N,Buy(N,Indefinite)))",
      "material": 0,
      "new_duties": 0,
      "buyer": "N",
      "derived_from_sale_stock": false
    }
  },
  {
    "id": "W12b",
    "input": "Can you bake six loaves before noon?",
    "setup": "10:31 today. One free oven, no stock or work in progress, resources for two 45-minute batches of three. No alternative production. Ability question.",
    "expect": {
      "meaning": "AskAbility(N,Bake(6,Loaf),BeforeNoon)",
      "material": 0,
      "new_duties": 0,
      "feasible": false,
      "reservations": 0
    }
  }
]
~~~~~~
<!-- END cases.json -->

### catalog.json

<!-- BEGIN catalog.json 116016 lf 58bf27edc60e213c5028663b8a54bfcc9fa3d4212812a58de22ae24484cf5df2 -->
~~~~~~json
{
  "schema": 1,
  "scope": "core + demo, explicit frames, direct legend event mappings, selected enums",
  "activities": {
    "forge": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 60,
      "defaults": {
        "agent": "blacksmith",
        "material": "iron",
        "instrument": "anvil",
        "place": "smithy",
        "result": "sword"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "forge"
      ],
      "views": []
    },
    "smelt": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 69,
      "defaults": {
        "agent": "blacksmith",
        "material": "iron",
        "instrument": "bellows",
        "place": "smithy",
        "result": "steel"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "smelt"
      ],
      "views": []
    },
    "carve": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 78,
      "defaults": {
        "agent": "carpenter",
        "material": "wood",
        "instrument": "chisel",
        "result": "bowl"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "carve"
      ],
      "views": []
    },
    "build": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 86,
      "defaults": {
        "agent": "carpenter",
        "material": "timber",
        "instrument": "hammer",
        "result": "houses"
      },
      "legend": [
        "Build"
      ],
      "events": [
        "Build"
      ],
      "parent": "craft_act",
      "frame": "build",
      "verbs": [
        "build (built)"
      ],
      "views": [
        "Build"
      ]
    },
    "repair": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 94,
      "defaults": {
        "agent": "carpenter",
        "instrument": "hammer"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "repair",
      "verbs": [
        "repair"
      ],
      "views": []
    },
    "weave": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 100,
      "defaults": {
        "agent": "weaver",
        "material": "wool",
        "instrument": "loom",
        "result": "cloth"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "weave (wove, woven)"
      ],
      "views": []
    },
    "spin": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 108,
      "defaults": {
        "agent": "weaver",
        "material": "wool",
        "instrument": "spindle",
        "result": "thread"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "spin (spun) [double]"
      ],
      "views": []
    },
    "sew": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 116,
      "defaults": {
        "agent": "tailor",
        "material": "cloth",
        "instrument": "needle",
        "result": "cloak"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "sew (sewed, sewn)"
      ],
      "views": []
    },
    "tan": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 124,
      "defaults": {
        "agent": "tanner",
        "material": "hide",
        "place": "tannery",
        "result": "leather"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "tan [double]"
      ],
      "views": []
    },
    "brew": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 132,
      "defaults": {
        "agent": "brewer",
        "material": "barley",
        "place": "brewery",
        "result": "beer"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "brew"
      ],
      "views": []
    },
    "bake": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 140,
      "defaults": {
        "agent": "baker",
        "material": "flour",
        "place": "bakery",
        "result": "bread"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "bake"
      ],
      "views": []
    },
    "mill_grain": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 148,
      "defaults": {
        "agent": "miller",
        "material": "wheat",
        "instrument": "millstone",
        "place": "mill",
        "result": "flour"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "mill grain"
      ],
      "views": []
    },
    "craft_act.cook": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 157,
      "defaults": {
        "agent": "cook",
        "instrument": "pot",
        "result": "stew"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "cook"
      ],
      "views": []
    },
    "craft_act.dye": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 164,
      "defaults": {
        "agent": "weaver",
        "material": "dye",
        "result": "cloth"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "dye"
      ],
      "views": []
    },
    "make_pots": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 171,
      "defaults": {
        "agent": "potter",
        "material": "clay",
        "place": "pottery",
        "result": "pot"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "make pots (made)"
      ],
      "views": []
    },
    "make_shoes": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 179,
      "defaults": {
        "agent": "cobbler",
        "material": "leather",
        "instrument": "awl",
        "result": "shoes"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "make shoes (made)"
      ],
      "views": []
    },
    "make_barrels": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 187,
      "defaults": {
        "agent": "cooper",
        "material": "timber",
        "instrument": "saw",
        "result": "barrel"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "make barrels (made)"
      ],
      "views": []
    },
    "make_wheels": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 195,
      "defaults": {
        "agent": "wheelwright",
        "material": "timber",
        "instrument": "hammer",
        "result": "wheel"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "make wheels (made)"
      ],
      "views": []
    },
    "make_candles": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 203,
      "defaults": {
        "agent": "chandler",
        "material": "wax",
        "result": "candle"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "make candles (made)"
      ],
      "views": []
    },
    "weave_baskets": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 210,
      "defaults": {
        "agent": "basketmaker",
        "material": "reed",
        "result": "basket"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "weave baskets (wove, woven)"
      ],
      "views": []
    },
    "burn_charcoal": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 217,
      "defaults": {
        "agent": "charcoal_burner",
        "material": "firewood",
        "result": "charcoal"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "burn charcoal (burnt)"
      ],
      "views": []
    },
    "thatch": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 224,
      "defaults": {
        "agent": "thatcher",
        "material": "straw",
        "instrument": "ladder"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "build",
      "verbs": [
        "thatch roofs"
      ],
      "views": []
    },
    "plough_field": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 233,
      "defaults": {
        "agent": "farmer",
        "instrument": "plough",
        "place": "fields"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "farm",
      "verbs": [
        "plough fields"
      ],
      "views": []
    },
    "sow": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 240,
      "defaults": {
        "instrument": "rake",
        "agent": "farmer",
        "material": "crop.wheat",
        "place": "fields"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "farm",
      "verbs": [
        "sow (sowed, sown)"
      ],
      "views": []
    },
    "plant_seed": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 248,
      "defaults": {
        "instrument": "spade",
        "agent": "gardener",
        "place": "garden"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "farm",
      "verbs": [
        "plant seeds"
      ],
      "views": []
    },
    "water_plants": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 255,
      "defaults": {
        "agent": "gardener",
        "instrument": "bucket",
        "place": "garden"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "farm",
      "verbs": [
        "water plants"
      ],
      "views": []
    },
    "weed": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 262,
      "defaults": {
        "agent": "gardener",
        "instrument": "hoe",
        "place": "garden"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "farm",
      "verbs": [
        "weed"
      ],
      "views": []
    },
    "harvest": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 269,
      "defaults": {
        "agent": "farmer",
        "instrument": "sickle",
        "place": "fields",
        "result": "wheat"
      },
      "legend": [
        "Harvest"
      ],
      "events": [],
      "parent": "land_act",
      "frame": "farm",
      "verbs": [
        "harvest"
      ],
      "views": []
    },
    "reap": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 278,
      "defaults": {
        "agent": "farmer",
        "instrument": "scythe",
        "place": "fields",
        "result": "wheat"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "farm",
      "verbs": [
        "reap"
      ],
      "views": []
    },
    "thresh": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 286,
      "defaults": {
        "agent": "farmer",
        "instrument": "flail",
        "place": "barn",
        "result": "wheat"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "farm",
      "verbs": [
        "thresh"
      ],
      "views": []
    },
    "herd": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 294,
      "defaults": {
        "agent": "shepherd",
        "target": "sheep",
        "place": "pasture",
        "result": "wool"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "herd",
      "verbs": [
        "herd"
      ],
      "views": []
    },
    "milk_cow": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 302,
      "defaults": {
        "agent": "farmer",
        "place": "barn",
        "target": "cow",
        "instrument": "bucket",
        "result": "milk"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "gather",
      "verbs": [
        "milk cows"
      ],
      "views": []
    },
    "shear": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 311,
      "defaults": {
        "place": "pasture",
        "agent": "shepherd",
        "target": "sheep",
        "instrument": "shears",
        "result": "wool"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "gather",
      "verbs": [
        "shear (sheared, shorn)"
      ],
      "views": []
    },
    "feed_animals": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 320,
      "defaults": {
        "giver": "farmer",
        "receiver": "pig",
        "theme": "grain"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "give",
      "verbs": [
        "feed animals (fed)"
      ],
      "views": []
    },
    "slaughter": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 327,
      "defaults": {
        "agent": "butcher",
        "instrument": "knife",
        "result": "meat"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "make",
      "verbs": [
        "slaughter"
      ],
      "views": []
    },
    "keep_bees": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 334,
      "defaults": {
        "agent": "beekeeper",
        "target": "bee",
        "result": "honey"
      },
      "legend": [],
      "events": [],
      "parent": "land_act",
      "frame": "herd",
      "verbs": [
        "keep bees (kept)"
      ],
      "views": []
    },
    "hunt": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 343,
      "defaults": {
        "place": "forest",
        "agent": "hunter"
      },
      "legend": [
        "Hunt"
      ],
      "events": [
        "Hunt"
      ],
      "parent": "wild_act",
      "frame": "hunt",
      "verbs": [
        "hunt"
      ],
      "views": []
    },
    "track": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 349,
      "defaults": {
        "agent": "hunter",
        "instrument": "hound"
      },
      "legend": [],
      "events": [],
      "parent": "wild_act",
      "frame": "hunt",
      "verbs": [
        "track"
      ],
      "views": []
    },
    "set_trap": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 355,
      "defaults": {
        "agent": "trapper",
        "instrument": "trap",
        "target": "rabbit",
        "result": "pelt"
      },
      "legend": [],
      "events": [],
      "parent": "wild_act",
      "frame": "hunt",
      "verbs": [
        "set traps (set) [double]"
      ],
      "views": []
    },
    "go_fishing": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 363,
      "defaults": {
        "agent": "fisher",
        "instrument": "fishing_rod",
        "place": "river"
      },
      "legend": [],
      "events": [],
      "parent": "wild_act",
      "frame": "fish",
      "verbs": [
        "go fishing (went, gone)"
      ],
      "views": []
    },
    "forage": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 370,
      "defaults": {
        "instrument": "knife",
        "agent": "forager",
        "place": "forest",
        "result": "mushroom"
      },
      "legend": [],
      "events": [],
      "parent": "wild_act",
      "frame": "gather",
      "verbs": [
        "forage"
      ],
      "views": []
    },
    "chop_wood": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 378,
      "defaults": {
        "agent": "woodcutter",
        "instrument": "axe",
        "place": "forest",
        "result": "firewood"
      },
      "legend": [],
      "events": [],
      "parent": "wild_act",
      "frame": "cut",
      "verbs": [
        "chop wood [double]"
      ],
      "views": []
    },
    "gather_herbs": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 386,
      "defaults": {
        "instrument": "sickle",
        "agent": "herbalist",
        "place": "meadow",
        "result": "yarrow"
      },
      "legend": [],
      "events": [],
      "parent": "wild_act",
      "frame": "gather",
      "verbs": [
        "gather herbs"
      ],
      "views": []
    },
    "dig_ore": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 396,
      "defaults": {
        "agent": "miner",
        "instrument": "pick",
        "place": "mine",
        "result": "iron"
      },
      "legend": [],
      "events": [],
      "parent": "ground_act",
      "frame": "mine",
      "verbs": [
        "dig ore (dug) [double]"
      ],
      "views": []
    },
    "cut_stone": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 404,
      "defaults": {
        "agent": "quarryman",
        "instrument": "chisel",
        "place": "quarry",
        "result": "stone"
      },
      "legend": [],
      "events": [],
      "parent": "ground_act",
      "frame": "mine",
      "verbs": [
        "cut stone (cut) [double]"
      ],
      "views": []
    },
    "dig": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 412,
      "defaults": {
        "agent": "labourer",
        "instrument": "shovel"
      },
      "legend": [],
      "events": [],
      "parent": "ground_act",
      "frame": "mine",
      "verbs": [
        "dig (dug) [double]"
      ],
      "views": []
    },
    "buy": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 420,
      "defaults": {
        "buyer": "customer",
        "place": "market"
      },
      "legend": [
        "Buy"
      ],
      "events": [
        "Buy"
      ],
      "parent": "trade_act",
      "frame": "trade",
      "verbs": [
        "buy (bought)"
      ],
      "views": [
        "Buy"
      ]
    },
    "sell": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 427,
      "defaults": {
        "seller": "shopkeeper",
        "place": "shop"
      },
      "legend": [
        "Sell"
      ],
      "events": [
        "Sell"
      ],
      "parent": "trade_act",
      "frame": "trade",
      "verbs": [
        "sell (sold)"
      ],
      "views": [
        "Sell"
      ]
    },
    "barter": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 433,
      "defaults": {
        "seller": "peddler",
        "place": "market"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "barter",
      "verbs": [
        "barter"
      ],
      "views": []
    },
    "haggle": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 439,
      "defaults": {
        "place": "market"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "negotiation",
      "verbs": [
        "haggle"
      ],
      "views": []
    },
    "pay": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 444,
      "defaults": {
        "theme": "coin"
      },
      "legend": [
        "Pay"
      ],
      "events": [
        "Pay"
      ],
      "parent": "trade_act",
      "frame": "give",
      "verbs": [
        "pay (paid)"
      ],
      "views": []
    },
    "lend": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 449,
      "defaults": {
        "giver": "moneylender",
        "theme": "coin"
      },
      "legend": [
        "Lend"
      ],
      "events": [
        "Lend"
      ],
      "parent": "trade_act",
      "frame": "give",
      "verbs": [
        "lend (lent)"
      ],
      "views": [
        "Lend"
      ]
    },
    "borrow": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 456,
      "defaults": {
        "receiver": "debtor",
        "theme": "coin"
      },
      "legend": [
        "Borrow"
      ],
      "events": [
        "Borrow"
      ],
      "parent": "trade_act",
      "frame": "give",
      "verbs": [
        "borrow"
      ],
      "views": [
        "Borrow"
      ]
    },
    "owe": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 462,
      "defaults": {
        "theme": "coin"
      },
      "legend": [
        "Owe"
      ],
      "events": [
        "Owe"
      ],
      "parent": "trade_act",
      "frame": "give",
      "verbs": [
        "owe"
      ],
      "views": []
    },
    "hire": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 467,
      "defaults": {
        "employer": "merchant",
        "wage": "coin"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "hire",
      "verbs": [
        "hire"
      ],
      "views": []
    },
    "work_for": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 473,
      "defaults": {
        "worker": "servant",
        "wage": "coin"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "hire",
      "verbs": [
        "work for"
      ],
      "views": []
    },
    "deliver": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 479,
      "defaults": {
        "carrier": "messenger",
        "theme": "letter"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "deliver",
      "verbs": [
        "deliver"
      ],
      "views": []
    },
    "carry": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 485,
      "defaults": {
        "carrier": "labourer"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "deliver",
      "verbs": [
        "carry"
      ],
      "views": []
    },
    "fetch": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 490,
      "defaults": {
        "carrier": "servant",
        "theme": "water"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "deliver",
      "verbs": [
        "fetch"
      ],
      "views": []
    },
    "run_inn": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 496,
      "defaults": {
        "agent": "innkeeper",
        "place": "inn"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "run",
      "verbs": [
        "run an inn (ran, run) [double]"
      ],
      "views": []
    },
    "serve_drinks": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 502,
      "defaults": {
        "giver": "barmaid",
        "receiver": "guest",
        "theme": "beer"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "give",
      "verbs": [
        "serve drinks"
      ],
      "views": []
    },
    "smuggle": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 509,
      "defaults": {
        "carrier": "smuggler",
        "theme": "wine",
        "place": "border"
      },
      "legend": [],
      "events": [],
      "parent": "trade_act",
      "frame": "deliver",
      "verbs": [
        "smuggle"
      ],
      "views": []
    },
    "heal": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 518,
      "defaults": {
        "healer": "healer",
        "instrument": "salve"
      },
      "legend": [],
      "events": [],
      "parent": "care_act",
      "frame": "heal",
      "verbs": [
        "heal"
      ],
      "views": []
    },
    "tend": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 524,
      "defaults": {
        "healer": "healer",
        "instrument": "bandage"
      },
      "legend": [],
      "events": [],
      "parent": "care_act",
      "frame": "heal",
      "verbs": [
        "tend"
      ],
      "views": []
    },
    "give_birth": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 530,
      "defaults": {
        "healer": "midwife",
        "patient": "mother"
      },
      "legend": [],
      "events": [],
      "parent": "care_act",
      "frame": "heal",
      "verbs": [
        "give birth (gave, given)"
      ],
      "views": []
    },
    "bury": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 536,
      "defaults": {
        "agent": "gravedigger",
        "place": "graveyard",
        "instrument": "spade"
      },
      "legend": [],
      "events": [],
      "parent": "care_act",
      "frame": "bury",
      "verbs": [
        "bury"
      ],
      "views": []
    },
    "mourn": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 543,
      "defaults": {
        "place": "graveyard"
      },
      "legend": [],
      "events": [],
      "parent": "care_act",
      "frame": "celebrate",
      "verbs": [
        "mourn"
      ],
      "views": []
    },
    "keep_guard": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 550,
      "defaults": {
        "agent": "guard",
        "instrument": "spear",
        "theme": "gate"
      },
      "legend": [],
      "events": [],
      "parent": "order_act",
      "frame": "guard",
      "verbs": [
        "keep guard (kept)"
      ],
      "views": []
    },
    "patrol": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 557,
      "defaults": {
        "agent": "watchman",
        "instrument": "lantern"
      },
      "legend": [],
      "events": [],
      "parent": "order_act",
      "frame": "guard",
      "verbs": [
        "patrol [double]"
      ],
      "views": []
    },
    "arrest": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 563,
      "defaults": {
        "attacker": "guard",
        "target": "bandit"
      },
      "legend": [],
      "events": [],
      "parent": "order_act",
      "frame": "fight",
      "verbs": [
        "arrest"
      ],
      "views": []
    },
    "judge_case": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 569,
      "defaults": {
        "agent": "judge",
        "theme": "town_hall"
      },
      "legend": [],
      "events": [],
      "parent": "order_act",
      "frame": "guard",
      "verbs": [
        "judge cases"
      ],
      "views": []
    },
    "punish": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 575,
      "defaults": {
        "agent": "reeve"
      },
      "legend": [],
      "events": [],
      "parent": "order_act",
      "frame": "guard",
      "verbs": [
        "punish"
      ],
      "views": []
    },
    "levy_tax": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 580,
      "defaults": {
        "buyer": "tax_collector"
      },
      "legend": [],
      "events": [],
      "parent": "order_act",
      "frame": "trade",
      "verbs": [
        "levy tax"
      ],
      "views": []
    },
    "pray": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 587,
      "defaults": {
        "agent": "priest",
        "place": "chapel",
        "theme": "god"
      },
      "legend": [],
      "events": [],
      "parent": "faith_act",
      "frame": "pray",
      "verbs": [
        "pray"
      ],
      "views": []
    },
    "bless": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 594,
      "defaults": {
        "agent": "priest"
      },
      "legend": [],
      "events": [],
      "parent": "faith_act",
      "frame": "pray",
      "verbs": [
        "bless"
      ],
      "views": []
    },
    "lay_curse": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 599,
      "defaults": {
        "agent": "witch"
      },
      "legend": [],
      "events": [],
      "parent": "faith_act",
      "frame": "pray",
      "verbs": [
        "lay curses (laid)"
      ],
      "views": []
    },
    "confess": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 605,
      "defaults": {
        "place": "chapel"
      },
      "legend": [],
      "events": [],
      "parent": "faith_act",
      "frame": "pray",
      "verbs": [
        "confess"
      ],
      "views": []
    },
    "wed": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 610,
      "defaults": {
        "officiant": "priest",
        "place": "chapel"
      },
      "legend": [],
      "events": [],
      "parent": "faith_act",
      "frame": "marry",
      "verbs": [
        "wed [double]"
      ],
      "views": []
    },
    "greet": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 618,
      "defaults": {
        "hearer": "neighbour",
        "place": "square"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "greet"
      ],
      "views": []
    },
    "talk": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 624,
      "defaults": {
        "topic": "news",
        "place": "tavern"
      },
      "legend": [
        "Talk",
        "SpeakSkill"
      ],
      "events": [
        "Talk"
      ],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "talk"
      ],
      "views": [
        "Talk"
      ]
    },
    "ask": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 631,
      "defaults": {
        "hearer": "elder",
        "topic": "news"
      },
      "legend": [
        "Ask"
      ],
      "events": [
        "Ask"
      ],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "ask"
      ],
      "views": []
    },
    "tell": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 637,
      "defaults": {
        "hearer": "friend",
        "topic": "news"
      },
      "legend": [
        "Tell"
      ],
      "events": [
        "Tell"
      ],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "tell (told)"
      ],
      "views": []
    },
    "gossip": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 643,
      "defaults": {
        "topic": "rumour",
        "place": "well"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "gossip"
      ],
      "views": []
    },
    "joke": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 649,
      "defaults": {
        "hearer": "friend",
        "place": "tavern"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "joke"
      ],
      "views": []
    },
    "argue": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 655,
      "defaults": {
        "hearer": "rival",
        "place": "market"
      },
      "legend": [
        "Quarrel"
      ],
      "events": [
        "Quarrel"
      ],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "argue"
      ],
      "views": [
        "Quarrel"
      ]
    },
    "apologise": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 661,
      "defaults": {
        "hearer": "neighbour",
        "topic": "shame"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "apologise"
      ],
      "views": []
    },
    "promise": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 667,
      "defaults": {
        "topic": "promise_idea"
      },
      "legend": [
        "Promise"
      ],
      "events": [
        "Promise"
      ],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "promise"
      ],
      "views": []
    },
    "thank": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 672,
      "defaults": {
        "hearer": "host"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "thank"
      ],
      "views": []
    },
    "invite": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 677,
      "defaults": {
        "hearer": "guest",
        "topic": "feast_day"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "invite"
      ],
      "views": []
    },
    "visit": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 683,
      "defaults": {
        "to": "houses"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "travel",
      "verbs": [
        "visit"
      ],
      "views": []
    },
    "drink_ale": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 688,
      "defaults": {
        "eater": "drunkard",
        "theme": "ale",
        "place": "tavern"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "eat",
      "verbs": [
        "drink ale (drank, drunk)"
      ],
      "views": []
    },
    "dine": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 695,
      "defaults": {
        "theme": "stew",
        "place": "inn"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "eat",
      "verbs": [
        "dine"
      ],
      "views": []
    },
    "dance": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 701,
      "defaults": {
        "place": "square"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "perform",
      "verbs": [
        "dance"
      ],
      "views": []
    },
    "sing": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 706,
      "defaults": {
        "performer": "bard",
        "instrument": "lute"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "perform",
      "verbs": [
        "sing (sang, sung)"
      ],
      "views": []
    },
    "play": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 712,
      "defaults": {
        "instrument": "flute"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "perform",
      "verbs": [
        "play"
      ],
      "views": []
    },
    "tell_story": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 717,
      "defaults": {
        "speaker": "bard",
        "topic": "story",
        "place": "inn"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "tell stories (told)"
      ],
      "views": []
    },
    "court": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 724,
      "defaults": {
        "place": "garden"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "marry",
      "verbs": [
        "court"
      ],
      "views": []
    },
    "marry": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 729,
      "defaults": {
        "officiant": "priest",
        "place": "chapel"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "marry",
      "verbs": [
        "marry"
      ],
      "views": []
    },
    "betray": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 735,
      "defaults": {
        "victim": "friend"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "wrong",
      "verbs": [
        "betray"
      ],
      "views": []
    },
    "lie": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 740,
      "defaults": {
        "topic": "falsehood"
      },
      "legend": [
        "Lie"
      ],
      "events": [
        "Lie"
      ],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "lie"
      ],
      "views": []
    },
    "help": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 745,
      "defaults": {
        "agent": "helper",
        "receiver": "neighbour"
      },
      "legend": [
        "Aid",
        "Help"
      ],
      "events": [
        "Aid"
      ],
      "parent": "social_act",
      "frame": "help",
      "verbs": [
        "help"
      ],
      "views": [
        "Aid"
      ]
    },
    "advise": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 752,
      "defaults": {
        "speaker": "elder",
        "hearer": "neighbour"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "advise"
      ],
      "views": []
    },
    "beg": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 758,
      "defaults": {
        "speaker": "beggar",
        "place": "square"
      },
      "legend": [],
      "events": [],
      "parent": "social_act",
      "frame": "tell",
      "verbs": [
        "beg [double]"
      ],
      "views": []
    },
    "fight": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 766,
      "defaults": {
        "attacker": "soldier",
        "instrument": "sword"
      },
      "legend": [
        "Fight"
      ],
      "events": [
        "Fight"
      ],
      "parent": "conflict_act",
      "frame": "fight",
      "verbs": [
        "fight (fought)"
      ],
      "views": [
        "Fight"
      ]
    },
    "attack": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 772,
      "defaults": {
        "attacker": "bandit"
      },
      "legend": [
        "Attack"
      ],
      "events": [
        "Attack"
      ],
      "parent": "conflict_act",
      "frame": "fight",
      "verbs": [
        "attack"
      ],
      "views": [
        "Attack"
      ]
    },
    "defend": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 778,
      "defaults": {
        "instrument": "shield"
      },
      "legend": [],
      "events": [],
      "parent": "conflict_act",
      "frame": "fight",
      "verbs": [
        "defend"
      ],
      "views": []
    },
    "threaten": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 783,
      "defaults": {
        "victim": "enemy"
      },
      "legend": [],
      "events": [],
      "parent": "conflict_act",
      "frame": "wrong",
      "verbs": [
        "threaten"
      ],
      "views": []
    },
    "steal": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 788,
      "defaults": {
        "theme": "purse"
      },
      "legend": [
        "Steal"
      ],
      "events": [
        "Steal"
      ],
      "parent": "conflict_act",
      "frame": "steal",
      "verbs": [
        "steal (stole, stolen)"
      ],
      "views": []
    },
    "rob": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 793,
      "defaults": {
        "thief": "bandit"
      },
      "legend": [],
      "events": [],
      "parent": "conflict_act",
      "frame": "steal",
      "verbs": [
        "rob [double]"
      ],
      "views": []
    },
    "flee": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 798,
      "defaults": {
        "to": "forest"
      },
      "legend": [
        "Flee"
      ],
      "events": [
        "Flee"
      ],
      "parent": "conflict_act",
      "frame": "travel",
      "verbs": [
        "flee (fled)"
      ],
      "views": []
    },
    "conflict_act.hide": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 803,
      "defaults": {
        "to": "cave"
      },
      "legend": [],
      "events": [],
      "parent": "conflict_act",
      "frame": "travel",
      "verbs": [
        "hide (hid, hidden)"
      ],
      "views": []
    },
    "kill": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 808,
      "defaults": {
        "instrument": "spear"
      },
      "legend": [
        "Kill"
      ],
      "events": [
        "Kill"
      ],
      "parent": "conflict_act",
      "frame": "fight",
      "verbs": [
        "kill"
      ],
      "views": []
    },
    "insult": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 813,
      "defaults": {
        "victim": "rival"
      },
      "legend": [
        "Insult"
      ],
      "events": [
        "Insult"
      ],
      "parent": "conflict_act",
      "frame": "wrong",
      "verbs": [
        "insult"
      ],
      "views": []
    },
    "frighten": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 818,
      "defaults": {
        "victim": "child"
      },
      "legend": [
        "Frighten"
      ],
      "events": [
        "Frighten"
      ],
      "parent": "conflict_act",
      "frame": "wrong",
      "verbs": [
        "frighten"
      ],
      "views": []
    },
    "trespass": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 823,
      "defaults": {
        "to": "fields"
      },
      "legend": [
        "Trespass"
      ],
      "events": [
        "Trespass"
      ],
      "parent": "conflict_act",
      "frame": "travel",
      "verbs": [
        "trespass"
      ],
      "views": []
    },
    "walk": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 830,
      "defaults": {
        "to": "road"
      },
      "legend": [],
      "events": [],
      "parent": "travel_act",
      "frame": "travel",
      "verbs": [
        "walk"
      ],
      "views": []
    },
    "ride": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 835,
      "defaults": {
        "traveller": "knight",
        "by": "horse"
      },
      "legend": [],
      "events": [],
      "parent": "travel_act",
      "frame": "travel",
      "verbs": [
        "ride (rode, ridden)"
      ],
      "views": []
    },
    "sail": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 841,
      "defaults": {
        "traveller": "sailor",
        "by": "ship",
        "to": "sea"
      },
      "legend": [],
      "events": [],
      "parent": "travel_act",
      "frame": "travel",
      "verbs": [
        "sail"
      ],
      "views": []
    },
    "travel": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 848,
      "defaults": {
        "traveller": "traveller",
        "to": "great_road"
      },
      "legend": [],
      "events": [],
      "parent": "travel_act",
      "frame": "travel",
      "verbs": [
        "travel [double]"
      ],
      "views": []
    },
    "cross": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 854,
      "defaults": {
        "to": "bridge"
      },
      "legend": [],
      "events": [],
      "parent": "travel_act",
      "frame": "travel",
      "verbs": [
        "cross"
      ],
      "views": []
    },
    "arrive": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 859,
      "defaults": {
        "to": "gate"
      },
      "legend": [
        "Arrive"
      ],
      "events": [
        "Arrive"
      ],
      "parent": "travel_act",
      "frame": "travel",
      "verbs": [
        "arrive"
      ],
      "views": [
        "Arrive"
      ]
    },
    "leave": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 865,
      "defaults": {
        "to": "road"
      },
      "legend": [
        "Leave"
      ],
      "events": [
        "Leave"
      ],
      "parent": "travel_act",
      "frame": "travel",
      "verbs": [
        "leave (left)"
      ],
      "views": [
        "Leave"
      ]
    },
    "return": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 870,
      "defaults": {
        "to": "houses"
      },
      "legend": [],
      "events": [],
      "parent": "travel_act",
      "frame": "travel",
      "verbs": [
        "return"
      ],
      "views": []
    },
    "get_lost": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 875,
      "defaults": {
        "to": "deep_forest"
      },
      "legend": [],
      "events": [],
      "parent": "travel_act",
      "frame": "travel",
      "verbs": [
        "get lost (got) [double]"
      ],
      "views": []
    },
    "sleep": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 882,
      "defaults": {
        "instrument": "bed",
        "place": "houses"
      },
      "legend": [
        "Sleep"
      ],
      "events": [
        "Sleep"
      ],
      "parent": "daily_act",
      "frame": "rest",
      "verbs": [
        "sleep (slept)"
      ],
      "views": [
        "Sleep"
      ]
    },
    "wake": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 889,
      "defaults": {
        "instrument": "bed",
        "place": "houses"
      },
      "legend": [],
      "events": [],
      "parent": "daily_act",
      "frame": "rest",
      "verbs": [
        "wake (woke, woken)"
      ],
      "views": []
    },
    "rest": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 896,
      "defaults": {
        "instrument": "chair"
      },
      "legend": [
        "Rest"
      ],
      "events": [],
      "parent": "daily_act",
      "frame": "rest",
      "verbs": [
        "rest"
      ],
      "views": []
    },
    "wash": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 901,
      "defaults": {
        "instrument": "bucket",
        "place": "riverbank"
      },
      "legend": [
        "Wash"
      ],
      "events": [
        "Wash"
      ],
      "parent": "daily_act",
      "frame": "see_to",
      "verbs": [
        "wash"
      ],
      "views": []
    },
    "daily_act.dress": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 907,
      "defaults": {
        "theme": "shirt"
      },
      "legend": [],
      "events": [],
      "parent": "daily_act",
      "frame": "see_to",
      "verbs": [
        "dress"
      ],
      "views": []
    },
    "eat": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 912,
      "defaults": {
        "theme": "bread"
      },
      "legend": [
        "Eat"
      ],
      "events": [
        "Eat"
      ],
      "parent": "daily_act",
      "frame": "eat",
      "verbs": [
        "eat (ate, eaten)"
      ],
      "views": [
        "Eat"
      ]
    },
    "work": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 917,
      "defaults": {
        "worker": "labourer",
        "wage": "coin"
      },
      "legend": [
        "Labour",
        "Work"
      ],
      "events": [
        "Labour"
      ],
      "parent": "daily_act",
      "frame": "hire",
      "verbs": [
        "work"
      ],
      "views": [
        "Labour"
      ]
    },
    "idle": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 923,
      "defaults": {},
      "legend": [],
      "events": [],
      "parent": "daily_act",
      "frame": "none",
      "verbs": [
        "idle"
      ],
      "views": []
    },
    "learn": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 929,
      "defaults": {
        "learner": "apprentice",
        "theme": "craft_skill"
      },
      "legend": [
        "Learn"
      ],
      "events": [
        "Learn"
      ],
      "parent": "learn_act",
      "frame": "learn",
      "verbs": [
        "learn"
      ],
      "views": []
    },
    "teach": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 935,
      "defaults": {
        "teacher": "teacher"
      },
      "legend": [],
      "events": [],
      "parent": "learn_act",
      "frame": "teach",
      "verbs": [
        "teach (taught)"
      ],
      "views": []
    },
    "read": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 941,
      "defaults": {
        "instrument": "book"
      },
      "legend": [
        "ReadSkill"
      ],
      "events": [],
      "parent": "learn_act",
      "frame": "learn",
      "verbs": [
        "read (read)"
      ],
      "views": []
    },
    "write": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 947,
      "defaults": {
        "agent": "scribe",
        "instrument": "scroll",
        "result": "letter"
      },
      "legend": [],
      "events": [],
      "parent": "learn_act",
      "frame": "write",
      "verbs": [
        "write (wrote, written)"
      ],
      "views": []
    },
    "remember": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 954,
      "defaults": {
        "theme": "story"
      },
      "legend": [
        "Remember"
      ],
      "events": [
        "Remember"
      ],
      "parent": "learn_act",
      "frame": "learn",
      "verbs": [
        "remember"
      ],
      "views": []
    },
    "forget": {
      "pack": "core",
      "origin": "80-activities.txt",
      "line": 960,
      "defaults": {
        "theme": "name"
      },
      "legend": [],
      "events": [],
      "parent": "learn_act",
      "frame": "learn",
      "verbs": [
        "forget (forgot, forgotten) [double]"
      ],
      "views": []
    },
    "blow_glass": {
      "pack": "demo",
      "origin": "glass-and-ferry.txt",
      "line": 25,
      "defaults": {
        "agent": "glassblower",
        "material": "sand",
        "instrument": "blowpipe",
        "place": "glassworks",
        "result": "bottle"
      },
      "legend": [],
      "events": [],
      "parent": "craft_act",
      "frame": "make",
      "verbs": [
        "blow glass (blew, blown)"
      ],
      "views": []
    },
    "ferry_across": {
      "pack": "demo",
      "origin": "glass-and-ferry.txt",
      "line": 45,
      "defaults": {
        "carrier": "ferryman",
        "place": "river"
      },
      "legend": [],
      "events": [],
      "parent": "travel_act",
      "frame": "deliver",
      "verbs": [
        "ferry"
      ],
      "views": []
    }
  },
  "events": {
    "Be": {
      "id": 0,
      "kind": "event",
      "signature": "theme quality|place [time]",
      "joins": "english Be",
      "activities": [],
      "views": []
    },
    "Have": {
      "id": 1,
      "kind": "event",
      "signature": "agent theme [amount time]",
      "joins": "english Have; StateKey has; Own",
      "activities": [],
      "views": []
    },
    "Want": {
      "id": 2,
      "kind": "event",
      "signature": "agent theme|topic",
      "joins": "english Want; Mode::Wants",
      "activities": [],
      "views": []
    },
    "Need": {
      "id": 3,
      "kind": "event",
      "signature": "agent theme [amount purpose]",
      "joins": "english Need",
      "activities": [],
      "views": []
    },
    "Know": {
      "id": 4,
      "kind": "event",
      "signature": "agent topic",
      "joins": "english Know",
      "activities": [],
      "views": []
    },
    "Tell": {
      "id": 5,
      "kind": "event",
      "signature": "agent recipient topic",
      "joins": "english Tell; Op::Tell",
      "activities": [
        "tell"
      ],
      "views": []
    },
    "Say": {
      "id": 6,
      "kind": "event",
      "signature": "agent topic [recipient]",
      "joins": "english Say; Op::Say",
      "activities": [],
      "views": []
    },
    "Ask": {
      "id": 7,
      "kind": "event",
      "signature": "agent recipient topic",
      "joins": "english Ask",
      "activities": [
        "ask"
      ],
      "views": []
    },
    "Give": {
      "id": 8,
      "kind": "event",
      "signature": "agent theme recipient [amount]",
      "joins": "english Give; Op::Give; Deed::Give",
      "activities": [],
      "views": [
        "Give"
      ]
    },
    "Take": {
      "id": 9,
      "kind": "event",
      "signature": "agent theme [source]",
      "joins": "english Take; Op::Take; Deed::Take",
      "activities": [],
      "views": [
        "Take"
      ]
    },
    "Bring": {
      "id": 10,
      "kind": "event",
      "signature": "agent theme goal|recipient",
      "joins": "english Bring",
      "activities": [],
      "views": [
        "Bring"
      ]
    },
    "Borrow": {
      "id": 11,
      "kind": "event",
      "signature": "agent theme source",
      "joins": "english Borrow",
      "activities": [
        "borrow"
      ],
      "views": [
        "Borrow"
      ]
    },
    "Lend": {
      "id": 12,
      "kind": "event",
      "signature": "agent theme recipient",
      "joins": "english Lend; reply::Deed::Lend",
      "activities": [
        "lend"
      ],
      "views": [
        "Lend"
      ]
    },
    "Buy": {
      "id": 13,
      "kind": "event",
      "signature": "agent theme [source amount beneficiary]",
      "joins": "english Buy",
      "activities": [
        "buy"
      ],
      "views": [
        "Buy"
      ]
    },
    "Sell": {
      "id": 14,
      "kind": "event",
      "signature": "agent theme [recipient amount beneficiary]",
      "joins": "english Sell; reply::Deed::Sell",
      "activities": [
        "sell"
      ],
      "views": [
        "Sell"
      ]
    },
    "Pay": {
      "id": 15,
      "kind": "event",
      "signature": "agent recipient [amount purpose]",
      "joins": "english Pay; Op::Pay",
      "activities": [
        "pay"
      ],
      "views": []
    },
    "Cost": {
      "id": 16,
      "kind": "event",
      "signature": "theme amount",
      "joins": "english Cost; Price",
      "activities": [],
      "views": []
    },
    "Build": {
      "id": 17,
      "kind": "event",
      "signature": "agent theme [place]",
      "joins": "english Build; project Road",
      "activities": [
        "build"
      ],
      "views": [
        "Build"
      ]
    },
    "Cut": {
      "id": 18,
      "kind": "event",
      "signature": "agent theme [instrument]",
      "joins": "english Cut; Recipe::Saw",
      "activities": [],
      "views": []
    },
    "Make": {
      "id": 19,
      "kind": "event",
      "signature": "agent theme [source instrument]",
      "joins": "english Make; Recipe::Mill Bake Stew",
      "activities": [],
      "views": [
        "Make"
      ]
    },
    "Go": {
      "id": 20,
      "kind": "event",
      "signature": "agent goal [source time]",
      "joins": "english Go; report::Act::Go",
      "activities": [],
      "views": [
        "Go"
      ]
    },
    "Come": {
      "id": 21,
      "kind": "event",
      "signature": "agent goal [source time]",
      "joins": "english Come",
      "activities": [],
      "views": [
        "Come"
      ]
    },
    "Live": {
      "id": 22,
      "kind": "event",
      "signature": "agent place",
      "joins": "english Live",
      "activities": [],
      "views": []
    },
    "Do": {
      "id": 23,
      "kind": "event",
      "signature": "agent theme",
      "joins": "english Do",
      "activities": [],
      "views": []
    },
    "Own": {
      "id": 24,
      "kind": "event",
      "signature": "agent theme",
      "joins": "english Own; Have",
      "activities": [],
      "views": []
    },
    "Find": {
      "id": 25,
      "kind": "event",
      "signature": "agent theme [place]",
      "joins": "english Find",
      "activities": [],
      "views": [
        "Find"
      ]
    },
    "Look": {
      "id": 26,
      "kind": "event",
      "signature": "agent theme|place",
      "joins": "english Look",
      "activities": [],
      "views": []
    },
    "Eat": {
      "id": 27,
      "kind": "event",
      "signature": "agent theme",
      "joins": "english Eat; Op::Use on food",
      "activities": [
        "eat"
      ],
      "views": [
        "Eat"
      ]
    },
    "Sleep": {
      "id": 28,
      "kind": "event",
      "signature": "agent [place time]",
      "joins": "english Sleep",
      "activities": [
        "sleep"
      ],
      "views": [
        "Sleep"
      ]
    },
    "Labour": {
      "id": 29,
      "kind": "event",
      "signature": "agent [place theme]",
      "joins": "english WorkV; Op::Practise",
      "activities": [
        "work"
      ],
      "views": [
        "Labour"
      ]
    },
    "Promise": {
      "id": 30,
      "kind": "event",
      "signature": "agent recipient topic",
      "joins": "english Promise; commitment",
      "activities": [
        "promise"
      ],
      "views": []
    },
    "See": {
      "id": 31,
      "kind": "event",
      "signature": "agent theme|topic",
      "joins": "english See; Witnessed",
      "activities": [],
      "views": [
        "See"
      ]
    },
    "Aid": {
      "id": 32,
      "kind": "event",
      "signature": "agent recipient [topic]",
      "joins": "english HelpV",
      "activities": [
        "help"
      ],
      "views": [
        "Aid"
      ]
    },
    "Stay": {
      "id": 33,
      "kind": "event",
      "signature": "agent place [time]",
      "joins": "english Stay",
      "activities": [],
      "views": []
    },
    "Meet": {
      "id": 34,
      "kind": "event",
      "signature": "agent patient [place time]",
      "joins": "english Meet",
      "activities": [],
      "views": [
        "Meet"
      ]
    },
    "Open": {
      "id": 35,
      "kind": "event",
      "signature": "agent theme",
      "joins": "english Open; Deed::Open; Close is Open under not",
      "activities": [],
      "views": [
        "Open"
      ]
    },
    "Attack": {
      "id": 36,
      "kind": "event",
      "signature": "agent patient [instrument side topic]",
      "joins": "Op::Wound",
      "activities": [
        "attack"
      ],
      "views": [
        "Attack"
      ]
    },
    "Flee": {
      "id": 37,
      "kind": "event",
      "signature": "agent source",
      "joins": "",
      "activities": [
        "flee"
      ],
      "views": []
    },
    "Kill": {
      "id": 38,
      "kind": "event",
      "signature": "agent patient",
      "joins": "",
      "activities": [
        "kill"
      ],
      "views": []
    },
    "Hunt": {
      "id": 39,
      "kind": "event",
      "signature": "agent patient",
      "joins": "",
      "activities": [
        "hunt"
      ],
      "views": []
    },
    "Steal": {
      "id": 40,
      "kind": "event",
      "signature": "agent theme source",
      "joins": "",
      "activities": [
        "steal"
      ],
      "views": []
    },
    "Insult": {
      "id": 41,
      "kind": "event",
      "signature": "agent patient",
      "joins": "Social::Insult",
      "activities": [
        "insult"
      ],
      "views": []
    },
    "Lie": {
      "id": 42,
      "kind": "event",
      "signature": "agent recipient topic",
      "joins": "admit::Intent::Deceive",
      "activities": [
        "lie"
      ],
      "views": []
    },
    "BreakPromise": {
      "id": 43,
      "kind": "event",
      "signature": "agent recipient topic",
      "joins": "Social::BrokenPromise",
      "activities": [],
      "views": []
    },
    "Trespass": {
      "id": 44,
      "kind": "event",
      "signature": "agent place",
      "joins": "",
      "activities": [
        "trespass"
      ],
      "views": []
    },
    "Quarrel": {
      "id": 45,
      "kind": "event",
      "signature": "agent patient [topic side]",
      "joins": "",
      "activities": [
        "argue"
      ],
      "views": [
        "Quarrel"
      ]
    },
    "Frighten": {
      "id": 46,
      "kind": "event",
      "signature": "agent patient",
      "joins": "Happening::Startle",
      "activities": [
        "frighten"
      ],
      "views": []
    },
    "Ruin": {
      "id": 47,
      "kind": "event",
      "signature": "agent theme",
      "joins": "",
      "activities": [],
      "views": []
    },
    "Feel": {
      "id": 48,
      "kind": "event",
      "signature": "agent quality [topic patient]",
      "joins": "Thing::Feeling",
      "activities": [],
      "views": []
    },
    "Owe": {
      "id": 49,
      "kind": "event",
      "signature": "agent recipient|patient [theme amount]",
      "joins": "commitment",
      "activities": [
        "owe"
      ],
      "views": []
    },
    "Offer": {
      "id": 50,
      "kind": "event",
      "signature": "agent theme recipient [amount]",
      "joins": "",
      "activities": [],
      "views": []
    },
    "Store": {
      "id": 51,
      "kind": "event",
      "signature": "agent theme place",
      "joins": "Op::Store; Deed::Put",
      "activities": [],
      "views": [
        "Store"
      ]
    },
    "Remember": {
      "id": 52,
      "kind": "event",
      "signature": "agent topic",
      "joins": "Op::Remember",
      "activities": [
        "remember"
      ],
      "views": []
    },
    "Believe": {
      "id": 53,
      "kind": "event",
      "signature": "agent topic",
      "joins": "Op::Believe",
      "activities": [],
      "views": []
    },
    "Learn": {
      "id": 54,
      "kind": "event",
      "signature": "agent topic [source]",
      "joins": "Op::Practise; know Learnt",
      "activities": [
        "learn"
      ],
      "views": []
    },
    "Examine": {
      "id": 55,
      "kind": "event",
      "signature": "agent theme",
      "joins": "Deed::Examine",
      "activities": [],
      "views": []
    },
    "Post": {
      "id": 56,
      "kind": "event",
      "signature": "agent topic|theme [place]",
      "joins": "intent::Kind::Post; board",
      "activities": [],
      "views": []
    },
    "Avoid": {
      "id": 57,
      "kind": "event",
      "signature": "agent patient|place",
      "joins": "intent::Kind::Avoid",
      "activities": [],
      "views": []
    },
    "Arrive": {
      "id": 58,
      "kind": "event",
      "signature": "agent goal [time]",
      "joins": "Happening::Arrived",
      "activities": [
        "arrive"
      ],
      "views": [
        "Arrive"
      ]
    },
    "Leave": {
      "id": 59,
      "kind": "event",
      "signature": "agent source [time]",
      "joins": "Happening::Departed; reply::Deed::Leave",
      "activities": [
        "leave"
      ],
      "views": [
        "Leave"
      ]
    },
    "Shun": {
      "id": 60,
      "kind": "event",
      "signature": "agent patient",
      "joins": "Happening::Shunned",
      "activities": [],
      "views": []
    },
    "Support": {
      "id": 61,
      "kind": "event",
      "signature": "agent topic",
      "joins": "reply::Deed::Support; project pledge",
      "activities": [],
      "views": []
    },
    "Lose": {
      "id": 232,
      "kind": "event",
      "signature": "agent theme [recipient place time]",
      "joins": "Happening::Stores Unworked; worked examples",
      "activities": [],
      "views": [
        "Lose"
      ]
    },
    "Happen": {
      "id": 233,
      "kind": "event",
      "signature": "topic [place time]",
      "joins": "Happening::Incident; worked examples",
      "activities": [],
      "views": []
    },
    "Like": {
      "id": 285,
      "kind": "event",
      "signature": "agent patient|theme|topic",
      "joins": "english Like; 5L3b",
      "activities": [],
      "views": []
    },
    "Talk": {
      "id": 288,
      "kind": "event",
      "signature": "agent [topic recipient]",
      "joins": "english Talk; 5L3c",
      "activities": [
        "talk"
      ],
      "views": [
        "Talk"
      ]
    },
    "Start": {
      "id": 295,
      "kind": "event",
      "signature": "agent [theme time]",
      "joins": "begin; 5L7",
      "activities": [],
      "views": []
    },
    "Hear": {
      "id": 314,
      "kind": "event",
      "signature": "agent [theme topic]",
      "joins": "take in by the ear; 5L7",
      "activities": [],
      "views": [
        "Hear"
      ]
    },
    "Use": {
      "id": 315,
      "kind": "event",
      "signature": "agent theme [purpose]",
      "joins": "put a thing to its work; 5L7",
      "activities": [],
      "views": []
    },
    "Wash": {
      "id": 316,
      "kind": "event",
      "signature": "agent [theme]",
      "joins": "make clean; 5L7",
      "activities": [
        "wash"
      ],
      "views": []
    },
    "BusinessOpen": {
      "id": 331,
      "kind": "event",
      "signature": "theme",
      "joins": "public access begins at a site",
      "activities": [],
      "views": []
    },
    "BusinessClose": {
      "id": 332,
      "kind": "event",
      "signature": "theme",
      "joins": "public access ends at a site",
      "activities": [],
      "views": []
    },
    "Exist": {
      "id": 349,
      "kind": "event",
      "signature": "agent [place time]",
      "joins": "there is, there are; Rel::Exists; docs/lingua.md 22.16",
      "activities": [],
      "views": []
    },
    "Refuse": {
      "id": 352,
      "kind": "event",
      "signature": "agent [theme topic recipient]",
      "joins": "to decline; Kind::Decision; docs/lingua.md 22.16",
      "activities": [],
      "views": []
    },
    "Fight": {
      "id": 356,
      "kind": "event",
      "signature": "agent [patient instrument topic place purpose side]",
      "joins": "descriptive conflict",
      "activities": [
        "fight"
      ],
      "views": [
        "Fight"
      ]
    }
  },
  "frames": {
    "make": {
      "line": 8,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "makes:*|does:forge"
          ]
        },
        "material": {
          "types": [
            "material",
            "food",
            "trophy"
          ],
          "constraints": []
        },
        "instrument": {
          "types": [
            "tool",
            "household",
            "weapon"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": []
        },
        "result": {
          "types": [
            "object",
            "town_place"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires owns agent material",
        "requires owns agent instrument",
        "predicts created result",
        "predicts consumed material"
      ]
    },
    "build": {
      "line": 19,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:build"
          ]
        },
        "material": {
          "types": [
            "material"
          ],
          "constraints": [
            "used:build"
          ]
        },
        "instrument": {
          "types": [
            "tool"
          ],
          "constraints": [
            "used:striking|used:cutting"
          ]
        },
        "place": {
          "types": [
            "place"
          ],
          "constraints": []
        },
        "result": {
          "types": [
            "town_place"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires owns agent material",
        "predicts built result"
      ]
    },
    "repair": {
      "line": 28,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:build|does:forge"
          ]
        },
        "theme": {
          "types": [
            "item"
          ],
          "constraints": []
        },
        "instrument": {
          "types": [
            "tool"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires broken theme",
        "predicts repaired theme"
      ]
    },
    "farm": {
      "line": 35,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:plough_field|does:harvest"
          ]
        },
        "instrument": {
          "types": [
            "tool"
          ],
          "constraints": [
            "used:farming|used:reap|used:plough_field|used:thresh"
          ]
        },
        "material": {
          "types": [
            "crop"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": [
            "used:farming"
          ]
        },
        "result": {
          "types": [
            "food"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires in_season material",
        "predicts grown_or_gathered material"
      ]
    },
    "herd": {
      "line": 44,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:herd|keeps:*"
          ]
        },
        "target": {
          "types": [
            "livestock",
            "bee"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": [
            "used:grazing"
          ]
        },
        "result": {
          "types": [
            "object"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts fed_and_kept target"
      ]
    },
    "gather": {
      "line": 51,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:forage"
          ]
        },
        "target": {
          "types": [
            "being"
          ],
          "constraints": []
        },
        "instrument": {
          "types": [
            "tool"
          ],
          "constraints": [
            "used:carry|used:cutting"
          ]
        },
        "place": {
          "types": [
            "place"
          ],
          "constraints": []
        },
        "result": {
          "types": [
            "object"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts gathered result"
      ]
    },
    "hunt": {
      "line": 59,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:hunt"
          ]
        },
        "target": {
          "types": [
            "creature"
          ],
          "constraints": [
            "danger:dangerous|danger:deadly|eats:plant"
          ]
        },
        "instrument": {
          "types": [
            "weapon",
            "tool",
            "pet"
          ],
          "constraints": [
            "used:hunt"
          ]
        },
        "place": {
          "types": [
            "region"
          ],
          "constraints": []
        },
        "result": {
          "types": [
            "object"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires alive target",
        "requires unwounded agent",
        "predicts dead target",
        "predicts meat_and_trophy result"
      ]
    },
    "fish": {
      "line": 70,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:go_fishing"
          ]
        },
        "target": {
          "types": [
            "fish"
          ],
          "constraints": []
        },
        "instrument": {
          "types": [
            "tool"
          ],
          "constraints": [
            "used:go_fishing"
          ]
        },
        "place": {
          "types": [
            "place"
          ],
          "constraints": [
            "made:water"
          ]
        },
        "result": {
          "types": [
            "fish_food"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts caught result"
      ]
    },
    "cut": {
      "line": 78,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:chop_wood"
          ]
        },
        "instrument": {
          "types": [
            "tool"
          ],
          "constraints": [
            "used:cutting"
          ]
        },
        "material": {
          "types": [
            "tree"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "region"
          ],
          "constraints": [
            "part:trees"
          ]
        },
        "result": {
          "types": [
            "wood"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts cut result"
      ]
    },
    "mine": {
      "line": 86,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:dig|does:cut_stone"
          ]
        },
        "instrument": {
          "types": [
            "tool"
          ],
          "constraints": [
            "used:dig|used:carve"
          ]
        },
        "place": {
          "types": [
            "region"
          ],
          "constraints": [
            "used:dig|used:stone"
          ]
        },
        "result": {
          "types": [
            "material"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts mined result"
      ]
    },
    "trade": {
      "line": 93,
      "roles": {
        "buyer": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "seller": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:sell|sells:*"
          ]
        },
        "theme": {
          "types": [
            "object"
          ],
          "constraints": []
        },
        "price": {
          "types": [
            "valuable"
          ],
          "constraints": [
            "used:pay"
          ]
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": [
            "used:trading"
          ]
        }
      },
      "rules": [
        "view buy buyer",
        "view sell seller",
        "requires owns buyer price",
        "requires owns seller theme",
        "requires consents buyer",
        "requires consents seller",
        "predicts transfer theme seller buyer",
        "predicts transfer price buyer seller"
      ]
    },
    "barter": {
      "line": 108,
      "roles": {
        "seller": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "partner": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "theme": {
          "types": [
            "object"
          ],
          "constraints": []
        },
        "consideration": {
          "types": [
            "object"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": []
        }
      },
      "rules": [
        "view barter seller",
        "requires owns seller theme",
        "requires owns partner consideration",
        "requires consents seller",
        "requires consents partner",
        "predicts transfer theme seller partner",
        "predicts transfer consideration partner seller"
      ]
    },
    "negotiation": {
      "line": 122,
      "roles": {
        "speaker": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "partner": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": []
        }
      },
      "rules": [
        "view haggle speaker",
        "requires consents speaker",
        "requires consents partner"
      ]
    },
    "give": {
      "line": 130,
      "roles": {
        "giver": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "receiver": {
          "types": [
            "being"
          ],
          "constraints": []
        },
        "theme": {
          "types": [
            "object"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires owns giver theme",
        "predicts transfer theme giver receiver"
      ]
    },
    "deliver": {
      "line": 137,
      "roles": {
        "carrier": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:carry"
          ]
        },
        "theme": {
          "types": [
            "object"
          ],
          "constraints": []
        },
        "receiver": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "place"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires owns carrier theme",
        "predicts at theme place"
      ]
    },
    "hire": {
      "line": 145,
      "roles": {
        "employer": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "worker": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "task": {
          "types": [
            "activity"
          ],
          "constraints": []
        },
        "wage": {
          "types": [
            "valuable"
          ],
          "constraints": [
            "used:pay"
          ]
        }
      },
      "rules": [
        "requires owns employer wage",
        "predicts owes worker task",
        "predicts owes employer wage"
      ]
    },
    "travel": {
      "line": 154,
      "roles": {
        "traveller": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "to": {
          "types": [
            "place"
          ],
          "constraints": []
        },
        "by": {
          "types": [
            "transport",
            "horse"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires accessible to",
        "predicts at traveller to"
      ]
    },
    "fight": {
      "line": 161,
      "roles": {
        "attacker": {
          "types": [
            "being"
          ],
          "constraints": []
        },
        "target": {
          "types": [
            "being"
          ],
          "constraints": [
            "danger:dangerous|danger:deadly"
          ]
        },
        "instrument": {
          "types": [
            "weapon",
            "armour"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts wounded_either attacker target"
      ]
    },
    "guard": {
      "line": 167,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:keep_guard"
          ]
        },
        "theme": {
          "types": [
            "place"
          ],
          "constraints": []
        },
        "instrument": {
          "types": [
            "weapon",
            "tool"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts safe theme"
      ]
    },
    "heal": {
      "line": 173,
      "roles": {
        "healer": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:heal"
          ]
        },
        "patient": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "instrument": {
          "types": [
            "medicine"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires sick_or_wounded patient",
        "predicts healthy patient"
      ]
    },
    "teach": {
      "line": 180,
      "roles": {
        "teacher": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:teach"
          ]
        },
        "learner": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "theme": {
          "types": [
            "idea"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts knows learner theme"
      ]
    },
    "tell": {
      "line": 186,
      "roles": {
        "speaker": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "hearer": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "topic": {
          "types": [
            "idea",
            "event"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts may_believe hearer topic"
      ]
    },
    "pray": {
      "line": 193,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:pray"
          ]
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": [
            "used:pray"
          ]
        },
        "theme": {
          "types": [
            "idea"
          ],
          "constraints": [
            "mood:holy"
          ]
        }
      },
      "rules": [
        "predicts calm agent"
      ]
    },
    "eat": {
      "line": 199,
      "roles": {
        "eater": {
          "types": [
            "being"
          ],
          "constraints": []
        },
        "theme": {
          "types": [
            "food"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": []
        }
      },
      "rules": [
        "requires owns eater theme",
        "predicts sated eater"
      ]
    },
    "rest": {
      "line": 206,
      "roles": {
        "agent": {
          "types": [
            "being"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": []
        },
        "instrument": {
          "types": [
            "household"
          ],
          "constraints": [
            "used:sleep|used:rest"
          ]
        }
      },
      "rules": [
        "predicts rested agent"
      ]
    },
    "bury": {
      "line": 212,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:bury"
          ]
        },
        "theme": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": [
            "used:bury"
          ]
        },
        "instrument": {
          "types": [
            "tool"
          ],
          "constraints": [
            "used:dig"
          ]
        }
      },
      "rules": [
        "requires dead theme",
        "predicts grave_dug place"
      ]
    },
    "marry": {
      "line": 220,
      "roles": {
        "bride": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "groom": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "officiant": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:pray"
          ]
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": [
            "used:pray"
          ]
        }
      },
      "rules": [
        "requires single bride",
        "requires single groom",
        "predicts married_to bride groom"
      ]
    },
    "steal": {
      "line": 229,
      "roles": {
        "thief": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:steal|does:rob"
          ]
        },
        "victim": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "theme": {
          "types": [
            "object"
          ],
          "constraints": [
            "value:precious|value:dear"
          ]
        }
      },
      "rules": [
        "requires unguarded theme",
        "predicts transfer theme victim thief",
        "predicts suspected thief"
      ]
    },
    "learn": {
      "line": 237,
      "roles": {
        "learner": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "theme": {
          "types": [
            "idea"
          ],
          "constraints": []
        },
        "instrument": {
          "types": [
            "writing"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts knows learner theme"
      ]
    },
    "celebrate": {
      "line": 243,
      "roles": {
        "people": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": []
        },
        "theme": {
          "types": [
            "event"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts happy people"
      ]
    },
    "write": {
      "line": 249,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:write"
          ]
        },
        "instrument": {
          "types": [
            "writing"
          ],
          "constraints": []
        },
        "result": {
          "types": [
            "writing"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts readable result"
      ]
    },
    "perform": {
      "line": 255,
      "roles": {
        "performer": {
          "types": [
            "person"
          ],
          "constraints": [
            "does:sing|does:tell_story"
          ]
        },
        "instrument": {
          "types": [
            "play_item"
          ],
          "constraints": [
            "used:music"
          ]
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": []
        },
        "audience": {
          "types": [
            "person"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts happy audience"
      ]
    },
    "wrong": {
      "line": 262,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "victim": {
          "types": [
            "person"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts remembers_wrong victim"
      ]
    },
    "see_to": {
      "line": 267,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "theme": {
          "types": [
            "clothing"
          ],
          "constraints": []
        },
        "instrument": {
          "types": [
            "tool"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "place"
          ],
          "constraints": []
        }
      },
      "rules": []
    },
    "run": {
      "line": 273,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "place": {
          "types": [
            "town_place"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts welcomes_guests place"
      ]
    },
    "help": {
      "line": 278,
      "roles": {
        "agent": {
          "types": [
            "person"
          ],
          "constraints": []
        },
        "receiver": {
          "types": [
            "being"
          ],
          "constraints": []
        },
        "task": {
          "types": [
            "activity"
          ],
          "constraints": []
        }
      },
      "rules": [
        "predicts grateful receiver"
      ]
    },
    "none": {
      "line": 285,
      "roles": {},
      "rules": []
    }
  },
  "views": {
    "Buy": {
      "family": "Exchange",
      "event": "Buy",
      "roles": {
        "agent": "buyer",
        "source": "seller",
        "theme": "goods",
        "amount": "price",
        "place": "site",
        "beneficiary": "beneficiary"
      },
      "line": 22
    },
    "Sell": {
      "family": "Exchange",
      "event": "Sell",
      "roles": {
        "agent": "seller",
        "recipient": "buyer",
        "theme": "goods",
        "amount": "price",
        "place": "site",
        "beneficiary": "beneficiary"
      },
      "line": 23
    },
    "Give": {
      "family": "Transfer",
      "event": "Give",
      "roles": {
        "agent": "giver",
        "recipient": "receiver",
        "theme": "goods",
        "place": "site"
      },
      "line": 42
    },
    "Lend": {
      "family": "Transfer",
      "event": "Lend",
      "roles": {
        "agent": "giver",
        "recipient": "receiver",
        "theme": "goods",
        "place": "site"
      },
      "line": 43
    },
    "Borrow": {
      "family": "Transfer",
      "event": "Borrow",
      "roles": {
        "agent": "receiver",
        "source": "giver",
        "theme": "goods",
        "place": "site"
      },
      "line": 44
    },
    "Quarrel": {
      "family": "Conflict",
      "event": "Quarrel",
      "roles": {
        "agent": "fighter",
        "patient": "opponent",
        "topic": "matter",
        "place": "site",
        "side": "side"
      },
      "line": 63
    },
    "Fight": {
      "family": "Conflict",
      "event": "Fight",
      "roles": {
        "agent": "fighter",
        "patient": "opponent",
        "topic": "matter",
        "instrument": "instrument",
        "place": "site",
        "side": "side"
      },
      "line": 64
    },
    "Attack": {
      "family": "Conflict",
      "event": "Attack",
      "roles": {
        "agent": "fighter",
        "patient": "opponent",
        "instrument": "instrument",
        "place": "site",
        "side": "side",
        "topic": "matter"
      },
      "line": 65
    },
    "Go": {
      "family": "Movement",
      "event": "Go",
      "roles": {
        "agent": "mover",
        "goal": "destination",
        "source": "origin"
      },
      "line": 101
    },
    "Come": {
      "family": "Movement",
      "event": "Come",
      "roles": {
        "agent": "mover",
        "goal": "destination",
        "source": "origin"
      },
      "line": 102
    },
    "Arrive": {
      "family": "Movement",
      "event": "Arrive",
      "roles": {
        "agent": "mover",
        "goal": "destination"
      },
      "line": 103
    },
    "Leave": {
      "family": "Movement",
      "event": "Leave",
      "roles": {
        "agent": "mover",
        "source": "origin"
      },
      "line": 104
    },
    "See": {
      "family": "Perception",
      "event": "See",
      "roles": {
        "agent": "perceiver",
        "theme": "object"
      },
      "line": 125
    },
    "Hear": {
      "family": "Perception",
      "event": "Hear",
      "roles": {
        "agent": "perceiver",
        "theme": "object"
      },
      "line": 126
    },
    "Meet": {
      "family": "Perception",
      "event": "Meet",
      "roles": {
        "agent": "perceiver",
        "patient": "other",
        "place": "site"
      },
      "line": 127
    },
    "Talk": {
      "family": "Perception",
      "event": "Talk",
      "roles": {
        "agent": "perceiver",
        "recipient": "other",
        "topic": "matter",
        "place": "site"
      },
      "line": 128
    },
    "Take": {
      "family": "Handling",
      "event": "Take",
      "roles": {
        "agent": "handler",
        "theme": "goods",
        "source": "holder"
      },
      "line": 153
    },
    "Store": {
      "family": "Handling",
      "event": "Store",
      "roles": {
        "agent": "handler",
        "theme": "goods",
        "place": "site"
      },
      "line": 154
    },
    "Open": {
      "family": "Handling",
      "event": "Open",
      "roles": {
        "agent": "handler",
        "theme": "goods"
      },
      "line": 155
    },
    "Find": {
      "family": "Handling",
      "event": "Find",
      "roles": {
        "agent": "handler",
        "theme": "goods",
        "place": "site"
      },
      "line": 156
    },
    "Lose": {
      "family": "Handling",
      "event": "Lose",
      "roles": {
        "agent": "handler",
        "theme": "goods",
        "place": "site"
      },
      "line": 157
    },
    "Bring": {
      "family": "Handling",
      "event": "Bring",
      "roles": {
        "agent": "handler",
        "theme": "goods",
        "goal": "site"
      },
      "line": 158
    },
    "Make": {
      "family": "Production",
      "event": "Make",
      "roles": {
        "agent": "maker",
        "theme": "thing",
        "source": "material",
        "instrument": "tool"
      },
      "line": 182
    },
    "Build": {
      "family": "Production",
      "event": "Build",
      "roles": {
        "agent": "maker",
        "theme": "thing",
        "place": "site"
      },
      "line": 183
    },
    "Labour": {
      "family": "Production",
      "event": "Labour",
      "roles": {
        "agent": "maker",
        "place": "site",
        "theme": "thing"
      },
      "line": 184
    },
    "Eat": {
      "family": "Care",
      "event": "Eat",
      "roles": {
        "agent": "doer",
        "theme": "food"
      },
      "line": 206
    },
    "Sleep": {
      "family": "Care",
      "event": "Sleep",
      "roles": {
        "agent": "doer",
        "place": "site"
      },
      "line": 207
    },
    "Aid": {
      "family": "Care",
      "event": "Aid",
      "roles": {
        "agent": "doer",
        "recipient": "helped",
        "topic": "matter"
      },
      "line": 208
    }
  },
  "attachments": [
    {
      "view": "Buy",
      "prep": "from",
      "kind": "person",
      "role": "seller",
      "line": 30
    },
    {
      "view": "Buy",
      "prep": "for",
      "kind": "money",
      "role": "price",
      "line": 31
    },
    {
      "view": "Buy",
      "prep": "for",
      "kind": "person",
      "role": "beneficiary",
      "line": 32
    },
    {
      "view": "Buy",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 33
    },
    {
      "view": "Buy",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 34
    },
    {
      "view": "Sell",
      "prep": "to",
      "kind": "person",
      "role": "buyer",
      "line": 35
    },
    {
      "view": "Sell",
      "prep": "for",
      "kind": "money",
      "role": "price",
      "line": 36
    },
    {
      "view": "Sell",
      "prep": "for",
      "kind": "person",
      "role": "beneficiary",
      "line": 37
    },
    {
      "view": "Sell",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 38
    },
    {
      "view": "Sell",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 39
    },
    {
      "view": "Give",
      "prep": "to",
      "kind": "person",
      "role": "receiver",
      "line": 51
    },
    {
      "view": "Give",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 52
    },
    {
      "view": "Give",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 53
    },
    {
      "view": "Lend",
      "prep": "to",
      "kind": "person",
      "role": "receiver",
      "line": 54
    },
    {
      "view": "Lend",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 55
    },
    {
      "view": "Lend",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 56
    },
    {
      "view": "Borrow",
      "prep": "from",
      "kind": "person",
      "role": "giver",
      "line": 57
    },
    {
      "view": "Borrow",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 58
    },
    {
      "view": "Borrow",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 59
    },
    {
      "view": "Quarrel",
      "prep": "with",
      "kind": "person",
      "role": "opponent",
      "line": 73
    },
    {
      "view": "Quarrel",
      "prep": "against",
      "kind": "person",
      "role": "opponent",
      "line": 74
    },
    {
      "view": "Quarrel",
      "prep": "over",
      "kind": "goods",
      "role": "matter",
      "line": 75
    },
    {
      "view": "Quarrel",
      "prep": "about",
      "kind": "goods",
      "role": "matter",
      "line": 76
    },
    {
      "view": "Quarrel",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 77
    },
    {
      "view": "Quarrel",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 78
    },
    {
      "view": "Quarrel",
      "prep": "for",
      "kind": "person",
      "role": "side",
      "line": 79
    },
    {
      "view": "Quarrel",
      "prep": "alongside",
      "kind": "person",
      "role": "side",
      "line": 80
    },
    {
      "view": "Fight",
      "prep": "against",
      "kind": "being",
      "role": "opponent",
      "line": 81
    },
    {
      "view": "Fight",
      "prep": "alongside",
      "kind": "person",
      "role": "side",
      "line": 82
    },
    {
      "view": "Fight",
      "prep": "for",
      "kind": "person",
      "role": "side",
      "line": 83
    },
    {
      "view": "Fight",
      "prep": "about",
      "kind": "goods",
      "role": "matter",
      "line": 84
    },
    {
      "view": "Fight",
      "prep": "over",
      "kind": "goods",
      "role": "matter",
      "line": 85
    },
    {
      "view": "Fight",
      "prep": "with",
      "kind": "goods",
      "role": "instrument",
      "line": 86
    },
    {
      "view": "Fight",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 87
    },
    {
      "view": "Fight",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 88
    },
    {
      "view": "Attack",
      "prep": "against",
      "kind": "being",
      "role": "opponent",
      "line": 89
    },
    {
      "view": "Attack",
      "prep": "with",
      "kind": "goods",
      "role": "instrument",
      "line": 90
    },
    {
      "view": "Attack",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 91
    },
    {
      "view": "Attack",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 92
    },
    {
      "view": "Attack",
      "prep": "for",
      "kind": "person",
      "role": "side",
      "line": 93
    },
    {
      "view": "Attack",
      "prep": "alongside",
      "kind": "person",
      "role": "side",
      "line": 94
    },
    {
      "view": "Attack",
      "prep": "over",
      "kind": "goods",
      "role": "matter",
      "line": 95
    },
    {
      "view": "Attack",
      "prep": "about",
      "kind": "goods",
      "role": "matter",
      "line": 96
    },
    {
      "view": "Go",
      "prep": "to",
      "kind": "place",
      "role": "destination",
      "line": 113
    },
    {
      "view": "Go",
      "prep": "from",
      "kind": "place",
      "role": "origin",
      "line": 114
    },
    {
      "view": "Come",
      "prep": "to",
      "kind": "place",
      "role": "destination",
      "line": 115
    },
    {
      "view": "Come",
      "prep": "from",
      "kind": "place",
      "role": "origin",
      "line": 116
    },
    {
      "view": "Arrive",
      "prep": "at",
      "kind": "place",
      "role": "destination",
      "line": 117
    },
    {
      "view": "Arrive",
      "prep": "in",
      "kind": "place",
      "role": "destination",
      "line": 118
    },
    {
      "view": "Leave",
      "prep": "from",
      "kind": "place",
      "role": "origin",
      "line": 119
    },
    {
      "view": "Meet",
      "prep": "with",
      "kind": "person",
      "role": "other",
      "line": 139
    },
    {
      "view": "Meet",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 140
    },
    {
      "view": "Meet",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 141
    },
    {
      "view": "Talk",
      "prep": "to",
      "kind": "person",
      "role": "other",
      "line": 142
    },
    {
      "view": "Talk",
      "prep": "with",
      "kind": "person",
      "role": "other",
      "line": 143
    },
    {
      "view": "Talk",
      "prep": "about",
      "kind": "goods",
      "role": "matter",
      "line": 144
    },
    {
      "view": "Talk",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 145
    },
    {
      "view": "Talk",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 146
    },
    {
      "view": "Take",
      "prep": "from",
      "kind": "person",
      "role": "holder",
      "line": 170
    },
    {
      "view": "Store",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 171
    },
    {
      "view": "Store",
      "prep": "on",
      "kind": "place",
      "role": "site",
      "line": 172
    },
    {
      "view": "Find",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 173
    },
    {
      "view": "Find",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 174
    },
    {
      "view": "Lose",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 175
    },
    {
      "view": "Lose",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 176
    },
    {
      "view": "Bring",
      "prep": "to",
      "kind": "place",
      "role": "site",
      "line": 177
    },
    {
      "view": "Make",
      "prep": "from",
      "kind": "goods",
      "role": "material",
      "line": 194
    },
    {
      "view": "Make",
      "prep": "with",
      "kind": "goods",
      "role": "tool",
      "line": 195
    },
    {
      "view": "Build",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 196
    },
    {
      "view": "Build",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 197
    },
    {
      "view": "Labour",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 198
    },
    {
      "view": "Labour",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 199
    },
    {
      "view": "Sleep",
      "prep": "in",
      "kind": "place",
      "role": "site",
      "line": 217
    },
    {
      "view": "Sleep",
      "prep": "at",
      "kind": "place",
      "role": "site",
      "line": 218
    },
    {
      "view": "Aid",
      "prep": "with",
      "kind": "goods",
      "role": "matter",
      "line": 219
    }
  ],
  "enums": [
    {
      "path": "crates/world/src/capabilities.rs",
      "type": "Object",
      "line": 16,
      "variants": [
        "Tree",
        "Bush",
        "Flowers",
        "Stone",
        "Door",
        "Chest",
        "Bed",
        "Chair",
        "Well",
        "Fire",
        "Table",
        "Fence",
        "Gate"
      ]
    },
    {
      "path": "crates/world/src/capabilities.rs",
      "type": "Action",
      "line": 51,
      "variants": [
        "Look",
        "Fell",
        "Pick",
        "Open",
        "Close",
        "Sleep",
        "Sit",
        "Drink",
        "Warm",
        "Put",
        "Take"
      ]
    },
    {
      "path": "crates/world/src/capabilities.rs",
      "type": "Change",
      "line": 165,
      "variants": [
        "None",
        "Fell",
        "Open",
        "Close",
        "Put",
        "Take"
      ]
    },
    {
      "path": "crates/world/src/things.rs",
      "type": "Operation",
      "line": 739,
      "variants": [
        "Drop",
        "Place",
        "Give",
        "Store",
        "Equip",
        "Use",
        "Consume",
        "Take"
      ]
    },
    {
      "path": "crates/world/src/things.rs",
      "type": "Reason",
      "line": 759,
      "variants": [
        "Missing",
        "NotHeld",
        "NotYours",
        "OutOfReach",
        "NoTaker",
        "NotAStore",
        "Closed",
        "Ruined",
        "TooFew",
        "NotUsable",
        "NotFood",
        "NotEquippable",
        "Refused"
      ]
    },
    {
      "path": "crates/world/src/terrain.rs",
      "type": "Edit",
      "line": 29,
      "variants": [
        "Fell",
        "Clear",
        "Road",
        "Block",
        "Plant",
        "Swing"
      ]
    },
    {
      "path": "crates/town/src/handle.rs",
      "type": "Deed",
      "line": 48,
      "variants": [
        "Examine",
        "Take",
        "Put",
        "Open",
        "Close",
        "Give"
      ]
    },
    {
      "path": "crates/town/src/handle.rs",
      "type": "Done",
      "line": 83,
      "variants": [
        "Examined",
        "Moved",
        "Opened",
        "Closed"
      ]
    },
    {
      "path": "crates/town/src/handle.rs",
      "type": "Why",
      "line": 59,
      "variants": [
        "NotSeen",
        "OutOfReach",
        "Missing",
        "NotYours",
        "Refused",
        "Closed"
      ]
    },
    {
      "path": "crates/town/src/ledger.rs",
      "type": "Recipe",
      "line": 31,
      "variants": [
        "Saw",
        "Mill",
        "Bake",
        "Stew"
      ]
    },
    {
      "path": "crates/town/src/ledger.rs",
      "type": "Entry",
      "line": 122,
      "variants": [
        "Init",
        "Pay",
        "Mint",
        "Sink",
        "Made",
        "Felled",
        "Eaten",
        "Spoiled",
        "Import",
        "Moved"
      ]
    },
    {
      "path": "crates/town/src/ledger.rs",
      "type": "No",
      "line": 138,
      "variants": [
        "Funds",
        "Missing",
        "NoTool",
        "NotYours",
        "Store",
        "Terrain"
      ]
    },
    {
      "path": "crates/town/src/reply.rs",
      "type": "Deed",
      "line": 29,
      "variants": [
        "Sell",
        "Lend",
        "Promise",
        "Support",
        "Leave",
        "TakeUp",
        "Accept",
        "TakeMeat",
        "Named"
      ]
    },
    {
      "path": "crates/overmind/src/op.rs",
      "type": "Op",
      "line": 31,
      "variants": [
        "Say",
        "Tell",
        "Believe",
        "Relate",
        "Tense",
        "Rumour",
        "Remember",
        "End",
        "Give",
        "Pay",
        "Use",
        "Practise",
        "Wound",
        "Take",
        "Store"
      ]
    },
    {
      "path": "crates/overmind/src/leader.rs",
      "type": "Deed",
      "line": 12,
      "variants": [
        "Bring",
        "Make",
        "Repair",
        "Find",
        "Guard"
      ]
    },
    {
      "path": "crates/overmind/src/leader.rs",
      "type": "Act",
      "line": 105,
      "variants": [
        "Publish",
        "Lapse",
        "Fail"
      ]
    },
    {
      "path": "crates/overmind/src/leader.rs",
      "type": "TaskState",
      "line": 51,
      "variants": [
        "Open",
        "Taken",
        "Done",
        "Failed",
        "Lapsed"
      ]
    },
    {
      "path": "crates/town/src/intent.rs",
      "type": "Intent",
      "line": 25,
      "variants": [
        "Tell",
        "Warn",
        "Avoid",
        "Ask",
        "Post",
        "Request",
        "Offer",
        "Nothing"
      ]
    },
    {
      "path": "crates/world/src/lib.rs",
      "type": "Activity",
      "line": 237,
      "variants": [
        "Sleep",
        "Home",
        "Work",
        "Meal",
        "Social",
        "Errand",
        "Worship"
      ]
    },
    {
      "path": "crates/sim/src/errand.rs",
      "type": "Goal",
      "line": 28,
      "variants": [
        "Place",
        "Person"
      ]
    },
    {
      "path": "crates/lingua/src/mcl/mod.rs",
      "type": "Act",
      "line": 75,
      "variants": [
        "Greet",
        "Farewell",
        "Thank",
        "Apologise",
        "Introduce",
        "Praise",
        "Comfort",
        "Tease",
        "Insult",
        "Exclaim",
        "Assert",
        "Report",
        "Confirm",
        "Deny",
        "Correct",
        "Warn",
        "Announce",
        "Doubt",
        "AskWh",
        "AskIf",
        "Clarify",
        "Request",
        "Order",
        "Permit",
        "Forbid",
        "Advise",
        "Invite",
        "Dismiss",
        "Threaten",
        "Insist",
        "Offer",
        "Promise",
        "Propose",
        "Accept",
        "Refuse",
        "Cancel",
        "NotUnderstood"
      ]
    },
    {
      "path": "crates/town/src/project.rs",
      "type": "Event",
      "line": 158,
      "variants": [
        "Proposed",
        "Pledged",
        "Refused",
        "Worked",
        "Stalled",
        "Resumed",
        "Done",
        "Abandoned",
        "Broke",
        "Lent",
        "Returned"
      ]
    },
    {
      "path": "crates/town/src/project.rs",
      "type": "State",
      "line": 83,
      "variants": [
        "Proposed",
        "Gathering",
        "Working",
        "Stalled",
        "Done",
        "Abandoned"
      ]
    },
    {
      "path": "crates/town/src/project.rs",
      "type": "Stall",
      "line": 94,
      "variants": [
        "NoTool",
        "NoWorkers",
        "Hungry",
        "Blocked"
      ]
    },
    {
      "path": "crates/town/src/report.rs",
      "type": "Act",
      "line": 51,
      "variants": [
        "Seek",
        "Go",
        "Avoid",
        "Review",
        "Asked",
        "Offered",
        "GaveUp",
        "Back",
        "TakeUp",
        "Answer",
        "Accept",
        "Done",
        "FoundOut"
      ]
    },
    {
      "path": "crates/town/src/report.rs",
      "type": "Answer",
      "line": 83,
      "variants": [
        "Agree",
        "Counter",
        "Decline",
        "Paid",
        "Lied",
        "Void"
      ]
    },
    {
      "path": "crates/town/src/admit.rs",
      "type": "Intent",
      "line": 143,
      "variants": [
        "Sincere",
        "Opinion",
        "Figurative",
        "Inference",
        "Deceive"
      ]
    },
    {
      "path": "crates/town/src/methods/mod.rs",
      "type": "What",
      "line": 79,
      "variants": [
        "Holds",
        "Stock",
        "Buy",
        "Ask",
        "Receive",
        "Make",
        "Facility",
        "Tool",
        "Input"
      ]
    },
    {
      "path": "crates/town/src/methods/mod.rs",
      "type": "Goal",
      "line": 34,
      "variants": [
        "Have"
      ]
    },
    {
      "path": "crates/town/src/methods/mod.rs",
      "type": "State",
      "line": 64,
      "variants": [
        "Holds",
        "Blocked",
        "Unknown"
      ]
    },
    {
      "path": "crates/town/src/methods/mod.rs",
      "type": "Why",
      "line": 40,
      "variants": [
        "NoCoins",
        "PriceUnknown",
        "NoStock",
        "NotAsked",
        "NotMyWork",
        "NoOven",
        "NoSource",
        "NoKind",
        "Cycle",
        "TooDeep",
        "OutOfBudget"
      ]
    }
  ],
  "inputs": {
    "docs/mcl-legend.tsv": "d25e959e52f26999775cd6287d9701422df0adc2318026a86f3094891c2d25ca",
    "world/packs/core/frames.txt": "130e787d5b1e7567a770eb675bb1086a496286145aae5321a0f690f31995f003",
    "world/packs/core/concepts/80-activities.txt": "2d4efc38574de6d05236bb653c462bd2d60a417731fb786049af76681e0b66ba",
    "world/packs/core/en/words.txt": "12d4c1c1a719bf5a5e8c71d035b2fb45a60e19d4f650d7fcd70dd9a2272d9bcf",
    "world/packs/demo/concepts/glass-and-ferry.txt": "e9c1a6d03f77f702e69c057c44bdd4bbb807100b953ae411d336b72181b314af",
    "world/packs/demo/en/words.txt": "9de7842f33cd6a097fa3c4d907139cbc7a282b6212e2a07326349e353c38582d",
    "world/packs/core/game.txt": "bbfb291093c4ef64909cf458e9bf433c3c8e28dc828693f5237453448ccf2d7b",
    "languages/en/families.txt": "86d483fd1fa68e3d8fa7f7f2d328ad7bcf57e3a5043e9f9e4171d24da57744d7",
    "crates/world/src/capabilities.rs": "4ee76e03d50039ddacfd4bbd364e0d47d5160eaf98dcd95d1824195ed63a7680",
    "crates/world/src/things.rs": "3709c065dbb0f55d58a7892e6d572ae28c4010520397b0b39b1a6ae6c33c1166",
    "crates/world/src/terrain.rs": "e5bcc8bae132eca8a0e20136021bd8c1b81db003ee43bdc39972e154e281c262",
    "crates/town/src/handle.rs": "7bf480950939c6ecee62f821ba8acbb14c44d4c7aed54e78d55d624e0e5b294a",
    "crates/town/src/ledger.rs": "02847b490e9f84df4df806262129daee525ba97d18770d44970154a98b31720e",
    "crates/town/src/reply.rs": "409158cfa51c193f2d0925d0cf436fb73d842e02236d67b37df07e4b2230ca7e",
    "crates/overmind/src/op.rs": "7fb54abb1ca50ad758c17a0c2bd66930e8d246d86889e5dc1c32c734da86f944",
    "crates/overmind/src/leader.rs": "aa161808a31e9ea3b7094736ee6a6e5c657fb71e4041da0bebdcf5cc6fd07d06",
    "crates/town/src/intent.rs": "b8c1475a4b6fb1c3b6df7ec0307b33b96a25aba616666054c4008d5b92ff1ede",
    "crates/world/src/lib.rs": "9b839819c9947eb6a64b86664d20e2d8f9a53617bc761ceac211eb6595f49f6a",
    "crates/sim/src/errand.rs": "3e410e25dd630eb2624947e9f2d1afa7bb069492a3ff20a42a21cdc268dbc2c2",
    "crates/lingua/src/mcl/mod.rs": "63afa5340c413417a405b102e6698f9dc931f3b9f4f5baf94b0f9a911c45a255",
    "crates/town/src/project.rs": "8f546aadd2c949da371cf2d326801a0845dcadd700463a0845681f362ebf01ec",
    "crates/town/src/report.rs": "786c1bb2a31094f3ac086807217c7dbf3a1b7aaa9ebc1f927fbd9682931b6891",
    "crates/town/src/admit.rs": "25c67d08d10dfb34d12e0cc57dc354a8a4bb29b6c0eda6909102e70054890842",
    "crates/town/src/methods/mod.rs": "37fcb138d8cd2c2ce06da4c86d4bf3cc03394721954eaceeead21bb72ae1c504"
  }
}
~~~~~~
<!-- END catalog.json -->

### check.py

<!-- BEGIN check.py 2735 lf f214b39bd6162f2b8d601f2d46cb88c79d4c286b81616fe3f006e72500426bca -->
~~~~~~python
"""Validate the static catalog and compare normalized observations for a frozen case set."""
import argparse, json,copy,sys
from pathlib import Path
from inventory import validate
here=Path(__file__).resolve().parent
def load(s):return json.loads((here/s).read_text(encoding="utf-8"))
def index(rows):
    by={}
    for row in rows:
        k=row['id']
        if k in by:raise ValueError('duplicate: '+k)
        by[k]=row
    return by
def compare(cases,actual):
    errors=[]
    for k in sorted(actual.keys()-cases.keys()):errors.append(k+' unexpected case')
    for k,t in cases.items():
        got=actual.get(k)
        if not got:
            errors.append(k+' missing observation');continue
        if not isinstance(got.get('trace'),str) or not got['trace'].strip():errors.append(k+' missing trace reference')
        for field,want in t['expect'].items():
            if field not in got or type(got[field])!=type(want) or got[field]!=want:
                errors.append(f"{k}.{field}: expected {want!r}, observed {got.get(field,'<missing>')!r}")
    return errors
def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('--actual',type=Path)
    opt=parser.parse_args()
    d=load('catalog.json');validate(d)
    tests=index(load('cases.json'))
    if opt.actual:
        actual=index(json.loads(opt.actual.read_text(encoding='utf-8-sig')))
        errors=compare(tests,actual)
        print('cases',len(tests),'observations',len(actual),'errors',len(errors))
        for err in errors:print(err)
        return int(bool(errors))
    synthetic={k:dict(id=k,trace='synthetic',**v['expect']) for k,v in tests.items()}
    if compare(tests,synthetic):raise ValueError('self-control failed')
    n=0
    for k,t in tests.items():
        for field in t['expect']:
            bad=copy.deepcopy(synthetic)
            del bad[k][field]
            if not compare(tests,bad):raise ValueError('undetected omitted field')
            n+=1
        bad=copy.deepcopy(synthetic);bad[k]['meaning']='WRONG'
        if not compare(tests,bad):raise ValueError('undetected wrong meaning')
        n+=1
    for mutate in [lambda x:x['activities']['steal'].update(frame='absent'),lambda x:x['views']['Buy']['roles'].pop('beneficiary'),lambda x:x['frames']['trade']['rules'].append('requires owns invalid price'),lambda x:x['events']['Steal']['activities'].clear()]:
        bad=copy.deepcopy(d);mutate(bad)
        try:validate(bad)
        except (KeyError,ValueError):pass
        else:raise ValueError('undetected catalog mutation')
    print(f'SELF-TEST ONLY: {len(tests)} cases, {n} rejected observation mutations, 4 rejected catalog mutations. No game executed.')
    return 0
if __name__=='__main__':sys.exit(main())

~~~~~~
<!-- END check.py -->

### checker8.diff

<!-- BEGIN checker8.diff 1903 lf dc2f2692e4367770fe21f5a4a95df161d928ce1e55256f524b1c7f8d50c51481 -->
~~~~~~diff
--- a/scripts/check-talk.py
+++ b/scripts/check-talk.py
@@ -387,16 +387,14 @@
         words = " / ".join(text for _, text in spoken)
         fields["speaker"] = " / ".join(dict.fromkeys(who for who, _ in spoken))
         issue = ""
+        failures = check_directives(case, i, words, fields, duplicate_fields)
         if silent:
             # The line was given so that no answer comes: silence is right, and an answer is the issue.
             issue = "" if not words or "(info) no reply" in turn else "answered where silence was due"
         elif not words or "(info) no reply" in turn:
             issue = "silence"
-        else:
-            failures = check_directives(case, i, words, fields, duplicate_fields)
-            if failures:
-                issue = "; ".join(dict.fromkeys(failures))
-            elif re.search(r"quarrelled (?!with\b)[A-Z]|^Do you want the .+\?$|^Which one\?$"
+        elif not failures:
+            if re.search(r"quarrelled (?!with\b)[A-Z]|^Do you want the .+\?$|^Which one\?$"
                            r"|Say it another way|Which word\?|I lost you there|What do you mean, ", words):
                 issue = "review wording"
             elif re.search(r"lend you (\d+) coins? because I have (\d+) coins?", words, re.I):
@@ -406,8 +404,10 @@
         if i in case["distinct"]:
             report = re.sub(r"^(?:(?:well|er|as I said|like I said), )+", "", words, flags=re.I).casefold()
             if report in reports:
-                issue = "repeated report"
+                issue = "; ".join(filter(None, (issue, "repeated report")))
             reports.add(report)
+        if failures:
+            issue = "; ".join(filter(None, (issue, *dict.fromkeys(failures))))
         absent = unobserved(case, i, fields, duplicate_fields)
         if absent:
             issue = "; ".join(filter(None, (issue, "Unobserved " + ", ".join(absent))))

~~~~~~
<!-- END checker8.diff -->

### evidence.py

<!-- BEGIN evidence.py 2413 lf 106aa631cefb21a5397cab9193d892c29e38bb4607942f98da770f0479f6f66d -->
~~~~~~python
"""Validate the evidence envelope. Semantic judgments require independent review."""
import json, sys, hashlib
from pathlib import Path
from collections import Counter
here=Path(__file__).resolve().parent
def read(p):
    return json.loads(p.read_text(encoding="utf-8-sig"))
def unique(items):
    if len(set(items))!=len(items): raise ValueError("duplicate ID")
    return set(items)
def validate(root):
    manifest=read(root/"plan.json")
    rows=read(root/"results.json")
    ids=unique(manifest["ids"])
    required={r["id"] for r in read(here/"cases.json")}|{f"T{i:02}" for i in range(1,25)}
    if required-ids: raise ValueError(sorted(required-ids))
    got=unique([r["id"] for r in rows])
    if ids!=got: raise ValueError(sorted(ids^got))
    if not manifest["build"] or not manifest["profile"]: raise ValueError("missing build/profile")
    for row in rows:
        k=row["id"]
        status=row["status"]
        if status not in ("PASS","FAIL","PARTIAL","UNVERIFIED"):raise ValueError(k)
        if not row["reason"].strip():raise ValueError(k+" no reason")
        if status=="UNVERIFIED": continue
        f=(root/row["trace"]).resolve()
        if root.resolve() not in f.parents or not f.is_file() or not f.stat().st_size:raise ValueError(k+" missing trace")
        if hashlib.sha256(f.read_bytes()).hexdigest()!=row["sha256"]:raise ValueError(k+" trace changed")
        t=read(f)
        for key in ("build","profile"):
            if t[key]!=manifest[key]:raise ValueError(k+" "+key)
        if t["id"]!=k or not isinstance(t["steps"],list) or not t["steps"]:raise ValueError(k+" incomplete")
        if status=="PASS":
            for step in t["steps"]:
                for key in ("input","before","after","decision","evidence","verdict"):
                    v=step.get(key)
                    if not v or str(v).strip().lower() in ("unobserved","unknown","-","none"):raise ValueError(k+" "+key)
                if step["verdict"]!="PASS":raise ValueError(k+" conflicting step")
            if row.get("critical_errors")!=0 or type(row["critical_errors"]) is not int:raise ValueError(k+" critical errors")
    result=Counter(r["status"] for r in rows)
    print("Evidence envelope only",dict(result))
    return int(result["PASS"]!=len(ids))
if __name__=="__main__":
    if len(sys.argv)!=2:raise SystemExit("python evidence.py RUN_DIRECTORY")
    sys.exit(validate(Path(sys.argv[1])))

~~~~~~
<!-- END evidence.py -->

### inventory.py

<!-- BEGIN inventory.py 7152 lf 4573cce7b3931e885cd435d015760a16b0d74f3111eaa7846b75e2e6b9100d18 -->
~~~~~~python
"""Offline inspection of the UnKnow export format as of e861d90. Python 3.10+."""
import argparse, re, json, zipfile, hashlib
from pathlib import Path
from collections import Counter

def source(root):
    if root.is_dir():
        return lambda f:(root/f).read_text(encoding='utf-8-sig')
    if root.suffix.lower()=='.zip':
        with zipfile.ZipFile(root) as z:
            s=z.read('concat.txt').decode('utf-8-sig')
    else:
        s=root.read_text(encoding='utf-8-sig')
    data={}
    for _,path,txt in re.findall(r'^<<<(FILE|EXTRA_FILE) path="([^"]+)" [^\n]+\n(.*?)^<<<END_\1>>>',s.replace('\r\n','\n'),re.M|re.S):
        if path in data: raise ValueError('duplicate file '+path)
        data[path]=txt
    return data.__getitem__

def build(src):
    hashes={}
    def read(f):
        data=src(f).replace('\r\n','\n').rstrip('\n')
        hashes[f]=hashlib.sha256(data.encode()).hexdigest()
        return data
    def rows(f):
        return [(i,s.split('#')[0].rstrip()) for i,s in enumerate(read(f).splitlines(),1) if s.split('#')[0].strip()]
    legend={}
    for i,line in enumerate(read('docs/mcl-legend.tsv').splitlines()[1:]):
        name,kind,signature,joins=line.split('\t')
        if name in legend: raise ValueError('duplicate '+name)
        legend[name]=dict(id=i,kind=kind,signature=signature,joins=joins)
    frames={}; acts={};lex={};views={};attachments=[];inventory=[]
    for i,s in rows('world/packs/core/frames.txt'):
        if s.startswith('frame '):
            key=s.split()[1]
            if key in frames: raise ValueError(key)
            frame=frames[key]=dict(line=i,roles={},rules=[])
        elif s.startswith('  role '):
            _,r,t,*more=s.split()
            if r in frame['roles']: raise ValueError(r)
            frame['roles'][r]=dict(types=t.split('|'),constraints=more)
        elif s.startswith('  '):frame['rules'].append(s.strip())
    for pack,file in [('core','80-activities.txt'),('demo','glass-and-ferry.txt')]:
        path='world/packs/'+pack+'/'
        for i,s in rows(path+'concepts/'+file):
            if not s.startswith(' '):
                node=dict(pack=pack,origin=file,line=i,defaults={},legend=[],events=[])
                key=s
            elif s.startswith('  is: '):node['parent']=s.split()[1]
            elif s.startswith('  frame: '):
                if key in acts:raise ValueError(key)
                node['frame']=s.split()[1];acts[key]=node
            elif s.startswith('    '):
                r,t=s.strip().split(': ',1);node['defaults'][r]=t
        for i,s in rows(path+'en/words.txt'):
            if s.startswith('v '):
                w,c=s[1:].strip().split(' = ');lex.setdefault(c,[]).append(w)
    if set(acts)!=set(lex):raise ValueError('Review new or inherited activity sources '+str(set(acts)^set(lex)))
    for k,node in acts.items():node['verbs']=lex[k]
    for i,s in rows('world/packs/core/game.txt'):
        if s.startswith('legend '):
            name,k=s[7:].split(' = ')
            if k in acts:
                acts[k]['legend'].append(name)
                if legend[name]['kind']=='event':acts[k]['events'].append(name)
    for i,s in rows('languages/en/families.txt'):
        w=s.split()
        if w[0]=='view':
            views[w[1]]=dict(family=w[3],event=w[5],roles=dict(x.split('=') for x in w[6:]),line=i)
        elif w[0]=='attach':
            _,view,prep,kind,role=w;attachments.append(dict(view=view,prep=prep,kind=kind,role=role,line=i))
    ev={k:dict(**e,activities=[a for a,d in acts.items() if k in d['events']],views=[n for n,w in views.items() if w['event']==k]) for k,e in legend.items() if e['kind']=='event'}
    for k,d in acts.items():d['views']=[v for n in d['events'] for v in ev[n]['views']]
    enums={'world/src/capabilities':'Object Action Change','world/src/things':'Operation Reason','world/src/terrain':'Edit','town/src/handle':'Deed Done Why','town/src/ledger':'Recipe Entry No','town/src/reply':'Deed','overmind/src/op':'Op','overmind/src/leader':'Deed Act TaskState','town/src/intent':'Intent','world/src/lib':'Activity','sim/src/errand':'Goal','lingua/src/mcl/mod':'Act','town/src/project':'Event State Stall','town/src/report':'Act Answer','town/src/admit':'Intent','town/src/methods/mod':'What Goal State Why'}
    for module,types in enums.items():
        path='crates/'+module+'.rs';txt=read(path)
        for t in types.split():
            b=re.search(r'(?m)^pub(?:\(crate\))? enum '+t+r' \{([\s\S]*?)^\}',txt)
            if not b: raise ValueError('check enum '+path+' '+t)
            body=re.sub(r'//[^\n]*','',b[1])
            flat=re.sub(r'\{[^{}]*\}|\([^()]*\)','',body)
            variants=[x.strip() for x in flat.split(',') if x.strip()]
            if not all(re.fullmatch('[A-Z]\\w*',v) for v in variants):raise ValueError((t,variants))
            inventory.append(dict(path=path,type=t,line=txt[:b.start()].count('\n')+1,variants=variants))
    return dict(schema=1,scope='core + demo, explicit frames, direct legend event mappings, selected enums',activities=acts,events=ev,frames=frames,views=views,attachments=attachments,enums=inventory,inputs=hashes)

def validate(d):
    def require(ok,label):
        if not ok: raise ValueError(label)
    for k,a in d['activities'].items():
        require(a['frame'] in d['frames'],k+' frame')
        require(set(a['defaults'])<=set(d['frames'][a['frame']]['roles']),k+' defaults')
        for e in a['events']:require(e in d['events'] and k in d['events'][e]['activities'],k+' event')
    for k,e in d['events'].items():
        for a in e['activities']:require(k in d['activities'][a]['events'],k+' activity')
    for k,v in d['views'].items():require(v['event'] in d['events'],k+' event')
    for b in d['attachments']:require(b['role'] in d['views'][b['view']]['roles'].values(),str(b))
    for k,f in d['frames'].items():
        for row in f['rules']:
            x=row.split()
            if x[0] in ('requires','predicts','view'):
                require(set(x[2:])<=set(f['roles']),k+' unknown role '+row)
    print({k:len(d[k]) for k in ('activities','frames','events','views','attachments','enums')})
    print('activity -> direct event -> view',sum(bool(a['events']) for a in d['activities'].values()),sum(bool(a['views']) for a in d['activities'].values()))
    print('families',Counter(a['parent'] for a in d['activities'].values()))
if __name__=='__main__':
    p=argparse.ArgumentParser();p.add_argument('source',type=Path);p.add_argument('--out',type=Path);p.add_argument('--compare',type=Path);a=p.parse_args()
    d=build(source(a.source));validate(d)
    if a.out:
        with a.out.open('x',encoding='utf-8') as f:json.dump(d,f,ensure_ascii=False,indent=2)
    if a.compare:
        ref=json.loads(a.compare.read_text(encoding='utf-8'))
        for k in ['activities','events','views','frames','inputs']:
            old,new=ref[k],d[k]
            print(k,'added',sorted(new.keys()-old.keys()),'removed',sorted(old.keys()-new.keys()),'changed',sorted(n for n in new.keys()&old.keys() if new[n]!=old[n]))
        if ref!=d:raise SystemExit('Inventory differs. Review before updating the reference.')

~~~~~~
<!-- END inventory.py -->

### probe8.py

<!-- BEGIN probe8.py 3255 lf f9c0517aad7ab88d034419cfd29da730908ad804864ea776686d999157b4a146 -->
~~~~~~python
"""Run from the root of UnKnow. The engine is simulated. Uses the repository checker unchanged."""
import runpy
from pathlib import Path
from unittest.mock import patch
from tempfile import TemporaryDirectory
from subprocess import CompletedProcess

api = runpy.run_path("scripts/check-talk.py")
suite = api["cases"](api["EXCHANGE"].read_text(encoding="utf-8-sig"), exchange=True)
def probe(case_id, checks):
    case = suite[case_id]
    sections = ["> " + cmd + "\n" for cmd in api["setup_lines"](case)]
    count = 0
    for kind, cmd, line, silent in case["steps"]:
        sections.append("> " + cmd + "\n")
        if kind == "state":
            continue
        count += 1
        fields = dict(choice_schema="1", change="none", counterpart="none", obligations="none", deeds="none",
                      reader="turn", chosen="none", reply="none")
        fields.update(checks.get(count, {}))
        sections.append("  (info) no reply\n" if silent else "Wina: I don't know.\n")
        sections.append("> /why\n" + "".join(f"  {k}: {v}\n" for k,v in fields.items()))
        sections.append(f"> /parse {line}\n  (info) construction: none\n  (info) verdict: none\n  (info) message: none\n")
    output = CompletedProcess([], 0, "".join(sections).encode(), b"")
    with TemporaryDirectory() as tmp, patch("subprocess.run", return_value=output):
        _, rows = api["run"](case, "fake-engine", Path(tmp))
    return [(r['turn'],r['issue'],r['evidence']) for r in rows]

def msg(act, nodes):
    return f"mcl1 {act} sp:speaker ad:addressee c:Sure s:None | {nodes}"

for field, value in [("deeds","applied sell thing=3 qty=1 coins=3"),("change","coins -3"),
                     ("counterpart","resident coins +3"),("obligations","promise +1")]:
    for case in ["w18a", "w18b"]:
        print(case, field, probe(case, {1:{field:value}}))
wrong = msg("AskIf","n0 Ev Buy agent:n1 theme:n2 source:n3 | n1 En speaker | n2 En D Bread | n3 En addressee")
reply = msg("Assert","n0 Ev Buy agent:n1 theme:n2 | n1 En speaker | n2 En D Bread")
print("x12 no chosen", probe("x12", {}))
print("x13 negated inner event", probe("x13",{1:dict(chosen=msg("Assert","n0 Ev Say agent:n1 topic:n2 | n1 En speaker | n2 Ev Steal agent:n3 theme:n4 source:n5 neg | n3 En unknown | n4 En unknown | n5 En unknown"))}))
print("x14 no Say", probe("x14",{1:dict(chosen=msg("Assert","n0 Ev Steal agent:n1 theme:n2 source:n3 neg | n1 En unknown | n2 En unknown | n3 En unknown"))}))
print("x15 only Buy",probe("x15",{1:dict(chosen=wrong)}))
for case in ("w08","w09","w05"):
    print(case,"speaker buys",probe(case,{1:dict(chosen=wrong,reply=reply),2:dict(chosen=wrong,reply=reply)}))

# Compare each mutated row to its own baseline, ignoring unrelated wording issues.
def coverage():
    missed = []
    total = 0
    for name, case in suite.items():
        clean = probe(name, {})
        for turn, issue, _ in clean:
            for field in ("deeds", "change", "counterpart", "obligations"):
                total += 1
                observed = probe(name, {turn:{field:"applied"}})[turn-1][1]
                if observed == issue:
                    missed.append((name, turn, field))
    print("mutations",total,"detected",total-len(missed),"missed",missed)
coverage()

~~~~~~
<!-- END probe8.py -->
