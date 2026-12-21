"""`audit --missing-proofs` (constructions-2): the constructions that lack a proof of their meaning (B03F).

A construction is a finding when it has no example sentence (`no_example`), when it has no recipe, i.e. it still states
its meaning as a `means` tag (`no_recipe`), or when it is `means none` and the rows of the none-rows file do not classify
it (`means_none_unclassified`). The rows file is tab-separated: the ID (qualified `en/GROUP:NAME`, or a bare name), then a
classification. A header row (first cell `id`) names the classification column: `class` or `classification`; without one
the classification is the second cell. `#` lines are skipped. The file is checked only when it exists.
"""
from .grammar import has_recipe, read_text
from .sources import qualified_id

REASONS = ("no_example", "no_recipe", "means_none_unclassified")
CLASS_HEADERS = ("class", "classification")


def read_none_rows(path):
    """{ID: classification} of the rows of a none-rows file; a row with no classification maps to ""."""
    rows, column = {}, 1
    for line in read_text(path).split("\n"):
        if not line.strip() or line.startswith("#"):
            continue
        cells = [cell.strip() for cell in line.split("\t")]
        if cells[0] == "id":
            column = next((i for i, head in enumerate(cells) if head in CLASS_HEADERS), 1)
            continue
        rows[cells[0]] = cells[column] if len(cells) > column else ""
    return rows


def missing_proofs(groups, none_rows=None):
    """(findings, summary, count, unused): findings in file order; `none_rows` None means the classification is not checked."""
    findings, summary, count = [], dict.fromkeys(REASONS, 0), 0
    known = set()
    for name, group in groups.items():
        for c in group.grammar.constructions:
            count += 1
            qid = qualified_id(name, c["name"])
            known.update((qid, c["name"]))
            reasons = []
            if not c["examples"]:
                reasons.append("no_example")
            if not has_recipe(c):
                reasons.append("no_recipe")
            if none_rows is not None and c["means"] == "none" and not (none_rows.get(qid) or none_rows.get(c["name"])):
                reasons.append("means_none_unclassified")
            for reason in reasons:
                summary[reason] += 1
            if reasons:
                findings.append({"id": qid, "file": c["path"], "line": c["file_line"], "reasons": reasons})
    unused = sorted(k for k in none_rows if k not in known) if none_rows is not None else []
    return findings, summary, count, unused
