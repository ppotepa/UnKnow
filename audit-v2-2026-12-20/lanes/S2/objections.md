# S2a objections to criteria.json (recorded, not applied; criteria stay frozen)

Written at Phase 2 setup, before any measurement run.

1. Setups are prose. Many `setup` strings name people (A=Bran, X=Bread, Ada, John, Wina as B) that the lab cannot create by name: `/add SEL` only takes existing people. The driver runs the default scene (seed 1, profile full, /cast keeper = Wina Drayley). Cases whose setup names an absent person are marked UNREALISED in fixtures/cases.json (setup_map). Ask S4 for a setup language or accept UNVERIFIED for those.
2. Expected meanings with no MCL node (Try, Walk, Rob, Accidental, Loan, Exchange, Owe as creditor, Deliver, Contrast, Repair, Believes-as-certainty) cannot be matched by string equality. Their cause should be data-gap by COMMON §6, decided before the run, not after.
3. C03 expects `Ambiguous(FightOpponent,FightAlly)`: that is a tie of two turns (turn.rs:195), not an MCL node. The comparator needs the verdict `several` plus both readings.
4. C09 expects scope Quoted in MCL text; scope is not printed in /why (only operators Says/AsksWhether/If witness scope). Expected field should name the operator, not the scope.
5. W02 expects `occupation: Shopkeeper`; the keeper's trade word in the lab is `keeper` (disc1.txt). Wording only: accept either, state which.
6. B12 and B13 are owned by S3 in criteria.json but are listed in the S2 packet. S2a runs them as part of the Wina dialogue and the mandatory pairs; results are shared, not duplicated.
7. Wina states "pocket-only goods" and "need to buy with no money" have no lab command (`/coins` and `/stock` set the keeper's purse and store, not the speaker's). WINA-6 uses /hunger for need. The pocket state is UNVERIFIED.
8. T02b (grain control) and T01 subtrials are taken from the exchange fixture (x04, w05); T01c needs the speaker's purse, not settable: UNVERIFIED for the purse part.
9. (Phase 2 setup update) No resident named Ada, John or Bran exists in seeds 1-40 (lanes/S2/smoke/discovery). Cases whose setup names them are NOT STAGEABLE; this covers S08, S10, S12, B01-B06, C03, C04, C06, C09, T14a/b, T16a and the pairs P05-P07. The criteria should name a seed that has them, or accept UNVERIFIED with cause harness/data-gap.
