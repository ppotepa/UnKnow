# CHANGES in heldout/ (S2b, consistency pass, 2026-12-20)

Every row whose sentence, expected meaning, allowed alternatives or expected_roles changed in this pass. Old and new are the sentence (column sentence) unless noted.

Source of the old values: inputs.tsv before the pass (backup in lanes/S2/inputs-before-consistency.bak). Rows R1 (G005, G011, G017, G023, G029, the pronoun fix) were changed earlier and are listed in README.md.

| id | old sentence | new sentence | columns changed | reason |
|---|---|---|---|---|
| G027 | No, I meant John purchases wool at the mill. | No, I meant John purchased wool at the mill. | sentence | R3: roles event = meaning's event |
| G057 | No, I meant Bran gives flour to the miller. | No, I meant Bran gave flour to the miller. | sentence | R3: roles event = meaning's event |
| G058 | No, I meant I give wool at the mill. | No, I meant Bran gives flour to the miller. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G059 | No, I meant Ada borrows the cart at the mill. | No, I meant I give wool at the mill. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G060 | No, I meant the miller borrows bread at the shop. | No, I meant Ada borrows the cart at the mill. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G087 | No, I meant John quarrels in the forest. | No, I meant John quarrelled in the forest. | sentence | R3: roles event = meaning's event |
| G090 | No, I meant John attacks a wolf for Mara. | No, I meant John quarrels in the forest. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G117 | No, I meant Bran leaves from the forest. | No, I meant Bran left from the forest. | sentence | R3: roles event = meaning's event |
| G147 | No, I meant John speaks at the mill. | No, I meant John spoke at the mill. | sentence | R3: roles event = meaning's event |
| G177 | No, I meant Mara stores the milk in the inn. | No, I meant Mara stored the milk in the inn. | sentence | R3: roles event = meaning's event |
| G207 | No, I meant I build a hinge at the market. | No, I meant I built a hinge at the market. | sentence | R3: roles event = meaning's event |
| G208 | No, I meant John works at the shop. | No, I meant I build a hinge at the market. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G209 | No, I meant the miller builds a gate in the market. | No, I meant John works at the shop. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G210 | No, I meant you make a gate. | No, I meant the miller builds a gate in the market. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G237 | No, I meant I sleep at the forest. | No, I meant I slept at the forest. | sentence | R3: roles event = meaning's event |
| G267 | No, I meant Ada tells John the harvest. | No, I meant Ada told John the harvest. | sentence | R3: roles event = meaning's event |
| G268 | No, I meant Bran asks John about the weather. | No, I meant Ada tells John the harvest. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G269 | No, I meant Bran asks Mara about the harvest. | No, I meant Bran asks John about the weather. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G270 | No, I meant Mara asks Ada. | No, I meant Bran asks Mara about the harvest. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G297 | No, I meant Mara pays five coins for the eggs. | No, I meant Mara paid five coins for the eggs. | sentence | R3: roles event = meaning's event |
| G298 | No, I meant I pay three coins. | No, I meant I paid three coins. | sentence | R3: roles event = meaning's event |
| G299 | No, I meant Bran pays the miller five coins. | No, I meant Mara pays five coins for the eggs. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| G300 | No, I meant I pay five coins to Tom. | No, I meant Bran pays the miller five coins. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| HW16 | With a stick, the boy quarrelled about the apple. | No, I meant with a stick, the boy quarrelled about the apple. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| HW24 | Ada and I listened to the old song. | Did Ada and I listen to the old song? | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| HW46 | Say it to Tom. | Could you say it to Tom? | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| HW58 | Do not sell the saw to the miller. | No, I meant do not sell the saw to the miller. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| HW62 | I took the bread, Ada, and you may keep the coins. | No, I meant I took the bread, Ada, and you may keep the coins. | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| HW63 | She says she sold the cart yesterday. | Did she say she sold the cart yesterday? | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |
| HW66 | The cook sold more bread than the baker. | Did the cook sell more bread than the baker? | sentence, expected_roles | R3: roles event = meaning's event |
| HA07 | Ada made a hinge with the saw. | If Ada made a hinge with the saw, would the gate open? | sentence, expected_meaning, expected_roles | R3: roles event = meaning's event |

Rows changed: 31 (generated 23, handwritten 8).

Reviewed and not changed (checker rules, stated in consistency_check.py):
- Repair rows whose correction marker is mid-text ('I have X. No, I meant ...', 15 of the 91 repair rows): the marker is present; the rule is read as 'contains No, I meant' (not only at the start).
- Hypothesis rows with 'would' in the consequent (HW03, HW08, HW25, HW49, HW65): 'would' marks the conditional mood; expected tense is the consequent's (now), recorded.
- HW24, HW46: variant label 'real ambiguity' kept, but the expected meaning has one reading (see README). Changing the variant label would change the counts; not done.

## S4 rejects R3 and R4 (2026-12-20, READY FOR LOCK 2)

R3: expected_roles.event now equals the first event named in expected_meaning (a legend event, docs/mcl-legend.tsv kind=event). Rows whose roles had no event key (Be, Say, Speaker-report rows, and the handwritten rows) got the meaning's event. The one meaning event with no legend event, Return (HW08), is mapped to Give (returning the saw to its owner); its expected_meaning was rewritten to Give. Mapping table: fix_r3_r4.py (ACTIVITY_MAP).

R4: the consequent type follows the sentence. G022, G142, G396, G403, G415 (what would you do): consequent AskWh(Do(N, same event)), roles act AskWh. G364 (would anyone notice): consequent AskIf(Notice(Anyone, same event)). G371, G383, G410 (would you tell me): consequent AskIf(Tell(N, same event)).

| id | field | old | new | reason |
|---|---|---|---|---|
| G022 | expected_meaning, roles.consequent, roles.act | Buy / consequent AskIf(Know(N, same event)) | Buy / consequent AskWh(Do(N, same event)) | R4: consequent type follows the sentence |
| G031 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G037 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G043 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G049 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G055 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G064 | roles.event | Argue | Quarrel | R3: roles event = meaning's event |
| G082 | roles.event | Argue | Quarrel | R3: roles event = meaning's event |
| G088 | roles.event | Argue | Quarrel | R3: roles event = meaning's event |
| G096 | roles.event | Go | Come | R3: roles event = meaning's event |
| G114 | roles.event | Go | Come | R3: roles event = meaning's event |
| G120 | roles.event | Go | Come | R3: roles event = meaning's event |
| G123 | roles.event | Speak | Talk | R3: roles event = meaning's event |
| G124 | roles.event | Watch | See | R3: roles event = meaning's event |
| G129 | roles.event | Speak | Talk | R3: roles event = meaning's event |
| G135 | roles.event | Speak | Talk | R3: roles event = meaning's event |
| G141 | roles.event | Speak | Talk | R3: roles event = meaning's event |
| G142 | roles.event, expected_meaning, roles.consequent, roles.act | Watch / consequent AskIf(Tell(N, same event)) | See / consequent AskWh(Do(N, same event)) | R3: roles event = meaning's event; R4: consequent type follows the sentence |
| G147 | roles.event | Speak | Talk | R3: roles event = meaning's event |
| G148 | roles.event | Watch | See | R3: roles event = meaning's event |
| G154 | roles.event | Put | Store | R3: roles event = meaning's event |
| G172 | roles.event | Put | Store | R3: roles event = meaning's event |
| G178 | roles.event | Put | Store | R3: roles event = meaning's event |
| G181 | roles.event | Make | Build | R3: roles event = meaning's event |
| G182 | roles.event | Make | Build | R3: roles event = meaning's event |
| G183 | roles.event | Make | Build | R3: roles event = meaning's event |
| G184 | roles.event | Make | Build | R3: roles event = meaning's event |
| G185 | roles.event | Work | Labour | R3: roles event = meaning's event |
| G186 | roles.event | Make | Build | R3: roles event = meaning's event |
| G187 | roles.event | Make | Build | R3: roles event = meaning's event |
| G188 | roles.event | Make | Build | R3: roles event = meaning's event |
| G189 | roles.event | Make | Build | R3: roles event = meaning's event |
| G190 | roles.event | Work | Labour | R3: roles event = meaning's event |
| G191 | roles.event | Make | Build | R3: roles event = meaning's event |
| G192 | roles.event | Work | Labour | R3: roles event = meaning's event |
| G193 | roles.event | Make | Build | R3: roles event = meaning's event |
| G194 | roles.event | Make | Build | R3: roles event = meaning's event |
| G195 | roles.event | Make | Build | R3: roles event = meaning's event |
| G196 | roles.event | Work | Labour | R3: roles event = meaning's event |
| G197 | roles.event | Make | Build | R3: roles event = meaning's event |
| G198 | roles.event | Work | Labour | R3: roles event = meaning's event |
| G199 | roles.event | Make | Build | R3: roles event = meaning's event |
| G200 | roles.event | Make | Build | R3: roles event = meaning's event |
| G201 | roles.event | Make | Build | R3: roles event = meaning's event |
| G202 | roles.event | Make | Build | R3: roles event = meaning's event |
| G203 | roles.event | Work | Labour | R3: roles event = meaning's event |
| G204 | roles.event | Make | Build | R3: roles event = meaning's event |
| G205 | roles.event | Make | Build | R3: roles event = meaning's event |
| G206 | roles.event | Make | Build | R3: roles event = meaning's event |
| G207 | roles.event | Make | Build | R3: roles event = meaning's event |
| G208 | roles.event | Make | Build | R3: roles event = meaning's event |
| G209 | roles.event | Work | Labour | R3: roles event = meaning's event |
| G210 | roles.event | Make | Build | R3: roles event = meaning's event |
| G214 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G215 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G216 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G220 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G221 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G222 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G226 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G227 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G228 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G232 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G233 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G234 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G238 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G239 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G240 | roles.event | Help | Aid | R3: roles event = meaning's event |
| G306 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G307 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G308 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G309 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G310 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G351 | roles.event | Watch | See | R3: roles event = meaning's event |
| G352 | roles.event | Watch | See | R3: roles event = meaning's event |
| G353 | roles.event | Watch | See | R3: roles event = meaning's event |
| G354 | roles.event | Watch | See | R3: roles event = meaning's event |
| G355 | roles.event | Watch | See | R3: roles event = meaning's event |
| G364 | expected_meaning | Buy / consequent AskWh(Do(N, same event)) | Buy / consequent AskIf(Notice(Anyone, same event)) | R4: consequent type follows the sentence |
| G366 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G367 | roles.event | Give | Lend | R3: roles event = meaning's event |
| G371 | expected_meaning | Quarrel / consequent AskWh(Do(N, same event)) | Quarrel / consequent AskIf(Tell(N, same event)) | R4: consequent type follows the sentence |
| G375 | roles.event | Speak | Talk | R3: roles event = meaning's event |
| G378 | roles.event | Speak | Talk | R3: roles event = meaning's event |
| G379 | roles.event | Speak | Talk | R3: roles event = meaning's event |
| G383 | expected_meaning | Store / consequent AskWh(Do(N, same event)) | Store / consequent AskIf(Tell(N, same event)) | R4: consequent type follows the sentence |
| G385 | roles.event | Make | Build | R3: roles event = meaning's event |
| G386 | roles.event | Make | Build | R3: roles event = meaning's event |
| G396 | expected_meaning, roles.consequent, roles.act | Buy / consequent AskIf(Know(N, same event)) | Buy / consequent AskWh(Do(N, same event)) | R4: consequent type follows the sentence |
| G400 | roles.event | Argue | Quarrel | R3: roles event = meaning's event |
| G403 | roles.event, expected_meaning, roles.consequent, roles.act | Argue / consequent AskIf(Tell(N, same event)) | Quarrel / consequent AskWh(Do(N, same event)) | R3: roles event = meaning's event; R4: consequent type follows the sentence |
| G404 | roles.event | Argue | Quarrel | R3: roles event = meaning's event |
| G410 | expected_meaning | See / consequent AskWh(Do(N, same event)) | See / consequent AskIf(Tell(N, same event)) | R4: consequent type follows the sentence |
| G415 | expected_meaning, roles.consequent, roles.act | Store / consequent AskIf(Tell(N, same event)) | Store / consequent AskWh(Do(N, same event)) | R4: consequent type follows the sentence |
| G417 | roles.event | Make | Build | R3: roles event = meaning's event |
| G418 | roles.event | Make | Build | R3: roles event = meaning's event |
| G421 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G422 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G423 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G424 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G425 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G426 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G427 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G428 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G429 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G430 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G431 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G432 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G433 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G434 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G435 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G436 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G437 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G438 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G439 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G440 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G441 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G442 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G443 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G444 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G445 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G446 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G447 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G448 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G449 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G450 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G451 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G452 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G453 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G454 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G455 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G456 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G457 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G458 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G459 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G460 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G461 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G462 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G463 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G464 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G465 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G466 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G467 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G468 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G469 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G470 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G471 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G472 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G473 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G474 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G475 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G476 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G477 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G478 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G479 | roles.event | absent | Fight | R3: roles event = meaning's event |
| G480 | roles.event | absent | Fight | R3: roles event = meaning's event |
| HW01 | roles.event | absent | Sell | R3: roles event = meaning's event |
| HW02 | roles.event | absent | Sell | R3: roles event = meaning's event |
| HW03 | roles.event | absent | Pay | R3: roles event = meaning's event |
| HW04 | roles.event | absent | Buy | R3: roles event = meaning's event |
| HW05 | roles.event | absent | Sell | R3: roles event = meaning's event |
| HW06 | roles.event | absent | Lend | R3: roles event = meaning's event |
| HW07 | roles.event | absent | Give | R3: roles event = meaning's event |
| HW08 | roles.event, expected_meaning | absent / consequent AskIf(Want(Ada, it)) | Give / consequent AskIf(Want(Ada, it)) | R3: roles event = meaning's event; R3: Return mapped to Give |
| HW09 | roles.event | absent | Borrow | R3: roles event = meaning's event |
| HW10 | roles.event | absent | Lend | R3: roles event = meaning's event |
| HW11 | roles.event | absent | Attack | R3: roles event = meaning's event |
| HW12 | roles.event | absent | Quarrel | R3: roles event = meaning's event |
| HW13 | roles.event | absent | Fight | R3: roles event = meaning's event |
| HW14 | roles.event | absent | Fight | R3: roles event = meaning's event |
| HW15 | roles.event | absent | Attack | R3: roles event = meaning's event |
| HW17 | roles.event | absent | Come | R3: roles event = meaning's event |
| HW18 | roles.event | absent | Go | R3: roles event = meaning's event |
| HW19 | roles.event | absent | Arrive | R3: roles event = meaning's event |
| HW20 | roles.event | absent | Leave | R3: roles event = meaning's event |
| HW21 | roles.event | absent | Hear | R3: roles event = meaning's event |
| HW22 | roles.event | absent | See | R3: roles event = meaning's event |
| HW23 | roles.event | absent | Meet | R3: roles event = meaning's event |
| HW25 | roles.event | absent | Hear | R3: roles event = meaning's event |
| HW26 | roles.event | absent | Take | R3: roles event = meaning's event |
| HW27 | roles.event | absent | Store | R3: roles event = meaning's event |
| HW28 | roles.event | absent | Find | R3: roles event = meaning's event |
| HW29 | roles.event | absent | Steal | R3: roles event = meaning's event |
| HW30 | roles.event | absent | Lose | R3: roles event = meaning's event |
| HW31 | roles.event | absent | Make | R3: roles event = meaning's event |
| HW32 | roles.event | absent | Make | R3: roles event = meaning's event |
| HW33 | roles.event | absent | Build | R3: roles event = meaning's event |
| HW34 | roles.event | absent | Make | R3: roles event = meaning's event |
| HW35 | roles.event | absent | Build | R3: roles event = meaning's event |
| HW36 | roles.event | absent | Sleep | R3: roles event = meaning's event |
| HW37 | roles.event | absent | Eat | R3: roles event = meaning's event |
| HW38 | roles.event | absent | Aid | R3: roles event = meaning's event |
| HW39 | roles.event | absent | Eat | R3: roles event = meaning's event |
| HW40 | roles.event | absent | Aid | R3: roles event = meaning's event |
| HW41 | roles.event | absent | Tell | R3: roles event = meaning's event |
| HW42 | roles.event | absent | Say | R3: roles event = meaning's event |
| HW43 | roles.event | absent | Come | R3: roles event = meaning's event |
| HW44 | roles.event | absent | Ask | R3: roles event = meaning's event |
| HW45 | roles.event | absent | Ask | R3: roles event = meaning's event |
| HW47 | roles.event | absent | Owe | R3: roles event = meaning's event |
| HW48 | roles.event | absent | Pay | R3: roles event = meaning's event |
| HW49 | roles.event | absent | Pay | R3: roles event = meaning's event |
| HW50 | roles.event | absent | Owe | R3: roles event = meaning's event |
| HW51 | roles.event | absent | Pay | R3: roles event = meaning's event |
| HW52 | roles.event | absent | Owe | R3: roles event = meaning's event |
| HW53 | roles.event | absent | Bring | R3: roles event = meaning's event |
| HW54 | roles.event | absent | Make | R3: roles event = meaning's event |
| HW55 | roles.event | absent | Be | R3: roles event = meaning's event |
| HW56 | roles.event | absent | Buy | R3: roles event = meaning's event |
| HW57 | roles.event | absent | Be | R3: roles event = meaning's event |
| HW59 | roles.event | absent | Pay | R3: roles event = meaning's event |
| HW60 | roles.event | absent | Store | R3: roles event = meaning's event |
| HW61 | roles.event | absent | Be | R3: roles event = meaning's event |
| HW64 | roles.event | absent | Buy | R3: roles event = meaning's event |
| HW65 | roles.event | absent | Ask | R3: roles event = meaning's event |
| HA01 | roles.event | absent | Buy | R3: roles event = meaning's event |
| HA02 | roles.event | absent | Lend | R3: roles event = meaning's event |
| HA03 | roles.event | absent | Fight | R3: roles event = meaning's event |
| HA04 | roles.event | absent | Go | R3: roles event = meaning's event |
| HA05 | roles.event | absent | See | R3: roles event = meaning's event |
| HA06 | roles.event | absent | Take | R3: roles event = meaning's event |
| HA07 | roles.event | absent | Make | R3: roles event = meaning's event |
| HA08 | roles.event | absent | Aid | R3: roles event = meaning's event |
| HA09 | roles.event | absent | Tell | R3: roles event = meaning's event |
| HA10 | roles.event | absent | Owe | R3: roles event = meaning's event |
| HA11 | roles.event | absent | Quarrel | R3: roles event = meaning's event |
| HA12 | roles.event | absent | Sell | R3: roles event = meaning's event |
| HB01 | roles.event | absent | Buy | R3: roles event = meaning's event |
| HB02 | roles.event | absent | Sell | R3: roles event = meaning's event |
| HB03 | roles.event | absent | Pay | R3: roles event = meaning's event |
| HB04 | roles.event | absent | Buy | R3: roles event = meaning's event |
| HB05 | roles.event | absent | Give | R3: roles event = meaning's event |
| HB06 | roles.event | absent | Lend | R3: roles event = meaning's event |
| HB07 | roles.event | absent | Give | R3: roles event = meaning's event |
| HB08 | roles.event | absent | Go | R3: roles event = meaning's event |
| HB09 | roles.event | absent | Come | R3: roles event = meaning's event |
| HB10 | roles.event | absent | Leave | R3: roles event = meaning's event |
| HB11 | roles.event | absent | Come | R3: roles event = meaning's event |
| HB12 | roles.event | absent | Hear | R3: roles event = meaning's event |
| HB13 | roles.event | absent | See | R3: roles event = meaning's event |
| HB14 | roles.event | absent | Hear | R3: roles event = meaning's event |
| HB15 | roles.event | absent | Talk | R3: roles event = meaning's event |
| HB16 | roles.event | absent | Take | R3: roles event = meaning's event |
| HB17 | roles.event | absent | Store | R3: roles event = meaning's event |
| HB18 | roles.event | absent | Find | R3: roles event = meaning's event |
| HB19 | roles.event | absent | Steal | R3: roles event = meaning's event |
| HB20 | roles.event | absent | Make | R3: roles event = meaning's event |
| HB21 | roles.event | absent | Build | R3: roles event = meaning's event |
| HB22 | roles.event | absent | Make | R3: roles event = meaning's event |
| HB23 | roles.event | absent | Labour | R3: roles event = meaning's event |
| HB24 | roles.event | absent | Eat | R3: roles event = meaning's event |
| HB25 | roles.event | absent | Sleep | R3: roles event = meaning's event |
| HB26 | roles.event | absent | Aid | R3: roles event = meaning's event |
| HB27 | roles.event | absent | Sleep | R3: roles event = meaning's event |
| HB28 | roles.event | absent | Say | R3: roles event = meaning's event |
| HB29 | roles.event | absent | Ask | R3: roles event = meaning's event |
| HB30 | roles.event | absent | Say | R3: roles event = meaning's event |
| HB31 | roles.event | absent | Tell | R3: roles event = meaning's event |
| HB32 | roles.event | absent | Tell | R3: roles event = meaning's event |
| HB33 | roles.event | absent | Owe | R3: roles event = meaning's event |
| HB34 | roles.event | absent | Pay | R3: roles event = meaning's event |
| HB35 | roles.event | absent | Owe | R3: roles event = meaning's event |
| HB36 | roles.event | absent | Pay | R3: roles event = meaning's event |

Rows changed in this pass: 263 of 594; row count 594.

## S4 reject R5 (third round, 2026-12-20): role names outside the legend signature

Rule: a role keeps its filler and takes the legend signature name for its event. Aid patient -> recipient (Aid = agent recipient [topic]); Aid side -> topic (legend Aid has no side; S4 did not list it, changed here); See patient -> theme; Go and Come recipient -> goal. Where the legend has no role for a filler, the role is dropped from expected_roles and kept as a note: HW21 (Hear source), HW55/HW57 (Be topic), HW66 (Sell topic), and the consequent roles of HW03, HW43, HW49, HW65 moved into their consequent dictionary (the top-level roles now belong to the event named in the meaning). Ambiguous rows: readings renamed the same way.

| id | old roles | new roles | reason |
|---|---|---|---|
| G095 | {"agent": "Ada", "recipient": "the forest"} | {"agent": "Ada", "goal": "the forest"} | rename to the legend role |
| G096 | {"agent": "Ada", "recipient": "the mill"} | {"agent": "Ada", "goal": "the mill"} | rename to the legend role |
| G102 | {"agent": "Ada", "recipient": "the forest"} | {"agent": "Ada", "goal": "the forest"} | rename to the legend role |
| G108 | {"agent": "Ada", "recipient": "the forest"} | {"agent": "Ada", "goal": "the forest"} | rename to the legend role |
| G113 | {"agent": "Ada", "recipient": "the forest"} | {"agent": "Ada", "goal": "the forest"} | rename to the legend role |
| G114 | {"agent": "Ada", "recipient": "the mill"} | {"agent": "Ada", "goal": "the mill"} | rename to the legend role |
| G119 | {"agent": "Ada", "recipient": "the forest"} | {"agent": "Ada", "goal": "the forest"} | rename to the legend role |
| G120 | {"agent": "Ada", "recipient": "the mill"} | {"agent": "Ada", "goal": "the mill"} | rename to the legend role |
| G124 | {"agent": "Bran", "patient": "Mara"} | {"agent": "Bran", "theme": "Mara"} | rename to the legend role |
| G142 | {"agent": "Bran", "patient": "Mara"} | {"agent": "Bran", "theme": "Mara"} | rename to the legend role |
| G148 | {"agent": "Bran", "patient": "Mara"} | {"agent": "Bran", "theme": "Mara"} | rename to the legend role |
| G214 | {"agent": "Ada", "patient": "Tom", "side": "the harvest"} | {"agent": "Ada", "recipient": "Tom", "topic": "the harvest"} | rename to the legend role |
| G215 | {"agent": "Bran", "patient": "Mara"} | {"agent": "Bran", "recipient": "Mara"} | rename to the legend role |
| G216 | {"agent": "I", "patient": "Bran"} | {"agent": "I", "recipient": "Bran"} | rename to the legend role |
| G220 | {"agent": "Ada", "patient": "Tom", "side": "the harvest", "time": "Later"} | {"agent": "Ada", "recipient": "Tom", "time": "Later", "topic": "the harvest"} | rename to the legend role |
| G221 | {"agent": "Ada", "patient": "Tom", "side": "the harvest"} | {"agent": "Ada", "recipient": "Tom", "topic": "the harvest"} | rename to the legend role |
| G222 | {"agent": "Bran", "patient": "Mara"} | {"agent": "Bran", "recipient": "Mara"} | rename to the legend role |
| G226 | {"agent": "Ada", "patient": "Tom", "side": "the harvest", "time": "Yesterday"} | {"agent": "Ada", "recipient": "Tom", "time": "Yesterday", "topic": "the harvest"} | rename to the legend role |
| G227 | {"agent": "Ada", "patient": "Tom", "side": "the harvest"} | {"agent": "Ada", "recipient": "Tom", "topic": "the harvest"} | rename to the legend role |
| G228 | {"agent": "Bran", "patient": "Mara"} | {"agent": "Bran", "recipient": "Mara"} | rename to the legend role |
| G232 | {"agent": "Ada", "patient": "Tom", "side": "the harvest"} | {"agent": "Ada", "recipient": "Tom", "topic": "the harvest"} | rename to the legend role |
| G233 | {"agent": "Bran", "patient": "Mara"} | {"agent": "Bran", "recipient": "Mara"} | rename to the legend role |
| G234 | {"agent": "I", "patient": "Bran"} | {"agent": "I", "recipient": "Bran"} | rename to the legend role |
| G238 | {"agent": "Ada", "patient": "Tom", "side": "the harvest"} | {"agent": "Ada", "recipient": "Tom", "topic": "the harvest"} | rename to the legend role |
| G239 | {"agent": "Bran", "patient": "Mara"} | {"agent": "Bran", "recipient": "Mara"} | rename to the legend role |
| G240 | {"agent": "I", "patient": "Bran"} | {"agent": "I", "recipient": "Bran"} | rename to the legend role |
| HW03 | {"agent": "the miller", "recipient": "me", "theme": "the coins"} | {"agent": "I", "recipient": "the miller"} | antecedent Pay(agent=I, recipient=the miller, twice); consequent Give |
| HW21 | {"agent": "you", "source": "the church tower", "theme": "the bell"} | {"agent": "you", "theme": "the bell"} | 'from the church tower' is an origin; Hear has no source role in the legend, not kept as a role |
| HW43 | {"agent": "the guard", "recipient": "you", "topic": "the bread"} | {"agent": "you"} | consequent Ask; antecedent Come(agent=you) |
| HW49 | {"agent": "I", "recipient": "the smith", "theme": "the nails"} | {"agent": "I", "recipient": "the smith"} | antecedent Pay(agent=I, recipient=the smith); consequent Owe |
| HW55 | {"agent": "Tom", "topic": "the mill was closed"} | {"quality": "closed", "theme": "the mill"} | reported by Tom (Says op); Be has no agent |
| HW57 | {"agent": "the woman", "topic": "the baker's sister"} | {"theme": "the woman"} | relation 'sister of the baker' has no Be role; not kept as a role |
| HW65 | {"agent": "you", "recipient": "Tom", "theme": "the ladder"} | {"agent": "Tom"} | antecedent Ask(agent=Tom); 'politely' is a manner with no legend role; consequent Give |
| HW66 | {"agent": "the cook", "theme": "more bread", "topic": "the baker"} | {"agent": "the cook", "theme": "more bread"} | comparison with the baker: no Sell role; not kept as a role |

Rows changed in R5: 34; sentences changed: 0; row count 594.
