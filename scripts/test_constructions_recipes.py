"""Tests of the recipe shapes of scripts/constructions.py (CONTRACTS C1 and the R2 forms of crates/lingua/src/english/graph/
bind.rs), of the recipe field that `audit --missing-proofs` uses, and of the class column of a none-rows file (ID B03F).
The shape tests read no file. The checkout test only reads the grammar texts; the others work on disposable copies.
"""
import sys
import unittest
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from constructions_kit import sources as sources_kit  # noqa: E402
from constructions_kit.grammar import RECIPE, has_recipe  # noqa: E402
from constructions_testkit import REPO, WriteCase, run  # noqa: E402

R2_FORMS = {
    "meaning": ["AskWh Cost t=now a=state", "AskIf Have m=can", "AskIf Go t=@x a=ong", "AskWh Do t=fut m=must",
                "AskIf Have t=@x", "Assert Have neg", "AskIf @v:Conflict:base t=past", "AskWh @v:Conflict:past t=past",
                "AskIf graph n0 Op Not n1 | n1 Ev Be theme:n2 quality:n3 t:@x a:state | n2 ?b | n3 En D Shut"],
    "bind": ["theme <- o : Thing|Material", "goal <- g : Ref(Place)", "q <- q : Word(Quality)",
             "place <- Rest.Pp.o : Place opt", "agent <- a : Ref"],
    "fixed": ["place = desc Place given", "theme = desc Year", "agent = unknown", "goal = asked"],
    "require": ['QUANT = "many"|"much"', 'Rest.Pp.p = "at"|"in" opt', 'x = "do"|"does"|"did"'],
}
NOT_RECIPES = {"meaning": ["Assert", "AskWh t=now"], "bind": ["theme <- o", "theme <- o : "], "fixed": ["place = desc"]}
ROWS = "none-rows.tsv"


class RecipeShapes(unittest.TestCase):
    def test_the_r2_recipe_forms_have_the_shape_the_compiler_reads(self):
        for key, values in R2_FORMS.items():
            for value in values:
                self.assertIsNotNone(RECIPE[key].fullmatch(value), f"{key} {value} is a recipe line of the R2 texts")

    def test_a_recipe_line_without_its_event_or_its_roles_is_still_refused_by_the_shape_check(self):
        for key, values in NOT_RECIPES.items():
            for value in values:
                self.assertIsNone(RECIPE[key].fullmatch(value), f"{key} {value} has no shape")

    def test_has_recipe_is_true_for_a_meaning_line_and_false_for_a_means_tag(self):
        self.assertTrue(has_recipe({"semantics": ["direction input", "meaning Assert Have neg"]}))
        self.assertFalse(has_recipe({"semantics": ["direction input"]}))
        self.assertFalse(has_recipe({"semantics": []}))


class RealGrammarGroups(unittest.TestCase):
    def test_the_grammar_and_questions_texts_compile_with_their_recipe_lines(self):
        # Before this round the shape check refused their recipe lines, so the groups were missing from the inventory.
        sources, problems = sources_kit.discover(REPO)
        groups = sources_kit.load_groups(sources, problems)
        self.assertEqual(problems, [])
        self.assertIn("grammar", groups)
        self.assertIn("questions", groups)
        there_is = [c for c in groups["grammar"].grammar.constructions if c["name"] == "there-is"][0]
        self.assertTrue(has_recipe(there_is))


class AuditUsesTheRecipeField(WriteCase):
    def audit(self, *extra):
        return run(self.root, "audit", "--missing-proofs", *extra)

    def findings(self, out):
        return {f["id"]: f["reasons"] for f in out["findings"]}

    def test_a_recipe_construction_with_no_example_is_reported_for_the_example_only(self):
        self.append_construction("\nconstruction recipe-bare\n  seq PRON:S END\n  meaning Assert Have neg\n"
                                 "  bind theme <- S.h : Thing|Material\n  fixed agent = unknown\n  direction input\n")
        code, out = self.audit()
        self.assertEqual(self.findings(out)["en/grammar:recipe-bare"], ["no_example"], out)

    def test_a_construction_that_keeps_its_means_beside_a_recipe_is_not_reported_as_no_recipe(self):
        self.append_construction("\nconstruction both-kept\n  seq PRON:S END\n  means tell\n  meaning Assert Have\n"
                                 "  fixed agent = unknown\n  example I have it.\n")
        code, out = self.audit()
        self.assertNotIn("no_recipe", self.findings(out).get("en/grammar:both-kept", []), out)


class NoneRowsClassColumn(WriteCase):
    EMPTY_NONE = "\nconstruction empty-two\n  seq PRON:S END\n  means none\n  example Me.\n"

    def audit(self, text):
        self.append_construction(self.EMPTY_NONE)
        self.write(ROWS, text)
        return run(self.root, "audit", "--missing-proofs", "--none-rows", str(self.root / ROWS))

    def test_the_class_is_read_from_the_class_column_named_in_the_header(self):
        code, out = self.audit("id\tline\tclass\tmeaning today\ni-see\t13\tintentional-none\tnowhere\n"
                               "empty-two\t12\tintentional-none\tnowhere\n")
        self.assertEqual(out["summary"]["means_none_unclassified"], 0, out)
        self.assertEqual(out["none_rows_unused"], [], out)

    def test_a_line_number_in_the_second_column_does_not_classify_a_row_with_an_empty_class(self):
        code, out = self.audit("id\tline\tclass\tmeaning today\ni-see\t13\tintentional-none\tnowhere\n"
                               "empty-two\t12\t\tnowhere\n")
        self.assertEqual(out["summary"]["means_none_unclassified"], 1, out)


if __name__ == "__main__":
    unittest.main()
