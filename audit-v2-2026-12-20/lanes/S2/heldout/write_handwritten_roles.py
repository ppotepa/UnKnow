# Hand-written expected_roles for handwritten.tsv (HW*, HA*, HB*). Author: S2b agent, 2026-12-20.
# Fillers are the words of the sentence. Role names follow docs/mcl-legend.tsv signatures (agent, theme, recipient,
# source, goal, place, time, instrument, side, topic, amount, patient, beneficiary). "you" and "I" are kept as written.
# Scope: plain | hypothetical | quoted | reported. Shared referents: pairs of mentions that are one entity.
import io, json, os, sys
HERE = os.path.dirname(os.path.abspath(__file__))
R = {}
def E(id_, act, pol, tense, roles, scope="plain", refs=(), **kw):
    d = dict(act=act, polarity=pol, tense=tense, scope=scope, roles=roles, shared_referents=[list(x) for x in refs])
    d.update(kw); R[id_] = d
def A(id_, act, pol, tense, readings, scope="plain", refs=(), **kw):
    d = dict(act=act, polarity=pol, tense=tense, scope=scope, readings=readings, shared_referents=[list(x) for x in refs])
    d.update(kw); R[id_] = d

# Exchange
E("HW01","AskIf","pos","past",{"agent":"the baker","recipient":"you","theme":"the last loaf"},time=None)
E("HW02","Assert","neg","habit",{"agent":"the stall","recipient":"anyone","theme":"bread","source":"the mill"} ,note="the mill is the place of origin of the buyer")
E("HW03","AskIf","pos","past",{"agent":"she","recipient":"the coins","theme":"the coins"},scope="hypothetical",note="condition: I pay the miller twice")
E("HW04","Assert","pos","past",{"agent":"the tenant","theme":"the hen","time":"Monday"},note="contrastive: not me")
E("HW05","Correct","pos","now",{"agent":"I","theme":"the cart"},note="repair: I meant to sell, not buy")
E("HW06","AskIf","pos","fut",{"agent":"you","recipient":"Tom","theme":"the ladder","until":"Friday"})
E("HW07","Assert","neg","past",{"agent":"I","recipient":"Tom","theme":"the key"})
E("HW08","AskIf","pos","now",{"agent":"I","theme":"the saw"},scope="hypothetical",refs=[["the saw","it"]])
E("HW09","Correct","neg","past",{"agent":"Ada","theme":"the rake"})
E("HW10","Assert","pos","past",{"agent":"I","recipient":"Ada","theme":"the coat","time":"yesterday"},refs=[["the coat","it"]])
# Transfer, Conflict, Movement, Perception, Handling, Production, Care, Speech, Owing (as written in the sentences)
E("HW11","AskIf","pos","past",{"agent":"the wolves","patient":"the sheep","place":"the mill"})
E("HW12","Assert","neg","past",{"agent":"John","patient":"the miller","topic":"the price"})
E("HW13","Assert","pos","past",{"agent":"I","side":"Ada","patient":"the boar"})
E("HW14","AskIf","pos","past",{"agent":"I","side":"Ada"},readings=None) if False else None
A("HW14","AskIf","pos","past",[{"label":"A","roles":{"agent":"I","side":"Ada"}},{"label":"B","roles":{"agent":"I","patient":"Ada"}}])
E("HW15","AskIf","pos","past",{"agent":"the crowd","patient":"the guards"},scope="hypothetical",refs=[["the guards","them"]],note="condition: guards attacked the thief")
E("HW16","Assert","pos","past",{"agent":"the boy","topic":"the apple","instrument":"a stick"})
E("HW17","AskIf","pos","fut",{"agent":"the caravan","source":"the coast","time":"by Friday"})
E("HW18","Assert","neg","habit",{"agent":"Tom","goal":"the mill","time":"after dark"})
E("HW19","Assert","pos","past",{"agent":"she","goal":"the town","time":"the third day"})
E("HW20","Correct","pos","past",{"agent":"Ada","source":"the inn"},note="repair: she arrived there is negated")
E("HW21","AskIf","pos","past",{"agent":"you","theme":"the bell","source":"the church tower"})
E("HW22","Contrast","neg","past",{"agent":"I","theme":"the wolf"},note="I heard it; expected concept Contrast not in legend")
E("HW23","Assert","pos","past",{"agent":"I","patient":"the miller","place":"the mill","time":"this morning"},refs=[["the miller","him"],["the mill","there"]])
A("HW24","AskIf","pos","past",[{"label":"A","roles":{"agent":["Ada","I"],"theme":"the old song"}},{"label":"B","roles":{"agent":["Ada","I"],"topic":"the old song"}}],note="agent is a plural pair; reading B is a topic reading (expected meaning lists only A)")
E("HW25","AskIf","pos","past",{"agent":"Ada","theme":"the news"},scope="hypothetical",refs=[["the news","it"]])
E("HW26","AskWh","pos","past",{"agent":"who","theme":"the spoon","source":"the table"})
E("HW27","Assert","neg","perfect",{"agent":"Mara","theme":"the grain","place":"the barn"})
E("HW28","Assert","pos","past",{"agent":"Ada","theme":"her purse","place":"the well","time":"yesterday"},refs=[["Ada","her"]])
E("HW29","AskIf","pos","past",{"agent":"the thief","theme":"a loaf","source":"the baker"})
E("HW30","Correct","pos","past",{"agent":"I","theme":"the key"})
E("HW31","AskIf","pos","past",{"agent":"the smith","theme":"a new hinge","beneficiary":"the gate"})
E("HW32","Assert","neg","habit",{"agent":"the baker","theme":"bread","time":"Sundays"})
E("HW33","Assert","pos","now",{"agent":"I","theme":"a wall of stone","place":"the mill"})
E("HW34","AskIf","pos","now",{"agent":"I","theme":"six loaves","instrument":"flour and wood"},scope="hypothetical",note="condition: I had flour and wood")
E("HW35","AskIf","pos","now",{"agent":"Ada","theme":"a bench","instrument":"wood"},refs=[["wood","it"]])
E("HW36","AskIf","pos","habit",{"agent":"the old man","place":"the inn","time":"every night"})
E("HW37","Assert","neg","past",{"agent":"I","theme":"the stew"})
E("HW38","Assert","pos","past",{"agent":"Ada","recipient":"the miller","topic":"the grain"})
E("HW39","AskIf","fut",{"agent":"the child","theme":"the soup"},tense="fut",scope="hypothetical") if False else None
E("HW39","AskIf","pos","fut",{"agent":"she","theme":"the soup"},scope="hypothetical",refs=[["the child","she"]],note="condition: the child eats slowly; 'she' is the child")
E("HW40","Correct","pos","now",{"agent":"I","recipient":"the miller"},note="repair: I do not sleep at his house")
E("HW41","AskIf","pos","past",{"agent":"Ada","recipient":"you","topic":"the price of the flour"})
E("HW42","Assert","neg","habit",{"agent":"the miller","topic":"the tax"})
E("HW43","AskIf","pos","fut",{"agent":"the guard","recipient":"you","topic":"the bread"},scope="hypothetical",note="condition: you came back; 'you' is the addressee")
E("HW44","Correct","pos","past",{"agent":"I","recipient":"Tom"},note="repair: I asked Tom, not told him")
E("HW45","Request","pos","now",{"agent":"you","recipient":"Tom","topic":"the way"},refs=[["the way","it"]])
E("HW46","Request","pos","now",{"agent":"you","recipient":"Tom","topic":"it"})
E("HW47","AskIf","pos","now",{"agent":"I","recipient":"the baker","theme":"anything","source":"the bread"},note="owe; 'for the bread' is the cause of the debt")
E("HW48","Assert","neg","perfect",{"agent":"I","recipient":"Ada"},time="yet",note="pay; 'yet' marks perfect")
E("HW49","AskIf","pos","fut",{"agent":"I","recipient":"the smith","theme":"the nails"},scope="hypothetical",note="condition: I paid the smith tomorrow")
E("HW50","Assert","pos","now",{"agent":"the smith","recipient":"me","amount":"three coins","purpose":"the nails"})
E("HW51","AskIf","pos","past",{"agent":"Ada","recipient":"me","amount":"five coins"},refs=[["Ada","she"]])
E("HW52","Correct","pos","now",{"agent":"I","recipient":"you"},note="repair: I owe you, not you owe me")
E("HW53","AskIf","pos","now",{"agent":"you","theme":"the spare key","goal":"me"},time="before I leave")
E("HW54","Assert","pos","now",{"agent":"I","theme":"bread"},note="want; second clause: no oven")
E("HW55","Assert","pos","past",{"agent":"Tom","topic":"the mill was closed"},scope="reported",refs=[])
E("HW56","Assert","neg","past",{"agent":"Ada","theme":"the flour"})
E("HW57","AskIf","pos","now",{"agent":"the woman","topic":"the baker's sister"},refs=[["the woman","the baker's sister"]],note="copula identity: the expected meaning is Be with a relation")
E("HW58","Forbid","neg","now",{"agent":"you","theme":"the saw","recipient":"the miller"})
E("HW59","Assert","pos","fut",{"agent":"Ada","theme":"the rent","time":"Friday"},note="maybe: modality on the act")
E("HW60","Assert","pos","past",{"agent":"the farmers","theme":"the turnips","place":"the cellar","time":"Before the frost"})
E("HW61","AskWh","pos","now",{"theme":"the coat","place":"the door"},note="copula with a hanging state")
E("HW62","Assert","pos","past",{"agent":"I","theme":"the bread","recipient":"Ada"},note="take; second clause: you may keep the coins")
E("HW63","Says","pos","past",{"agent":"she","theme":"the cart","time":"yesterday"},scope="reported",refs=[["she","she"]])
E("HW64","Assert","neg","past",{"agent":"nobody","theme":"anything","source":"the stall","time":"this week"})
E("HW65","AskIf","pos","now",{"agent":"you","recipient":"Tom","theme":"the ladder"},scope="hypothetical",note="condition: Tom asked politely")
E("HW66","AskIf","pos","past",{"agent":"the cook","theme":"more bread","topic":"the baker"},note="comparison: more than the baker")
# HA: ambiguous, Conflict/other
A("HA01","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","theme":"the saw","beneficiary":"the miller"}},{"label":"B","roles":{"agent":"Ada","theme":"the saw","place":"the miller"}}])
A("HA02","Assert","pos","past",[{"label":"A","roles":{"agent":"I","theme":"the saw","recipient":"Tom","place":"the mill"}},{"label":"B","roles":{"agent":"I","theme":"the saw","recipient":"Tom","topic":"the mill"}}])
A("HA03","Assert","neg","past",[{"label":"A","roles":{"agent":"Mara","patient":"the miller"}},{"label":"B","roles":{"agent":"Mara","side":"the miller"}}])
A("HA04","AskIf","pos","past",[{"label":"A","roles":{"agent":"Bran","goal":"the shop"}},{"label":"B","roles":{"agent":"Bran","goal":"the shop","theme":"the ladder"}}])
A("HA05","AskIf","pos","past",[{"label":"A","roles":{"agent":"you","theme":"the miller"}},{"label":"B","roles":{"agent":"you","theme":"the miller","instrument":"the saw"}}])
A("HA06","Assert","pos","past",[{"label":"A","roles":{"agent":"Tom","theme":"the eggs","source":"Ada","place":"the mill"}},{"label":"B","roles":{"agent":"Tom","theme":"the eggs","source":"Ada","place":"the mill"}}],note="readings differ only in where the mill attaches")
A("HA07","Assert","pos","past",[{"label":"A","roles":{"agent":"Ada","theme":"a hinge","instrument":"the saw"}},{"label":"B","roles":{"agent":"Ada","theme":"a hinge"}}],note="reading B: the hinge contains the saw")
A("HA08","Assert","neg","past",[{"label":"A","roles":{"agent":"I","recipient":"Tom","topic":"the saw"}},{"label":"B","roles":{"agent":"I","recipient":"Tom","instrument":"the saw"}}])
A("HA09","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","recipient":"Tom","topic":"the price","place":"the inn"}},{"label":"B","roles":{"agent":"Ada","recipient":"Tom","topic":"the price"}}])
A("HA10","Assert","pos","now",[{"label":"A","roles":{"agent":"Tom","recipient":"Ada","amount":"money","purpose":"the flour"}},{"label":"B","roles":{"agent":"Tom","recipient":"Ada","amount":"money"}}])
A("HA11","AskIf","pos","past",[{"label":"A","roles":{"agent":"Tom","side":"Ada","topic":"the saw"}},{"label":"B","roles":{"agent":"Tom","side":"Ada","instrument":"the saw"}}])
A("HA12","Assert","pos","past",[{"label":"A","roles":{"agent":"Mara","theme":"the stew","recipient":"the miller","beneficiary":"the shop"}},{"label":"B","roles":{"agent":"Mara","theme":"the stew","recipient":"the miller","place":"the shop"}}])

# ---- part 2: corrections found on re-reading the expected meanings, and readings of the ambiguous rows ----
# Hypothetical rows: top-level roles are the consequent's; "condition" holds the antecedent's roles.
def C(id_, act, pol, tense, roles, condition, scope="hypothetical", refs=(), **kw):
    E(id_, act, pol, tense, roles, scope=scope, refs=refs, condition=condition, **kw)
E("HW01","AskIf","pos","past",{"agent":"the baker","recipient":"you","theme":"the last loaf"},refs=[["the last loaf","the loaf"]] if False else ())
E("HW02","Assert","neg","habit",{"agent":"the stall","recipient":"anyone","theme":"bread"},note="'from the mill' modifies 'anyone' (buyer's origin); no role of Sell takes it")
C("HW03","AskIf","pos","now",{"agent":"the miller","recipient":"me","theme":"the coins"},{"agent":"I","recipient":"the miller","manner":"twice"})
C("HW08","AskIf","pos","now",{"agent":"Ada","theme":"it"},{"agent":"I","theme":"the saw"},refs=[["the saw","it"]])
C("HW15","AskIf","pos","past",{"agent":"the crowd","patient":"the guards"},{"agent":"the guards","patient":"the thief"},refs=[["the guards","them"]])
C("HW25","AskIf","pos","now",{"agent":"Ada","topic":"the news"},{"agent":"Ada","theme":"the news"},refs=[["the news","it"]])
C("HW34","AskIf","pos","now",{"agent":"I","theme":"six loaves"},{"agent":"I","theme":"flour and wood"})
C("HW39","AskIf","pos","fut",{"agent":"the child","theme":"the soup"},{"agent":"the child","theme":"slowly"},refs=[["the child","she"]])
C("HW43","AskIf","pos","fut",{"agent":"the guard","recipient":"you","topic":"the bread"},{"agent":"you","place":"back"})
C("HW49","AskIf","pos","now",{"agent":"I","recipient":"the smith","theme":"the nails"},{"agent":"I","recipient":"the smith","time":"tomorrow"})
C("HW65","AskIf","pos","now",{"agent":"you","recipient":"Tom","theme":"the ladder"},{"agent":"Tom","manner":"politely"})
E("HW24","Assert","pos","past",{"agent":["Ada","I"],"theme":"the old song"},note="variant label 'real ambiguity' but expected meaning has one reading; roles follow the expected meaning")
E("HW46","Request","pos","now",{"agent":"you","recipient":"Tom","topic":"it"},note="variant label 'real ambiguity' but expected meaning has one reading; roles follow the expected meaning")
E("HW22","Assert","neg","past",{"agent":"I","theme":"the wolf"},also=[{"event":"Hear","agent":"I","theme":"the wolf"}],note="two clauses; expected concept Contrast is not in the legend")
E("HW32","Assert","neg","habit",{"agent":"the miller","theme":"bread","time":"on Sundays"}) if False else None
E("HW47","AskIf","pos","now",{"agent":"I","recipient":"the baker","theme":"anything","purpose":"the bread"})
E("HW50","Assert","pos","now",{"agent":"the smith","recipient":"me","amount":"three coins","purpose":"the nails"})
E("HW51","AskIf","pos","past",{"agent":"Ada","recipient":"me","amount":"the rest"},refs=[["Ada","she"]],also=[{"event":"Pay","agent":"Ada","recipient":"me","amount":"five coins"}])
E("HW55","Assert","pos","past",{"agent":"Tom","topic":"the mill was closed"},scope="reported")
E("HW57","AskIf","pos","now",{"agent":"the woman","topic":"the baker's sister"},note="copula identity; expected Be(theme=Woman, relation=Sister of Baker)")
E("HW59","Assert","pos","fut",{"agent":"Ada","amount":"the rent","time":"Friday"},note="maybe: modality on the act (Maybe)")
E("HW62","Assert","pos","past",{"agent":"I","theme":"the bread","addressee":"Ada"},also=[{"event":"Keep","agent":"you","theme":"the coins","modality":"may"}],note="'Ada' is a vocative, the addressee")
E("HW63","Assert","pos","past",{"agent":"she","theme":"the cart","time":"yesterday"},scope="reported",note="reported speech: 'She says'")
E("HW64","Assert","neg","past",{"agent":"nobody","theme":"anything","source":"the stall","time":"this week"})
E("HW66","Assert","pos","past",{"agent":"the cook","theme":"bread","topic":"the baker"},note="sentence is an assertion; expected meaning says AskIf: row inconsistent, flagged for S4")
E("HW57","AskIf","pos","now",{"agent":"the woman","topic":"the baker's sister"},note="copula identity")
E("HW01","AskIf","pos","past",{"agent":"the baker","recipient":"you","theme":"the last loaf"})
# Ambiguous rows: one entry per reading, in the order of the expected meaning (A then B)
A("HA01","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","theme":"the saw","beneficiary":"the miller"}},{"label":"B","roles":{"agent":"Ada","theme":"the saw","purpose":"the miller"}}])
A("HA02","Assert","pos","past",[{"label":"A","roles":{"agent":"I","theme":"the saw","recipient":"Tom","place":"the mill"}},{"label":"B","roles":{"agent":"I","theme":"the saw","recipient":"Tom"},"note":"Tom at the mill"}])
A("HA03","Assert","neg","past",[{"label":"A","roles":{"agent":"Mara","patient":"the miller"}},{"label":"B","roles":{"agent":"Mara","side":"the miller"}}])
A("HA04","AskIf","pos","past",[{"label":"A","roles":{"agent":"Bran","goal":"the shop"},"note":"ladder is an accompaniment, no role"},{"label":"B","roles":{"agent":"Bran","goal":"the shop","theme":"the ladder"}}])
A("HA05","AskIf","pos","past",[{"label":"A","roles":{"agent":"you","theme":"the miller"},"note":"miller holds the saw"},{"label":"B","roles":{"agent":"you","theme":"the miller","instrument":"the saw"}}])
A("HA06","Assert","pos","past",[{"label":"A","roles":{"agent":"Tom","theme":"the eggs","source":"Ada","place":"the mill"}},{"label":"B","roles":{"agent":"Tom","theme":"the eggs","source":"Ada"},"note":"Ada at the mill"}])
A("HA07","Assert","pos","past",[{"label":"A","roles":{"agent":"Ada","theme":"a hinge","instrument":"the saw"}},{"label":"B","roles":{"agent":"Ada","theme":"a hinge"},"note":"the hinge contains the saw"}])
A("HA08","Assert","neg","past",[{"label":"A","roles":{"agent":"I","recipient":"Tom","topic":"the saw"}},{"label":"B","roles":{"agent":"I","recipient":"Tom"},"note":"saw as tool; Aid has no instrument role"}])
A("HA09","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","recipient":"Tom","topic":"the price","place":"the inn"}},{"label":"B","roles":{"agent":"Ada","recipient":"Tom","topic":"the price"},"note":"price at the inn"}])
A("HA10","Assert","pos","now",[{"label":"A","roles":{"agent":"Tom","recipient":"Ada","amount":"money","purpose":"the flour"}},{"label":"B","roles":{"agent":"Tom","recipient":"Ada","amount":"money"},"note":"flour is the price"}])
A("HA11","AskIf","pos","past",[{"label":"A","roles":{"agent":"Tom","side":"Ada","topic":"the saw"}},{"label":"B","roles":{"agent":"Tom","side":"Ada"},"note":"saw is an instrument"}])
A("HA12","Assert","pos","past",[{"label":"A","roles":{"agent":"Mara","theme":"the stew","recipient":"the miller","beneficiary":"the shop"}},{"label":"B","roles":{"agent":"Mara","theme":"the stew","recipient":"the miller","place":"the shop"}}])

# ---- part 3: HB01-HB36 readings (real ambiguity, the nine families other than Conflict) ----
A("HB01","AskIf","pos","past",[{"label":"A","roles":{"agent":"Tom","theme":"the lamp","source":"Ada","beneficiary":"the miller"}},{"label":"B","roles":{"agent":"Tom","theme":"the lamp","source":"Ada"},"note":"lamp is for the miller"}])
A("HB02","Assert","pos","past",[{"label":"A","roles":{"agent":"Ada","theme":"the eggs","recipient":"Mara","place":"the stall"}},{"label":"B","roles":{"agent":"Ada","theme":"the eggs","recipient":"Mara"},"note":"Mara at the stall"}])
A("HB03","Assert","neg","past",[{"label":"A","roles":{"agent":"I","recipient":"Tom","amount":"the coins","topic":"the milk"}},{"label":"B","roles":{"agent":"I","recipient":"Tom"},"note":"coins are the price of the milk"}])
A("HB04","AskIf","pos","past",[{"label":"A","roles":{"agent":"Mara","theme":"the flour","beneficiary":"the baker"}},{"label":"B","roles":{"agent":"Mara","theme":"the flour"},"note":"flour meant for the baker"}])
A("HB05","Assert","pos","past",[{"label":"A","roles":{"agent":"Mara","theme":"the knife","recipient":"Tom","place":"the gate"}},{"label":"B","roles":{"agent":"Mara","theme":"the knife","recipient":"Tom"},"note":"knife at the gate"}])
A("HB06","Assert","neg","past",[{"label":"A","roles":{"agent":"Ada","theme":"the ladder","recipient":"Bran","purpose":"the harvest"}},{"label":"B","roles":{"agent":"Ada","theme":"the ladder","recipient":"Bran"},"note":"ladder meant for the harvest"}])
A("HB07","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","theme":"the cart","recipient":"Tom","side":"the wheel"}},{"label":"B","roles":{"agent":"Ada","theme":"the cart with the wheel","recipient":"Tom"}}],note="companion role 'side' is the closest legend role; Give has none")
A("HB08","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","goal":"the mill","side":"Tom"}},{"label":"B","roles":{"agent":"Ada","goal":"the mill"},"note":"Ada met Tom there"}])
A("HB09","Assert","pos","past",[{"label":"A","roles":{"agent":"Mara","source":"the coast","place":"the road"}},{"label":"B","roles":{"agent":"Mara","source":"the coast (by the road)"}}])
A("HB10","Correct","pos","past",[{"label":"A","roles":{"agent":"Tom","source":"the mill","goal":"the shop"}},{"label":"B","roles":{"agent":"Tom","source":"the mill","goal":"the shop"},"note":"same roles; attachment of 'for the shop' differs"}])
A("HB11","AskIf","pos","past",[{"label":"A","roles":{"agent":"Bran","source":"the forest","side":"a deer"}},{"label":"B","roles":{"agent":"Bran","source":"the forest","theme":"a deer"}}])
A("HB12","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","theme":"Tom","place":"the mill"}},{"label":"B","roles":{"agent":"Ada","theme":"Tom"},"note":"Tom at the mill"}])
A("HB13","Assert","neg","past",[{"label":"A","roles":{"agent":"I","theme":"the boar","place":"the forest"}},{"label":"B","roles":{"agent":"I","theme":"the boar"},"note":"boar in the forest"}])
A("HB14","Assert","pos","past",[{"label":"A","roles":{"agent":"Mara","theme":"the bell and the horn","place":"the mill"}},{"label":"B","roles":{"agent":"Mara","theme":"the bell","place":"the mill"},"also":[{"event":"Hear","agent":"Mara","theme":"the horn","note":"elsewhere"}]}])
A("HB15","AskIf","pos","past",[{"label":"A","roles":{"agent":"Tom","side":"Ada"},"also":[{"event":"Talk","agent":"Tom","side":"the miller"}]},{"label":"B","roles":{"agent":["Tom","Ada"],"side":"the miller"}}])
A("HB16","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","theme":"the bread","source":"the baker","place":"the inn"}},{"label":"B","roles":{"agent":"Ada","theme":"the bread","source":"the baker"},"note":"baker at the inn"}])
A("HB17","Assert","neg","past",[{"label":"A","roles":{"agent":"Mara","theme":"the flour","place":"the shop"},"also":[{"event":"Store","agent":"Mara","theme":"the wool","place":"the shop"}]},{"label":"B","roles":{"agent":"Mara","theme":"the flour","place":"the shop"},"also":[{"event":"Store","agent":"Mara","theme":"the wool"}]}])
A("HB18","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","theme":"the saw","place":"the shop"},"note":"saw already lost"},{"label":"B","roles":{"agent":"Ada","theme":"the saw","place":"the shop"},"note":"'lost' read as a participle of lose"}])
A("HB19","Assert","pos","past",[{"label":"A","roles":{"agent":"the thief","theme":"the bread","source":"the shelf"}},{"label":"B","roles":{"agent":"the thief","theme":"the bread"},"note":"bread on the shelf"}])
A("HB20","Assert","pos","past",[{"label":"A","roles":{"agent":"Mara","theme":"the bread","source":"the flour"}},{"label":"B","roles":{"agent":"Mara","theme":"the bread","instrument":"the flour"}}])
A("HB21","AskIf","pos","past",[{"label":"A","roles":{"agent":"the smith","theme":"a wall","place":"the mill","side":"the stone"},"note":"stone as material, no legend role"},{"label":"B","roles":{"agent":"the smith","theme":"a wall","place":"the mill","instrument":"the stone"}}])
A("HB22","Assert","neg","past",[{"label":"A","roles":{"agent":"Ada","theme":"the hinge","beneficiary":"the gate"}},{"label":"B","roles":{"agent":"Ada","theme":"the hinge"},"note":"hinge meant for the gate"}])
A("HB23","Assert","pos","past",[{"label":"A","roles":{"agent":"Tom","place":"the mill","side":"the miller"}},{"label":"B","roles":{"agent":"Tom","place":"the mill"},"also":[{"event":"Labour","agent":"the miller","place":"the mill"}]}])
A("HB24","AskIf","pos","past",[{"label":"A","roles":{"agent":"Mara","theme":"the stew","side":"Tom"}},{"label":"B","roles":{"agent":"Mara","theme":"the stew"},"note":"the stew belongs to Tom"}])
A("HB25","Assert","neg","past",[{"label":"A","roles":{"agent":"I","place":"the inn"},"note":"'near the mill' modifies the inn"},{"label":"B","roles":{"agent":"I","place":"the mill"},"note":"place is near the mill"}])
A("HB26","Assert","pos","past",[{"label":"A","roles":{"agent":"Tom","recipient":"Ada","topic":"the bread"},"also":[{"event":"Aid","agent":"Tom","recipient":"Bran","topic":"the bread"}]},{"label":"B","roles":{"agent":"Tom","recipient":["Ada","Bran"],"topic":"the bread"}}])
A("HB27","AskIf","pos","past",[{"label":"A","roles":{"agent":"the old man","place":"the inn"},"note":"by the fire modifies the inn"},{"label":"B","roles":{"agent":"the old man","place":"the fire"},"note":"at the inn"}])
A("HB28","Assert","pos","past",[{"label":"A","roles":{"agent":"Ada","topic":"hello","recipient":"Tom","place":"the mill"}},{"label":"B","roles":{"agent":"Ada","topic":"hello","recipient":"Tom"},"note":"Tom at the mill"}])
A("HB29","AskIf","pos","past",[{"label":"A","roles":{"agent":"Tom","recipient":"the miller","topic":"the price","beneficiary":"Ada"}},{"label":"B","roles":{"agent":"Tom","recipient":"the miller","topic":"the price"},"note":"asked on behalf of Ada"}])
A("HB30","Assert","pos","past",[{"label":"A","roles":{"agent":"Ada","topic":"the miller lied about the price"}},{"label":"B","roles":{"agent":"Ada","topic":"the miller lied"},"note":"'about the price' attaches to Say or to lied"}])
A("HB31","AskIf","pos","past",[{"label":"A","roles":{"agent":"Ada","recipient":"Tom","topic":"she was ill"}},{"label":"B","roles":{"agent":"Mara","recipient":"Tom","topic":"she was ill"},"note":"she = Mara"}],refs=[["she","Mara"]])
A("HB32","Request","pos","now",[{"label":"A","roles":{"agent":"you","recipient":"Tom","topic":"the bell","place":"the inn"}},{"label":"B","roles":{"agent":"you","recipient":"Tom","topic":"the bell"},"note":"bell at the inn"}])
A("HB33","AskIf","pos","now",[{"label":"A","roles":{"agent":"Tom","recipient":"Ada","amount":"money","purpose":"the bread","place":"the stall"}},{"label":"B","roles":{"agent":"Tom","recipient":"Ada","amount":"money"},"note":"bread at the stall is a modifier"}])
A("HB34","Assert","pos","past",[{"label":"A","roles":{"agent":"Ada","recipient":"the miller","amount":"five coins","purpose":"the flour"}},{"label":"B","roles":{"agent":"Ada","recipient":"the miller","amount":"five coins","purpose":"the flour"},"note":"same roles; 'for the flour' read as price (expected meaning lists price)"}])
A("HB35","Assert","neg","now",[{"label":"A","roles":{"agent":"I","recipient":["the baker","the smith"],"amount":"three coins"}},{"label":"B","roles":{"agent":"I","recipient":["the baker","the smith"],"amount":"three coins"},"note":"joint debt"}])
A("HB36","AskIf","pos","past",[{"label":"A","roles":{"agent":"Bran","recipient":"Tom","amount":"the money Bran owed Ada"}},{"label":"B","roles":{"agent":"Bran","recipient":"Tom","amount":"the money Tom owed Ada"}}])

# ---- finalise: amounts as objects with unit and number; write handwritten_roles.tsv ----
NUMW = {"two": 2, "three": 3, "five": 5, "ten": 10}
def fix(d):
    if isinstance(d, dict):
        out = {}
        for k, v in d.items():
            if k == "amount" and isinstance(v, str):
                w = v.split()
                n = NUMW.get(w[0]) if w else None
                out[k] = {"filler": v, "unit": "coin" if (v.endswith("coins") or v.endswith("coin")) else None, "number": n}
            else:
                out[k] = fix(v)
        return out
    if isinstance(d, list): return [fix(x) for x in d]
    return d
ids = sorted(R)
want = ["HW%02d" % i for i in range(1, 67)] + ["HA%02d" % i for i in range(1, 13)] + ["HB%02d" % i for i in range(1, 37)]
missing = [i for i in want if i not in R]
extra = [i for i in R if i not in want]
if missing or extra:
    print("MISSING", missing, "EXTRA", extra); sys.exit(1)
with io.open(os.path.join(HERE, "handwritten_roles.tsv"), "w", encoding="utf-8", newline="\n") as f:
    f.write("id\texpected_roles\n")
    for i in want:
        f.write(i + "\t" + json.dumps(fix(R[i]), ensure_ascii=False, sort_keys=True) + "\n")
print("wrote", len(want), "rows")
