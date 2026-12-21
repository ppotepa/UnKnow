# Gameplay wave G (2026-12-21): plan do akceptacji

Źródło: recenzja "Gameplay, Interaction & World Affordances" (G01-G25). Ta runda: G01-G10, G18, G21. Reszta (G11-G17, G19-G20, G22-G25) to następna runda.
Pliki: `COMMON.md` (zasady), `CONTRACTS.md` (interfejsy C1-C7, napisane z odczytanych typów), `S.md`, `G.md`, `L.md` (batche). Brak buildów i testów (zakaz właściciela); agenci piszą kod i testy "written, not run".

## Co już istnieje (nie budować drugi raz)
- `town/commitment.rs` (Offer, escrow, settle) i `ledger`; `town/request.rs` (Request, backers, terms, weigh); `overmind/leader.rs` (Task, Taken/Open); `town/shift.rs` (zmiana zimowa); `town/board.rs` (Note, Source, Section).
- `overmind/trade.rs`: ask/bid/give_way/Deal (count jest, UI zawsze daje 1). `app-game/shop.rs`: wares/bids/deal_for. Stan handlu = `Conversation{trade, stage, deal}`.
- Prawy przycisk: `pointer/route.rs::menu_rows`, `Act{Look,Chat,Do}`. Obiekty mają już tabelę `world::capabilities` (13 obiektów); ludzie nie.
- Ikony dziś: `pane::icon` to szum 8x8 z ziarna, `Painter::bits` 1-bit. Monety brak.
- Lingua ma już `trade_tests.rs`, `moves/lookup.rs` (wares, lot_bid, high_price), `phrase::say_trade`.
- Przedmiotów jest tylko 10 (`world::Item`).

## Graf zależności
```
B0 (lead): COMMON + CONTRACTS  ──────────────────────────────┐
Fala 1 (równolegle, bez zależności między agentami)           │
  S1 interaction+oferta ─┐   G1 ikony ─ G2 widgety ─ G3 okno handlu (makieta danych)
  S2 opportunity (proj.) ├─►  L1 audyt zdań ─ L2 luki (organicznie)
  S3 Lot/Haggle/settle  ─┘
        ▼  lead czyta diffy, scala listę zmian interfejsów
Fala 2
  S4 stan ofert, konkurencja, historia (ruszy hashe)
  G4 okno ↔ S1+S3 ; G5 tablica ↔ S2 ; G6 menu ↔ S1
  L3 most zdanie→stan ; L4 testy integracyjne (okno vs zdanie)
        ▼
Lead: kompilacja po "sprawdź", gate -Fast/-Full, UPDATE_GOLDEN raz, docs, commit
```

## Podział na 3 agentów Sonnet medium
| Agent | Batche | Własność | Efekt |
|---|---|---|---|
| S | S1, S2, S3 → S4 | town (nowe: interaction, opportunity, commerce), overmind/trade.rs, kernel::CityId | dane i reguły: capabilities, widoczność, oferta publiczna, jedno ID zlecenia, partie/targowanie/rozliczenie, historia |
| G | G1, G2, G3 → G4, G5, G6 | pane (icons, widgets), app-game (okno handlu, tablica, menu, shop, converse) | IconId + moneta, widżety, okno handlu, karty tablicy, menu NPC |
| L | L1, L2 → L3, L4 | lingua, phrase, town/speech+answers+hear, organic_talk.rs, qa_tests/gameplay.rs | te same akty po angielsku, most do wspólnego stanu, testy okno-vs-zdanie |

Granica: S nie dotyka speech/answers (L), G nie dotyka organic_talk.rs i qa_tests/gameplay.rs (L). Jedyna dozwolona cudza edycja: dopisana linia `mod x;`.

## Co zmieniłem względem propozycji z recenzji (i dlaczego)
1. Nie powstaje 5 podkatalogów `town/commerce/*` i `town/opportunities/*`: 3 pliki, bo istnieją commitment/request/leader (reguła repo: mało, małe).
2. `Opportunity` w fali 1 to **projekcja** istniejących źródeł (bez nowego stanu, bez ruchu hashy). Nowy stan (oferty mówione, konkurencja, historia) dopiero w S4, z `hash_into`.
3. `TradeSession` = istniejące `Conversation.deal` + nowy `Haggle`; okno, menu i zdanie zmieniają ten sam stan.
4. `InteractionKind` ograniczone do 8 rodzajów, które da się dziś wykonać; Reserve/Borrow/Service/ReportIncident zarezerwowane na kolejną rundę.
5. Ikony: ręcznie rysowane tabele bitów (8/12/16 px, dwie warstwy: obrys i wypełnienie), bo `Painter` ma tylko 1-bit; moneta = dwie warstwy w dwóch kolorach.
6. Targowanie całkowitoliczbowe (`Haggle`: ask, floor, patience), z czynnikami już obecnymi w `ask/bid` plus rabat ilościowy.
7. "Zarezerwowany" towar: funkcja `reserved()` (dziś 0, a 1 dla jedzenia u keepera z domem) i `public_offer` pokazuje tylko resztę.

## Ryzyka
- Wszystko bez kompilacji: pewne są błędy typów po fali 1. Dlatego fala 2 startuje dopiero po mojej lekturze diffów, a kompilacja po Twoim "sprawdź".
- Ruch hashy: S4 (nowe pola w `Life`). Fala 1 ma nie ruszać hashy; raport każdego agenta to potwierdza.
- Wykonanie `Deal` z `count>1` i partii: S3 ma to opisać w raporcie przed G4. Jeśli egzekutor wspiera tylko 1 sztukę, G4 zostaje wstrzymane do poprawki S.
- Most zdanie→stan (L3) żyje w `app-game/game/organic_talk.rs`; jeśli to nie to miejsce, L zgłasza.
- Zimowy rejestr pracy: dziś Jobs bez rejestru nic nie daje; S2 tego nie naprawia, tylko ujednolica widok. Realne dodawanie pracy to S4.

## Decyzje właściciela (domyślne w nawiasie)
1. Zakres rundy: G01-G10, G18, G21 (tak).
2. Fala 1 bez kompilacji, kompilacja po "sprawdź" (tak).
3. Praca na `main` bez worktree, lead commituje (tak; AGENTS.md mówi worktree, memory v4 mówi main: potrzebne Twoje słowo).
4. Niezacommitowany `lingua/src/english/turns/links.rs` przed startem L: zacommitować czy odłożyć (zacommitować).
5. `reserved()` dla jedzenia = 1 przy keeperze z domem (tak, zmienna do strojenia).
6. Zakup "Alt" pokazuje znaczniki tylko wiedzy gracza (tak).
Start: po "go" uruchamiam fale 1 (S, G, L równolegle).

Wykonano 0% implementacji (zostało 100%); przygotowanie planu 100%.
