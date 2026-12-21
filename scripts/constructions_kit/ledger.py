"""The ledger of the lingua-graph batch (B03F, R3): one row per construction, built from `inventory` (never by hand).

Columns, in this order: id, source_path, line, means_tag, recipe, direction, handler_anchors, none_class, dialogue_class,
static_status, runtime_status, next_action. The static columns come from the source text only; runtime_status is
UNMEASURED until a run measures the construction. none_class is read from none-rows.tsv, and dialogue_class from
dialogue-tags.tsv, when those files are in the same folder as the ledger (both are optional).

dialogue-tags.tsv is written by lane S1 of the same batch. Its format is not fixed yet, so it is read by its header: the key
column is named id, tag or means_tag, the class column class or dialogue_class. A file without those columns is a problem.
"""
from .anchors import UNKNOWN
from .audit import read_none_rows
from .grammar import read_text

COLUMNS = ("id", "source_path", "line", "means_tag", "recipe", "direction", "handler_anchors", "none_class",
           "dialogue_class", "static_status", "runtime_status", "next_action")
NONE_FILE, DIALOGUE_FILE = "none-rows.tsv", "dialogue-tags.tsv"
KEY_HEADERS, CLASS_HEADERS = ("id", "tag", "means_tag"), ("class", "dialogue_class")


def read_dialogue_tags(path):
    """({key: class}, problem): the rows of a dialogue-tags file keyed by its key column; a problem text when the header
    names no key or no class column (the rows are then empty)."""
    rows, columns = {}, None
    for line in read_text(path).split("\n"):
        if not line.strip() or line.startswith("#"):
            continue
        cells = [cell.strip() for cell in line.split("\t")]
        if columns is None:
            key = next((i for i, head in enumerate(cells) if head in KEY_HEADERS), None)
            cls = next((i for i, head in enumerate(cells) if head in CLASS_HEADERS), None)
            if key is None or cls is None:
                return {}, f"{path.name}: the header needs one of {', '.join(KEY_HEADERS)} and one of {', '.join(CLASS_HEADERS)}"
            columns = (key, cls)
            continue
        if len(cells) > max(columns):
            rows[cells[columns[0]]] = cells[columns[1]]
    return rows, None


def lookup(mapping, *keys):
    """The value of the first key the mapping has, or ""."""
    return next((mapping[k] for k in keys if k and k in mapping), "")


def next_action(item, none_class):
    """What the owner does next with a construction, from its static state alone."""
    steps = []
    if item["means"] == "none" and not none_class:
        steps.append("classify the means none row")
    if not item["recipe"]:
        steps.append("write a meaning recipe")
        if item["handler_anchors"] == [UNKNOWN]:
            steps.append("find the handler")
    return "; ".join(steps) or "run the runtime check"


def rows(items, none_rows, dialogue):
    """One row (a dict keyed by COLUMNS) per inventory item, in inventory order."""
    out = []
    for item in items:
        name = item["id"].split(":", 1)[1]
        anchors = item["handler_anchors"]
        none_class = lookup(none_rows, item["id"], name)
        out.append({
            "id": item["id"], "source_path": item["file"], "line": str(item["line"]), "means_tag": item["means"] or "",
            "recipe": "true" if item["recipe"] else "false", "direction": item["direction"],
            "handler_anchors": UNKNOWN if anchors == [UNKNOWN] else "; ".join(anchors),
            "none_class": none_class, "dialogue_class": lookup(dialogue, item["means"], item["id"], name),
            "static_status": "STATIC", "runtime_status": "UNMEASURED",
            "next_action": next_action(item, none_class),
        })
    return out


def tsv(table):
    """The ledger as tab-separated text with a header row and LF line ends; a tab or line break in a cell becomes a space."""
    def cell(value):
        return str(value).replace("\t", " ").replace("\r", " ").replace("\n", " ")
    lines = ["\t".join(COLUMNS)] + ["\t".join(cell(row[c]) for c in COLUMNS) for row in table]
    return "\n".join(lines) + "\n"


def side_files(folder):
    """(none_rows, dialogue, problems): the optional rows files of the ledger's folder, read when they exist."""
    none_rows, dialogue, problems = {}, {}, []
    if (folder / NONE_FILE).is_file():
        none_rows = read_none_rows(folder / NONE_FILE)
    if (folder / DIALOGUE_FILE).is_file():
        dialogue, problem = read_dialogue_tags(folder / DIALOGUE_FILE)
        if problem:
            problems.append({"kind": "dialogue_tags", "source": DIALOGUE_FILE, "message": problem})
    return none_rows, dialogue, problems
