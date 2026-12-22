"""Controls for the fixed conversation suite. Run with python -I scripts/test_check_talk.py."""

import hashlib
import re
from pathlib import Path
import runpy
import subprocess
import sys
import unittest


checker = runpy.run_path(str(Path(__file__).with_name("check-talk.py")))
source = checker["FIXTURE"].read_text(encoding="utf-8-sig")
suite = checker["cases"](source)
BASE = dict(change="none", counterpart="none", obligations="none")
HEADER = "sp:speaker ad:addressee c:Sure s:None | n0"


def check(case, turn, text, fields, duplicates=()):
    return checker["check_directives"](suite[case], turn, text, fields, duplicates)


class TalkChecks(unittest.TestCase):
    def test_missing_or_duplicate_evidence_never_counts_as_an_explicit_none(self):
        for key in (*checker["TRACE_CHECKS"], *checker["EFFECTS"], "basis", "chosen", "decision"):
            case = {"checks": {1: [(key, re.compile("none"))]}}
            field = {"basis": "stage.source", "decision": "reply"}.get(key, key)
            fields = {"choice_schema": "1", field: "basis=none" if key == "basis" else "none"}
            verdict = checker["unobserved"]
            self.assertEqual(verdict(case, 1, fields), [])
            self.assertEqual(verdict(case, 1, fields, (field,)), [field])
            fields[field] = "unobserved"
            self.assertEqual(verdict(case, 1, fields), [field])
            del fields[field]
            self.assertEqual(verdict(case, 1, fields), [field])
            self.assertTrue(checker["check_directives"](case, 1, "", fields))

    def test_delivered_parts_are_distinct_from_the_planned_reply(self):
        case = {"checks": {1: [("delivered_parts", re.compile(r"\d+:0 mcl1 Assert"))]}}
        fields = dict(BASE, choice_schema="1", delivered_parts=f"42:0 mcl1 Assert {HEADER}",
                      reply=f"mcl1 AskIf {HEADER}")
        check_parts = checker["check_directives"]
        self.assertFalse(check_parts(case, 1, "", fields))
        self.assertTrue(check_parts(case, 1, "", dict(fields, delivered_parts="none")))
        self.assertTrue(check_parts(case, 1, "", dict(fields, choice_schema="2")))
        self.assertTrue(check_parts(case, 1, "", fields, {"delivered_parts"}))

    def test_complex_questions_are_fixed_and_independent(self):
        data = checker["COMPLEX"].read_text(encoding="utf-8-sig")
        questions = checker["cases"](data, complex_inputs=True)
        prompts = "\n".join("|".join((c["id"], c["role"], *c["lines"])) for c in questions.values())
        self.assertEqual(hashlib.sha256(prompts.encode()).hexdigest(),
                         "46702156a1832648062fe5c40420fcc20618b4841e3fd6bcd93d25b8cdc32c85")
        self.assertEqual(sum(len(c["lines"]) for c in questions.values()), 50)
        with self.assertRaises(ValueError):
            checker["cases"](data)
        with self.assertRaises(ValueError):
            checker["cases"](data + "\nsay Hello.\n", complex_inputs=True)
        for half in ("I am 47.", "I work at Sarner Goods."):
            self.assertIn("meaning", checker["check_directives"](questions["x31"], 1, half, BASE))
        pair = "I am 47. I work at Sarner Goods."
        fields = dict(BASE, chosen=f"mcl1 AskWh {HEADER} Ev Labour agent:n1 place:n2 | n1 En addressee | n2 En asked")
        for wrong in ("", "coordinated-questions, earlier <missing>, final direct",
                      f"coordinated-questions, earlier {fields['chosen']}, final direct"):
            self.assertIn("wrong earlier question",
                          checker["check_directives"](questions["x31"], 1, pair, dict(fields, choice=wrong)))
        fields["choice"] = (f"coordinated-questions, earlier mcl1 AskWh {HEADER} Ev Have agent:n1 theme:n2 amount:n3"
                            " | n1 En addressee | n2 En D Year | n3 En asked, final direct")
        self.assertFalse(checker["check_directives"](questions["x31"], 1, pair, fields))
        self.assertIn("wrong composition",
                      checker["check_directives"](questions["x31"], 1, pair, fields, {"choice"}))
        modern = dict(fields, choice_schema="1", composition="coordinated-questions",
                      earlier=fields["choice"].split(", earlier ", 1)[1].split(", final ", 1)[0])
        modern["choice"] = "description can change without changing the trace fields"
        self.assertFalse(checker["check_directives"](questions["x31"], 1, pair, modern))
        self.assertIn("wrong earlier question",
                      checker["check_directives"](questions["x31"], 1, pair, modern, {"earlier"}))
        swapped = "The well is west of here. Head east from here to the inn."
        self.assertIn("meaning", checker["check_directives"](questions["x36"], 1, swapped, BASE))

    def test_prompts_roles_and_order_are_fixed(self):
        prompts = "\n".join("|".join((c["id"], c["role"], *c["bystanders"], *c["commands"])) for c in suite.values())
        self.assertEqual(hashlib.sha256(prompts.encode()).hexdigest(),
                         "e5f8e56eecd8479e52879b26d452d10f232b5c414e816caa448383be81dfe511")
        self.assertEqual(sum(len(c["lines"]) for c in suite.values()), 281)

    def test_the_listener_switch_requires_the_bystanders_reply(self):
        case = suite["d12"]
        self.assertEqual(case["bystanders"], ["smith at 3"])
        self.assertEqual(case["commands"][1:3], ["/whisper Do you have any apples?", "/to Alta What did I ask you?"])
        fields = dict(BASE, speaker="Alta", reply=f"mcl1 Assert {HEADER.replace('c:Sure', 'c:DontKnow')} En unknown")
        self.assertFalse(check("d12", 3, "I don't know.", fields))
        self.assertIn("wrong speaker", check("d12", 3, "I don't know.", dict(fields, speaker="Wina")))
        self.assertIn("rejected reply", check("d12", 3, "I don't know about apples.", fields))

    def test_every_turn_has_one_check_for_each_observed_effect(self):
        for case in suite.values():
            for checks in case["checks"].values():
                for effect in checker["EFFECTS"]:
                    self.assertEqual(sum(k == effect for k, _ in checks), 1)

    def test_all_nine_sales_and_the_one_promise_are_explicit(self):
        sales = {("d06", 6), ("d10", 3), ("d20", 3), ("c01", 4), ("c02", 4),
                 ("c03", 5), ("c04", 3), ("c05", 3), ("c15", 5)}
        for effect, expected in (("change", sales), ("counterpart", sales), ("obligations", {("d19", 3)})):
            actual = {(case["id"], turn) for case in suite.values() for turn, checks in case["checks"].items()
                      if any(k == effect and not pattern.fullmatch("none") for k, pattern in checks)}
            self.assertEqual(actual, expected, effect)

    def test_missing_and_duplicate_values_are_not_no_change(self):
        self.assertFalse(check("c08", 5, "I use the hammer for work.", BASE))
        for key in checker["EFFECTS"]:
            with self.subTest(key=key):
                partial = dict(BASE)
                del partial[key]
                self.assertTrue(check("c08", 5, "I use the hammer for work.", partial))
                why = "".join(f"  {k}: {v}\n" for k, v in BASE.items()) + f"  {key}: none\n"
                fields, duplicates = checker["_trace_fields"](why)
                self.assertTrue(check("c08", 5, "I use the hammer for work.", fields, duplicates))
                with self.assertRaises(ValueError):
                    checker["cases"](source + f"\n# {key} 1 none\n# {key} 1 none\n")

    def test_refusal_needs_negative_words_and_a_negative_event(self):
        reply = f"mcl1 Assert {HEADER} Ev Sell agent:n1 theme:n2 neg | n1 En speaker | n2 En D Hammer given"
        line = "I don't sell the hammer."
        fields = dict(BASE, reply=reply)
        self.assertFalse(check("c08", 1, line, fields))
        self.assertTrue(check("c08", 1, "I sell hammers.", fields))
        self.assertTrue(check("c08", 1, line, dict(fields, reply=reply.replace(" neg", ""))))
        self.assertTrue(check("c08", 1, line, dict(fields, obligations="loan +1")))

    def test_the_seller_and_the_workplace_have_separate_accounts(self):
        sale = dict(BASE, change="coins -3, owned loaf +2", counterpart="resident coins +3, resident loaf -2",
                    chosen=f"mcl1 Promise {HEADER} Ev Take agent:n1 theme:n2 | n1 En speaker | n2 En D Bread x2 given",
                    reply=f"mcl1 Accept {HEADER} Ev Sell agent:n1 theme:n2 | n1 En speaker | n2 En D Bread given")
        self.assertFalse(check("c01", 4, "Here you are.", sale))
        for side in ("none", "workplace coins +3, resident loaf -2", "resident coins +3, resident loaf -1"):
            self.assertTrue(check("c01", 4, "Here you are.", dict(sale, counterpart=side)))
        self.assertTrue(check("c01", 4, "Here you are.", dict(sale, change="none")))

    def test_a_promise_is_not_a_delivery(self):
        offer = (f"mcl1 Promise {HEADER} Ev Bring agent:n1 theme:n2 recipient:n3 time:n4 t:fut"
                 " | n1 En speaker | n2 En D Wood | n3 En addressee | n4 En D Tomorrow")
        fields = dict(BASE, chosen=offer, obligations="promise +1")
        self.assertFalse(check("d19", 3, "Thanks.", fields))
        self.assertTrue(check("d19", 3, "Thanks.", dict(fields, obligations="kept +1")))
        self.assertTrue(check("d19", 3, "Thanks.", dict(fields, change="owned wood -1")))

    def test_remembering_a_sale_keeps_the_past_and_cannot_charge_again(self):
        said = "Yes, a moment ago. I sold you two loaves for 3 coins."
        asked = (f"mcl1 AskIf {HEADER} Ev Buy agent:n1 theme:n2 source:n3 t:past"
                 " | n1 En speaker | n2 En D Bread x2 | n3 En addressee")
        event = (f"mcl1 Accept {HEADER} Ev Sell agent:n1 theme:n2 recipient:n3 amount:n4 t:past a:done"
                 " | n1 En speaker | n2 En D Bread x2 | n3 En addressee | n4 Nu 3c")
        fields = dict(BASE, chosen=asked, reply=event, choice_schema="1", deeds="none")
        self.assertFalse(check("d10", 4, said, fields))
        for changed in (event.replace(" t:past", ""), event.replace("3c", "4c"), event.replace("x2", "x1")):
            self.assertTrue(check("d10", 4, said, dict(fields, reply=changed)))
        self.assertTrue(check("d10", 4, said, dict(fields, change="coins -3, owned loaf +2")))
        self.assertIn("wrong deeds", check("d10", 4, said, dict(fields, deeds="applied sell thing=3 qty=2 coins=3")))

    def test_a_topic_shift_cannot_keep_a_request_for_completion_open(self):
        chosen = f"mcl1 AskWh {HEADER} Ev Labour agent:n1 | n1 En addressee"
        fields = dict(BASE, choice_schema="1", chosen=chosen, open_question="none")
        self.assertFalse(check("d07", 2, "I work at a forge.", fields))
        self.assertIn("wrong open question", check("d07", 2, "I work at a forge.", dict(fields, open_question="open")))


EXCHANGE_TEXT = checker["EXCHANGE"].read_text(encoding="utf-8-sig")
EXCHANGE_HEADER = checker["EXCHANGE_HEADER"]


class ExchangeSuite(unittest.TestCase):
    def setUp(self):
        self.exchange = checker["cases"](EXCHANGE_TEXT, exchange=True)

    def test_unspecified_buying_desire_checks_roles_and_the_selected_reader(self):
        message = ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n7 n3"
                   " | n3 Ev Buy theme:n5 agent:n7 | n5 En D Thing | n7 En addressee")
        fields = dict(BASE, reader="turn", chosen=message, deeds="none", choice_schema="1", reply=f"mcl1 Assert {HEADER} En unknown")
        check_turn = lambda trace: checker["check_directives"](self.exchange["w05"], 2, "What are you offering?", trace)
        self.assertFalse(check_turn(fields))
        # as a question is read today: not known, and the purchase still to come
        asked = message.replace("c:Sure", "c:DontKnow").replace("agent:n7", "agent:n7 t:fut")
        self.assertFalse(check_turn(dict(fields, chosen=asked)))
        separate = message.replace("agent:n7", "agent:n1") + " | n1 En addressee"
        self.assertFalse(check_turn(dict(fields, chosen=separate)))
        for wrong in [separate.replace("n1 En addressee", "n1 En speaker"), message.replace("D Thing", "D Bread"),
                      message.replace("agent:n7", "agent:n7 source:n7")]:
            self.assertIn("wrong chosen projection", check_turn(dict(fields, chosen=wrong)))
        self.assertIn("wrong reader", check_turn(dict(fields, reader="legacy")))

    def test_desire_holder_can_differ_from_buyer(self):
        message = ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2"
                   " | n1 En addressee | n2 Ev Buy agent:n3 theme:n4 | n3 En speaker | n4 En D Grain")
        def check_graph(graph):
            fields = dict(BASE, chosen=graph, choice_schema="1", deeds="none")
            return checker["check_directives"](self.exchange["x04"], 1, "Ask the farmer.", fields)
        self.assertFalse(check_graph(message))
        for wrong in ("n1 En addressee", "n3 En speaker", "n4 En D Grain"):
            self.assertIn("wrong chosen projection", check_graph(message.replace(wrong, wrong.split()[0] + " En unknown")))

    def test_the_exchange_file_parses_with_its_own_header_and_shape(self):
        self.assertGreaterEqual(len(self.exchange), 20)
        for case in self.exchange.values():
            with self.subTest(case=case["id"]):
                self.assertRegex(case["id"], r"^[wx]\d\d[a-z]?$")
                self.assertTrue(case["goal"])
                self.assertTrue(1 <= len(case["lines"]) <= 10)
                self.assertNotIn("wina", case["role"].lower())
                self.assertNotIn("wina", " ".join(case["lines"]).lower())

    def test_every_turn_asserts_no_deed_and_one_of_each_effect(self):
        for case in self.exchange.values():
            for turn in range(1, len(case["lines"]) + 1):
                kinds = [kind for kind, _ in case["checks"][turn]]
                with self.subTest(case=case["id"], turn=turn):
                    self.assertIn("deeds", kinds)
                    for effect in checker["EFFECTS"]:
                        self.assertEqual(kinds.count(effect), 1)

    def test_every_exchange_turn_detects_mutated_and_unobserved_effects(self):
        for case in self.exchange.values():
            for turn, checks in case["checks"].items():
                for kind, pattern in checks:
                    if kind not in ("deeds", *checker["EFFECTS"]):
                        continue
                    with self.subTest(case=case["id"], turn=turn, kind=kind):
                        single = {"checks": {turn: [(kind, pattern)]}}
                        fields = {"choice_schema": "1", kind: "none"}
                        check_one = checker["check_directives"]
                        evidence = checker["unobserved"]
                        self.assertEqual(check_one(single, turn, "", fields), [])
                        self.assertEqual(evidence(single, turn, fields), [])
                        fields[kind] = "applied"
                        self.assertTrue(check_one(single, turn, "", fields))
                        self.assertEqual(evidence(single, turn, fields), [])
                        self.assertEqual(evidence(single, turn, fields, (kind,)), [kind])
                        del fields[kind]
                        self.assertEqual(evidence(single, turn, fields), [kind])

    def test_the_header_is_required_and_exact(self):
        bad = [
            EXCHANGE_TEXT.replace(EXCHANGE_HEADER, "suite conversations-50"),
            EXCHANGE_TEXT.replace(EXCHANGE_HEADER + "\n", ""),
            EXCHANGE_TEXT.replace(EXCHANGE_HEADER, EXCHANGE_HEADER + "\n" + EXCHANGE_HEADER),
            EXCHANGE_TEXT.replace(EXCHANGE_HEADER, "suite exchange-control"),
        ]
        for text in bad:
            with self.subTest(text=text[:60]):
                with self.assertRaises(ValueError):
                    checker["cases"](text, exchange=True)
        header_late = "scenario w90\n# goal A late header.\nresident role keeper\nsay Hi.\n" + EXCHANGE_HEADER + "\n"
        with self.assertRaises(ValueError):
            checker["cases"](header_late, exchange=True)
        with self.assertRaises(ValueError):
            checker["cases"](EXCHANGE_TEXT, exchange=True, complex_inputs=True)

    def test_the_other_suites_refuse_the_exchange_header(self):
        with self.assertRaises(ValueError):
            checker["cases"](EXCHANGE_TEXT)
        with self.assertRaises(ValueError):
            checker["cases"](EXCHANGE_TEXT, complex_inputs=True)

    def test_a_seed_and_a_clock_time_are_read_only_in_the_exchange_suite(self):
        text = EXCHANGE_TEXT + ("\nscenario x90\n# goal A scenario with its own seed and clock time.\n"
                                "resident role keeper\nseed 2\ntime 09:30\nsay Hi.\n")
        case = checker["cases"](text, exchange=True)["x90"]
        self.assertEqual((case["seed"], case["time"]), (2, "09:30"))
        self.assertEqual(checker["setup_lines"](case), ["/seed 2", "/time 09:30", "/cast keeper"])
        for bad in ("seed 2\nseed 3", "time 25:00", "time 9:30", "seed x"):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError):
                    checker["cases"](text.replace("seed 2\ntime 09:30", bad), exchange=True)
        bare = checker["cases"](EXCHANGE_TEXT, exchange=True)["w01"]
        self.assertEqual(checker["setup_lines"](bare), ["/cast keeper"])
        with self.assertRaises(ValueError):
            checker["cases"](source.replace("scenario d01\n", "scenario d01\nseed 2\n", 1))

    def test_the_old_suite_keeps_its_setup_lines(self):
        self.assertEqual(checker["setup_lines"](suite["d12"]),
                         ["/cast " + suite["d12"]["role"], "/add smith at 3"])

    def test_a_universal_refusal_fails_the_control_that_needs_a_price(self):
        case = self.exchange["x01"]
        fields = dict(BASE, choice_schema="1", deeds="none",
                      chosen=f"mcl1 AskIf {HEADER} Ev Buy agent:n1 theme:n2 | n1 En addressee | n2 En D Flour")
        self.assertIn("meaning", checker["check_directives"](case, 1, "I don't sell flour.", fields))
        self.assertIn("meaning", checker["check_directives"](case, 1, "I'm busy.", fields))
        self.assertFalse(checker["check_directives"](case, 1, "I'd pay 5 coins for flour.", fields))

    def test_a_reversed_question_is_rejected_in_the_direction_group(self):
        case = self.exchange["x03"]
        fields = dict(BASE, choice_schema="1", deeds="none",
                      chosen=f"mcl1 AskIf {HEADER} Ev Buy agent:n1 theme:n2 | n1 En addressee | n2 En D Grain")
        self.assertFalse(checker["check_directives"](case, 1, "I'd buy it for two coins.", fields))
        self.assertIn("rejected reply", checker["check_directives"](case, 1, "I'll sell you grain.", fields))

    def graph_failures(self, case, turn, graph, key="chosen"):
        fields = dict(BASE, choice_schema="1", deeds="none", **{key: graph})
        return checker["check_directives"](self.exchange[case], turn, "Hm.", fields)

    def test_the_new_scenarios_parse_with_graph_relation_checks(self):
        for name in ("w10b", "x12", "x12a"):
            self.assertIn(name, self.exchange)
        self.assertEqual(len(self.exchange["x12"]["steps"]), 3)
        self.assertEqual(len(self.exchange["x12a"]["steps"]), 1)
        kinds = {}
        for case in self.exchange.values():
            for turn, checks in case["checks"].items():
                for kind, pattern in checks:
                    if kind == "mcl":
                        kinds[(case["id"], turn)] = pattern
        for key in (("w08", 2), ("w09", 2), ("w10", 1), ("w10b", 2), ("w10b", 3), ("x12", 1), ("x12a", 1),
                    ("x13", 1), ("x14", 1), ("x15", 1)):
            self.assertIn(key, kinds)
        self.assertIn("projection", [k for k, _ in self.exchange["w09"]["checks"][1]])
        self.assertEqual(self.exchange["w10"]["lines"][0], "Do you sell anything?")
        self.assertNotIn("AskWh", " ".join(p.pattern for k, p in self.exchange["w10"]["checks"][1] if k == "chosen"))
        for case in ("w10b", "x12", "x12a"):
            for turn, checks in self.exchange[case]["checks"].items():
                self.assertIn("deeds", [k for k, _ in checks])

    def test_a_bad_mcl_spec_is_refused_when_the_fixture_is_read(self):
        for bad in ("# mcl 1 chosen AskIf", "# mcl 1 nowhere AskIf Buy", "# mcl 1 chosen AskIf Buy(agent=)",
                    "# mcl 1 chosen AskIf Buy(agent=addressee", "# mcl x chosen AskIf Buy", "# mcl 1 chosen AskIf Buy ?"):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError):
                    checker["cases"](EXCHANGE_TEXT + "\nscenario x91\n# goal G.\nresident role keeper\n"
                                     + bad + "\nsay Hi.\n", exchange=True)

    def test_opposite_signs_of_one_flag_on_one_node_are_refused(self):
        for bad in ("Sell+neg-neg", "Sell-neg+neg", "Sell+neg-x+neg-neg", "$v+neg-neg", "Say(agent=speaker, topic=Steal+neg-neg)"):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError) as caught:
                    checker["cases"](EXCHANGE_TEXT + "\nscenario x91\n# goal G.\nresident role keeper\n# mcl 1 chosen Assert "
                                     + bad + "\nsay Hi.\n", exchange=True)
                self.assertRegex(str(caught.exception), r"^line \d+: invalid mcl spec in x91: ")
                self.assertIn("neg", str(caught.exception))

    def test_a_repeated_flag_with_the_same_sign_is_harmless_and_nested_nodes_may_differ(self):
        for good in ("Sell+neg+neg", "Say+neg(speaker, topic=Steal-neg)", "Say-neg(speaker, topic=Steal+neg)"):
            with self.subTest(good=good):
                checker["cases"](EXCHANGE_TEXT + "\nscenario x91\n# goal G.\nresident role keeper\n# mcl 1 chosen Assert "
                                 + good + "\nsay Hi.\n", exchange=True)

    def test_a_graph_directive_needs_its_field_and_a_known_schema(self):
        good = ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee"
                " | n2 Ev Buy agent:n1 theme:n3 | n3 En D Flour")
        self.assertNotIn("wrong chosen relation", self.graph_failures("w08", 2, good))
        fields = dict(BASE, deeds="none", chosen=good)
        case = self.exchange["w08"]
        self.assertIn("missing chosen MCL", checker["check_directives"](case, 2, "Hm.", fields))
        self.assertIn("missing chosen MCL", checker["check_directives"](case, 2, "Hm.", dict(fields, choice_schema="1"), {"chosen"}))
        self.assertEqual(checker["unobserved"](case, 2, dict(fields, choice_schema="1", chosen="", reply="x")), ["chosen"])
        self.assertEqual(checker["unobserved"](case, 2, dict(fields, choice_schema="1", reply="x")), [])

    def test_buying_graphs_with_reversed_roles_fail_wina_style_controls(self):
        wish = ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n1 n2 | n1 En addressee"
                " | n2 Ev Buy agent:n1 theme:n3 | n3 En D {goods}")
        renumbered = ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Op Wants n9 n4 | n4 Ev Buy theme:n2 agent:n9"
                      " | n2 En D {goods} | n9 En addressee")
        for case, goods in (("w08", "Flour"), ("w08", "Thing"), ("w09", "Thing")):
            for text in (wish, renumbered):
                self.assertNotIn("wrong chosen relation", self.graph_failures(case, 2, text.format(goods=goods)))
        bad = {
            "player buys from the keeper, no Wants": ("mcl1 AskIf sp:speaker ad:addressee c:Sure s:None | n0 Ev Buy agent:n1 theme:n2"
                                                      " source:n3 | n1 En speaker | n2 En D Bread | n3 En addressee"),
            "holder is the speaker": wish.replace("n1 En addressee", "n1 En speaker"),
            "buyer is the speaker": wish.replace("agent:n1", "agent:n4") + " | n4 En speaker",
            "wrong goods in w09": wish.format(goods="Flour"),
        }
        for label, graph in bad.items():
            with self.subTest(label=label):
                self.assertIn("wrong chosen relation",
                              self.graph_failures("w09" if "w09" in label else "w08", 2, graph.format(goods="Thing")))

    def test_negation_must_sit_on_the_concrete_node(self):
        head = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None"
        say_not_steal = f"{head} | n0 Ev Say agent:n1 topic:n2 | n1 En speaker | n2 Ev Steal agent:n3 theme:n4 neg | n3 En unknown | n4 En unknown"
        not_say_steal = f"{head} | n0 Ev Say agent:n1 topic:n2 neg | n1 En speaker | n2 Ev Steal agent:n3 theme:n4 | n3 En unknown | n4 En unknown"
        self.assertNotIn("wrong chosen relation", self.graph_failures("x13", 1, not_say_steal))
        self.assertNotIn("wrong chosen relation", self.graph_failures("x14", 1, say_not_steal))
        for case, graph in (("x13", say_not_steal), ("x14", not_say_steal),
                            ("x13", f"{head} | n0 Ev Steal agent:n1 theme:n2 neg | n1 En unknown | n2 En unknown"),
                            ("x14", f"{head} | n0 Ev Steal agent:n1 theme:n2 neg | n1 En unknown | n2 En unknown"),
                            ("x13", not_say_steal.replace("n2 Ev Steal agent:n3 theme:n4", "n2 Ev Steal agent:n3 theme:n4 neg")),
                            ("x14", say_not_steal.replace("n0 Ev Say agent:n1 topic:n2", "n0 Ev Say agent:n1 topic:n2 neg"))):
            self.assertIn("wrong chosen relation", self.graph_failures(case, 1, graph))

    def test_a_condition_must_link_buying_and_delivery_through_one_theme(self):
        head = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None"
        graph = (f"{head} | n0 Op If.open n1 n2 | n1 Ev Buy agent:n3 theme:n5 | n2 Ev Bring agent:n4 theme:n5"
                 " | n3 En speaker | n4 En addressee | n5 En D Flour")
        self.assertNotIn("wrong chosen relation", self.graph_failures("x15", 1, graph))
        for label, wrong in {
            "lone Buy": f"{head} | n0 Ev Buy agent:n1 theme:n2 | n1 En speaker | n2 En D Flour",
            "no delivery": graph.replace("n2 Ev Bring", "n2 Ev Sleep"),
            "separate themes": graph.replace("agent:n4 theme:n5", "agent:n4 theme:n6") + " | n6 En D Flour",
            "delivery by the speaker": graph.replace("agent:n4", "agent:n3"),
        }.items():
            with self.subTest(label=label):
                self.assertIn("wrong chosen relation", self.graph_failures("x15", 1, wrong))

    def test_the_relation_oracle_ignores_numbers_and_flags_reversed_roles(self):
        spec = checker["Mcl"]("chosen AskIf Wants(1=addressee, 2=Buy(agent=addressee, theme=Thing))")
        match = checker["graph_matches"]
        head = "mcl1 AskIf sp:speaker ad:addressee c:Sure s:None"
        base = f"{head} | n0 Op Wants n1 n2 | n1 En addressee | n2 Ev Buy agent:n1 theme:n3 | n3 En D Thing"
        self.assertTrue(match(base, spec))
        self.assertTrue(match(f"{head} | n0 Op Wants n8 n5 | n5 Ev Buy theme:n2 agent:n8 | n2 En D Thing | n8 En addressee", spec))
        self.assertTrue(match(base.replace("agent:n1", "agent:n4") + " | n4 En addressee", spec))
        self.assertFalse(match(base.replace("agent:n1", "agent:n4") + " | n4 En speaker", spec))
        self.assertFalse(match(base.replace("En addressee", "En speaker"), spec))
        self.assertFalse(match(base.replace("Op Wants", "Op Fears"), spec))
        self.assertFalse(match(base.replace("mcl1 AskIf", "mcl1 Assert"), spec))
        self.assertFalse(match(base + " | n3 En D Thing", spec))
        self.assertFalse(match("", spec))
        self.assertFalse(match("not a trace | n0 Op Wants n1 n2", spec))

    def test_the_oracle_handles_nesting_variables_and_the_any_root(self):
        head = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None"
        deep = f"{head} | n0 Ev Say agent:n1 topic:n2 | n1 En speaker | n2 Ev Steal agent:n3 theme:n4 neg | n3 En unknown | n4 En D Bread given"
        mcl = checker["Mcl"]
        match = checker["graph_matches"]
        self.assertTrue(match(deep, mcl("chosen Assert Say-neg(speaker, topic=Steal+neg(theme=Bread+given))")))
        self.assertFalse(match(deep, mcl("chosen Assert Steal")))
        self.assertTrue(match(deep, mcl("chosen Assert ~Steal+neg")))
        self.assertTrue(match(deep, mcl("chosen * ~Steal")))
        self.assertFalse(match(deep, mcl("chosen AskIf ~Steal")))
        self.assertFalse(match(deep, mcl("chosen Assert ~Steal-neg")))
        self.assertTrue(match(deep, mcl("chosen Assert Say(agent=$a, topic=Steal(agent=unknown))")))
        self.assertFalse(match(deep, mcl("chosen Assert Say(agent=$a, topic=Steal(agent=$a))")))
        self.assertEqual(checker["graph_messages"]("1:0 mcl1 Assert x | n0 En a; 2:0 mcl1 AskIf y | n0 En b", "delivered_parts"),
                         ["mcl1 Assert x | n0 En a", "mcl1 AskIf y | n0 En b"])

    def test_the_command_line_refuses_two_suites_at_once(self):
        script = Path(__file__).with_name("check-talk.py")
        result = subprocess.run([sys.executable, "-I", "-B", str(script), "--suite", "exchange", "--complex",
                                 "--engine", str(script), "--out", str(script.with_name("never-made"))],
                                capture_output=True, text=True)
        self.assertEqual(result.returncode, 2)
        self.assertIn("different suites", result.stderr)
        self.assertFalse(script.with_name("never-made").exists())


class FixtureTooling(unittest.TestCase):
    def test_misspelled_directive_is_an_error(self):
        text = (EXCHANGE_HEADER + "\nscenario x90\n# goal A.\nresident role keeper\n"
                "# chosne 1 ^mcl1\nsay Hi.\n")
        with self.assertRaises(ValueError) as caught:
            checker["cases"](text, exchange=True)
        self.assertEqual(str(caught.exception), "line 5: unknown directive `chosne`; did you mean `chosen`?")

    def test_prose_comment_stays_a_comment(self):
        text = (EXCHANGE_HEADER + "\nscenario x90\n# goal A.\nresident role keeper\n"
                "# Turn 2 repeats the wording of the lab.\n"
                "# mclx is named here as an example of a typo.\n"
                "say Hi.\n")
        found = checker["cases"](text, exchange=True)
        self.assertEqual([kind for kind, _ in found["x90"]["checks"][1]], list(checker["EFFECTS"]))

    def _cases_with(self, directive):
        text = (EXCHANGE_HEADER + "\nscenario x90\n# goal A.\nresident role keeper\n" + directive + "\nsay Hi.\n")
        return checker["cases"](text, exchange=True)["x90"]["checks"][1]

    def test_every_separator_variant_makes_the_check_or_an_error(self):
        for directive in ("# chosen 1 xyz", "# chosen\t1 xyz", "# chosen 1\txyz", "# chosen  1  xyz",
                          "# chosen \t 1 \t xyz", "# \tchosen 1 xyz"):
            with self.subTest(directive=directive):
                try:
                    checks = self._cases_with(directive)
                except ValueError:
                    continue
                self.assertEqual([(k, p.pattern) for k, p in checks if k == "chosen"], [("chosen", "xyz")])
        for bad in ("# chosen", "# chosen 1", "# chosen\t1", "# chosen\tx xyz", "# chosne\t1 xyz", "# chosne  1 xyz"):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError):
                    self._cases_with(bad)

    def test_a_tab_inside_a_pattern_is_kept(self):
        checks = self._cases_with("# chosen 1 a\tb")
        self.assertEqual([p.pattern for k, p in checks if k == "chosen"], ["a\tb"])

    def test_lint_attrs_reads_the_same_separators_as_the_parser(self):
        for separator in (" ", "\t", "  ", " \t "):
            text = f"# mcl{separator}1{separator}chosen AskIf ~Sell(agent=addressee)\n"
            with self.subTest(separator=separator):
                self.assertEqual(checker["lint_attrs"](text), dict(directives=1, no_polarity=1, no_tense=1, without_event=0))
        for bad in ("# mcl\t1", "# mcl 1"):
            with self.subTest(bad=bad):
                with self.assertRaises(ValueError):
                    checker["lint_attrs"](bad + "\n")

    def test_names_trailer_is_read(self):
        message = ("mcl1 Assert sp:speaker ad:addressee c:Sure s:None"
                   " | n0 Ev Say agent:n1 topic:n2 | n1 En speaker | n2 En D Steal given")
        parse = checker["parse_mcl"]
        self.assertIsNotNone(parse(message))
        self.assertEqual(parse(message + " | names Bran,Yora"), parse(message))
        self.assertIsNone(parse("mcl1 Assert sp:speaker ad:addressee c:Sure s:None | names Bran"))

    def test_lint_attrs_counts(self):
        text = ("# mcl 1 chosen AskIf ~Sell(agent=addressee)\n"
                "# mcl 1 chosen Assert Say+neg(speaker, topic=Steal-neg)\n"
                "# mcl 2 chosen * ~Flour\n"
                "# mcl 2 chosen AskWh ~Near(Shop|Store, Inn)\n"
                "# chosen 1 ^mcl1 AskIf .*\n")
        self.assertEqual(checker["lint_attrs"](text),
                         dict(directives=3, no_polarity=2, no_tense=3, without_event=1))


class GraphControlsSuite(unittest.TestCase):
    def test_each_controls_suite_needs_its_own_header_and_the_graph_controls_file_parses(self):
        file, header = checker["CONTROLS"]["graph-controls"]
        self.assertEqual(file.name, "graph-controls.txt")
        scenarios = checker["cases"](file.read_text(encoding="utf-8-sig"), exchange=True, header=header)
        self.assertEqual(len(scenarios), 18)
        with self.assertRaises(ValueError):
            checker["cases"](EXCHANGE_TEXT, exchange=True, header=header)
        with self.assertRaises(ValueError):
            checker["cases"](file.read_text(encoding="utf-8-sig"), exchange=True)


class OneFile(unittest.TestCase):
    HEAD = "suite all\n"

    def read(self, text):
        return checker["cases"](self.HEAD + text, exchange=True, header="suite all")

    def test_each_line_of_an_each_scenario_is_a_case_of_its_own_with_its_own_checks(self):
        found = self.read("scenario probe-hi\n# goal G\n# effects any\n# expect 2 bye\n# reject * huh\neach\n"
                          "resident role keeper\nmood anxiety=90\nsay Hi.\nsay Goodbye.\n")
        self.assertEqual(list(found), ["probe-hi-01", "probe-hi-02"])
        self.assertEqual([c["lines"] for c in found.values()], [["Hi."], ["Goodbye."]])
        self.assertEqual([[k for k, _ in c["checks"][1]] for c in found.values()], [["reject"], ["expect", "reject"]])
        self.assertTrue(all(c["steps"][0][1] == "/mood anxiety=90" for c in found.values()))

    def test_effects_must_stay_none_unless_the_talk_says_any(self):
        text = "scenario a\n# goal G\n{}resident role keeper\nsay Hi.\n"
        self.assertEqual(len(self.read(text.format(""))["a"]["checks"][1]), 3)
        self.assertEqual(self.read(text.format("# effects any\n"))["a"]["checks"][1], [])

    def test_a_talk_may_end_with_a_wait_and_with_nothing_else(self):
        text = "scenario a\n# goal G\nresident role keeper\nsay Hi.\n{}\n"
        self.assertEqual(self.read(text.format("wait 30s"))["a"]["steps"][-1][1], "/wait 30s")
        with self.assertRaises(ValueError):
            self.read(text.format("hunger 5"))

    def test_the_words_of_the_one_file_stay_out_of_the_other_suites(self):
        for extra in ("each\n", "# effects any\nwait 3m\n"):
            with self.assertRaises(ValueError):
                checker["cases"](f"{checker['EXCHANGE_HEADER']}\nscenario a01\n# goal G\nresident role keeper\nsay Hi.\n{extra}", exchange=True)

    def test_the_file_parses(self):
        file, header = checker["CONTROLS"]["all"]
        found = checker["cases"](file.read_text(encoding="utf-8-sig"), exchange=True, header=header)
        self.assertGreater(len(found), 1000)


if __name__ == "__main__":
    unittest.main()
