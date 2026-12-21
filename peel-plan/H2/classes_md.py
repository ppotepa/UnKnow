#!/usr/bin/env python3
"""H2 table 3: the classes @job, @buy, @stock, @placen, @goods of intents.txt [words], written to classes.md.

Reads (read only): crates/lingua/data/intents.txt, crates/lingua/src/english/lexicon.rs, general.rs, entry.rs,
world/packs/core/en/words.txt, world/packs/core/concepts/*.txt, world/packs/core/game.txt.
Resolves each wording by hand-free rules (words.txt, then a plural by rule), then applies the verdicts written below.
Usage: python classes_md.py   (writes classes.md, prints the counts)
"""
import re
import sys
from pathlib import Path

REPO = Path("E:/Git/uknown-lingua")
HERE = Path(__file__).resolve().parent
OUT = HERE / "classes.md"
INTENTS = REPO / "crates/lingua/data/intents.txt"
LEXICON = REPO / "crates/lingua/src/english/lexicon.rs"
GENERAL = REPO / "crates/lingua/src/english/general.rs"
ENTRY = REPO / "crates/lingua/src/english/entry.rs"
WORDS = REPO / "world/packs/core/en/words.txt"
CONCEPTS = sorted((REPO / "world/packs/core/concepts").glob("*.txt"))


def lines_of(path):
    return path.read_text(encoding="utf-8").split("\n")


def classes():
    out, sec = {}, None
    for n, raw in enumerate(lines_of(INTENTS), 1):
        s = raw.strip()
        if not s or s.startswith("#"):
            continue
        m = re.fullmatch(r"\[(.+)\]", s)
        if m:
            sec = m.group(1)
            continue
        if sec == "words":
            name, rhs = s.split("=", 1)
            out[name.strip().lstrip("@")] = (n, [w.strip() for w in rhs.split("|")])
    return out


def usages():
    """class -> list of (line, pattern) where @class or {slot:class} is used in the intent sections."""
    use = {}
    for n, raw in enumerate(lines_of(INTENTS), 1):
        s = raw.strip()
        if not s or s.startswith("#") or s.startswith("[") or s.startswith("canonical:") or s.startswith("reads:") or s.startswith("e:"):
            continue
        if n >= 181 and n <= 186:
            continue
        pat = s.split(" > ")[0]
        for c in re.findall(r"@([a-z]+)", pat):
            use.setdefault(c, []).append((n, s))
    return use


def concept_entries():
    ents, cur = {}, None
    for path in CONCEPTS:
        for n, raw in enumerate(lines_of(path), 1):
            if not raw.strip() or raw.startswith("#"):
                continue
            if raw[0] in " \t":
                if cur is not None and raw.strip().startswith("is:"):
                    ents[cur]["is"] = raw.strip()[3:].strip()
                continue
            cur = raw.split()[0]
            assert cur not in ents, ("concept written twice", cur)
            ents[cur] = {"file": path.relative_to(REPO).as_posix(), "line": n, "is": None}
    return ents


def word_index():
    """word (singular, and plural in brackets) -> list of (line, pos, concept)."""
    idx = {}
    for n, raw in enumerate(lines_of(WORDS), 1):
        s = raw.strip()
        if not s or s.startswith("#") or "=" not in s:
            continue
        left, concept = s.rsplit("=", 1)
        pos = left.split()[0]
        rest = left.strip()[len(pos):].strip()
        phrase = re.sub(r"\([^)]*\)|\[[^\]]*\]", "", rest).strip()
        idx.setdefault(phrase, []).append((n, pos, concept.strip()))
        if pos == "n":
            for pl in re.findall(r"\(([a-z ]+)\)", rest):
                idx.setdefault(pl.strip(), []).append((n, pos, concept.strip()))
    return idx


def resolve(word, idx, pos_only=None):
    """(line, pos, concept, how) for a wording; a plain plural that the file does not write is taken by rule."""
    def keep(hits):
        seen, out = set(), []
        for h in hits:
            if (pos_only is None or h[1] == pos_only) and (h[0], h[2]) not in seen:
                seen.add((h[0], h[2]))
                out.append(h)
        return out
    if word in idx and keep(idx[word]):
        return [(l, p, c, "words.txt") for l, p, c in keep(idx[word])]
    cands = []
    if word.endswith("ves"):
        cands += [word[:-3] + "f", word[:-3] + "fe"]
    if word.endswith("es"):
        cands.append(word[:-2])
    if word.endswith("s"):
        cands.append(word[:-1])
    for c in cands:
        if c in idx and keep(idx[c]):
            return [(l, p, cc, f"plural of {c} by rule") for l, p, cc in keep(idx[c])]
    return []


def lexicon_entries():
    """word -> (concept, file:line) for the noun and verb rows of lexicon.rs, and the concept words of general.rs."""
    out = {}
    for n, raw in enumerate(lines_of(LEXICON), 1):
        m = re.match(r"\s*(noun|mass|human|verb)\((\w+), (.*)", raw)
        if not m:
            continue
        concept = m.group(2)
        forms = re.findall(r'"([^"]+)"', m.group(3))
        alts = re.findall(r'\.alt(?:_pl)?\(&\[([^\]]*)\]\)', raw)
        alt_words = []
        for a in alts:
            alt_words += re.findall(r'"([^"]+)"', a)
        for f in [forms[0]] + alt_words:  # the plural of a noun is not a word of its own here
            out.setdefault(f, []).append((concept, f"lexicon.rs:{n}"))
    for n, raw in enumerate(lines_of(GENERAL), 1):
        m = re.match(r'\s*\("([a-z ]+)", "(\w+)", &\[\]\),', raw)
        if m and 1860 <= n <= 1900:
            out.setdefault(m.group(1), []).append((m.group(2), f"general.rs:{n}"))
    return out


JOB_FITS = {
    "task": ("no", "a piece of work to do now, not the trade"),
    "chore": ("no", "a routine job about the house, not the trade"),
    "labour": ("no", "the effort of work, not a trade"),
    "effort": ("no", "the effort, not a trade"),
    "toil": ("no", "hard effort, not a trade"),
    "craft": ("yes", "a craft is a trade: \"What is your craft?\" asks the trade"),
    "employment": ("yes", "the formal word for the work one is paid for; \"What is your employment?\" asks the job"),
}

JOB_PRESENT = {
    "job": "lexicon.rs:98: noun Job (gen Work), plural jobs",
    "work": "lexicon.rs:97: mass Work (gen Thing); also verb WorkV at lexicon.rs:171 (another concept)",
    "trade": "none as a noun in lexicon.rs; entry.rs:198 has the verb trade (Transfer); the trade roles are in mcl/table.rs (class Trade)",
    "occupation": "general.rs:1883: abstract noun, concept Work (not in lexicon.rs)",
    "profession": "none found in crates/lingua/src (dialogue.rs has Detail::Profession only)",
    "career": "general.rs:1882: abstract noun, concept Work (not in lexicon.rs)",
    "business": "none found as a lexicon word (analyze.rs:2150 only has the phrase \"how is business\")",
}

# @goods: a sellable thing for the goods kinds; umbrellas and fixtures named by kind
GOODS_MISSING_NO = {
    "item": "a kind of things, not one good", "material": "a kind of stuff, not one good", "object": "a kind of things",
    "plant": "a kind of thing, not one good", "food": "a kind of food, not one good (but \"food\" is in the list)",
    "tool": "a kind of tools, not one good", "millstone": "part of a mill, fixed in place; not sold",
    "metal": "a kind of metal, not one good", "wood": "a kind of wood, not one good",
    "stone": "a kind of stone, not one good", "animal_stuff": "a kind of animal stuff, not one good",
    "plant_stuff": "a kind of plant stuff, not one good", "fuel": "a kind of fuel, not one good",
    "other_stuff": "a kind of stuff, not one good",
}

GOODS_CROP = "the standing crop in the field; a person sells the harvest (grain or produce), not the plant"
GOODS_TRIBUTE = {
    "stores": "sold as a stock of goods (sells line in 20-people.txt:249)",
}

PLACEN_MISSING = {
    "notice_board": ("yes", "a place in the town where a person asks where to find the notice"),
    "chapel": ("yes", "the place of worship; the word \"church\" in the list has no concept, chapel does"),
    "graveyard": ("yes", "a place in the town one can be sent to"),
    "town_hall": ("yes", "a building in the town one can ask the way to"),
    "jail": ("yes", "a building in the town one can ask the way to"),
    "granary": ("yes", "a building in the town one can ask the way to"),
    "workshop": ("yes", "a place of work; lexicon.rs:106 has workshop as a place"),
    "tannery": ("yes", "a workplace in the town"),
    "brewery": ("yes", "a workplace in the town"),
    "pottery": ("yes", "a workplace in the town"),
    "houses": ("covered", "the concept of \"house\" and \"home\", already in the list through those two words"),
    "garden": ("yes", "a place one can be sent to"),
    "orchard": ("yes", "a place one can be sent to"),
    "fields": ("yes", "a place one can be sent to"),
    "pasture": ("yes", "a place one can be sent to"),
    "pen": ("yes", "an enclosure for animals one can be sent to"),
    "riverbank": ("yes", "a place one can be sent to"),
    "dock": ("yes", "a place one can be sent to"),
    "wall": ("no", "a structure one walks along; a person is not sent to it"),
    "room": ("no", "a room of the inn: lodging is asked by the sleep patterns, not by the way"),
    "town": ("no", "the town one is in; nobody asks the way to it"),
}

PLACEN_REGION = {
    "road": "in the list", "bridge": "in the list",
}


def main():
    cl = classes()
    use = usages()
    idx = word_index()
    ents = concept_entries()
    lex = lexicon_entries()
    rows = []
    md = []
    md.append("# Table 3: classes of intents.txt [words] (H2)\n")
    md.append("Generated by `classes_md.py` from the files named in its docstring. `file:line` for every source. "
              "Multiword wordings are marked MULTI and stay written by hand.\n")

    # ---- @job
    line, wordings = cl["job"]
    md.append(f"## @job (intents.txt line {line}), {len(wordings)} wordings\n")
    md.append("| wording | multiword | lexicon (file:line, concept) | verdict |\n|---|---|---|---|\n")
    job_count = 0
    for w in wordings:
        multi = " " in w
        if multi:
            md.append(f"| {w} | MULTI | none (written by hand) | by hand |\n")
            job_count += 1
            continue
        present = JOB_PRESENT.get(w, "not found")
        held = "held" if present.startswith(("lexicon.rs", "general.rs")) else "not held"
        md.append(f"| {w} | no | {present} | {held} |\n")
        job_count += 1
    md.append("\nWords of the same concept not in the list (lexicon Work or Job):\n\n")
    md.append("| word | concept | source | fits \"What is your X?\" as the trade | reason |\n|---|---|---|---|---|\n")
    job_extra = []
    for w, hits in sorted(lex.items()):
        for concept, src in hits:
            if concept in ("Work", "Job") and w not in wordings:
                v, why = JOB_FITS.get(w, ("?", "not judged"))
                md.append(f"| {w} | {concept} | {src} | {'fits' if v == 'yes' else 'does not fit' if v == 'no' else v} | {why} |\n")
                job_extra.append((w, concept, src, v))
    # the trade roles of the legend (class Trade) are not lexicon words; listed for the coordinator
    legend = [("baker", "trade baker", 396), ("weaver", "trade weaver", 391), ("potter", "trade potter", 392),
              ("tailor", "trade tailor", 393), ("cooper", "trade cooper", 394), ("basketmaker", "trade basketmaker", 395),
              ("smith", "trade smith", 387), ("carpenter", "trade carpenter", 388), ("farmer", "trade farmer", 389),
              ("cook", "trade cook", 382), ("keeper", "trade keeper", 383), ("clerk", "trade clerk", 384),
              ("warden", "trade warden", 385), ("acolyte", "trade acolyte", 386), ("stallkeeper", "trade stallkeeper", 390),
              ("host", "trade host", 381), ("newcomer", "trade newcomer", 380)]
    md.append("\nOutside the lexicon: the legend's class Trade (mcl/table.rs:76-86, game.txt:380-396) holds role words. Listed for the coordinator, not part of the lexicon count:\n\n")
    md.append("| word | source | fits \"What is your X?\" as the trade | reason |\n|---|---|---|---|\n")
    legend_fit = {"baker": "yes", "weaver": "yes", "potter": "yes", "tailor": "yes", "cooper": "yes", "basketmaker": "yes",
                  "smith": "yes", "carpenter": "yes", "farmer": "yes", "cook": "yes", "keeper": "yes", "clerk": "yes",
                  "warden": "yes", "acolyte": "no", "stallkeeper": "yes", "host": "no", "newcomer": "no"}
    legend_why = {"acolyte": "a church office, not a trade", "host": "a role of the inn, not a trade name", "newcomer": "a state of a person, not a trade"}
    for w, _, g in legend:
        v = legend_fit[w]
        md.append(f"| {w} | game.txt:{g} | {'fits' if v == 'yes' else 'does not fit'} | {legend_why.get(w, 'a trade by name')} |\n")

    # ---- @buy and @stock: wordings and lexicon, brief
    for cname in ("buy", "stock"):
        line, wordings = cl[cname]
        md.append(f"\n## @{cname} (intents.txt line {line}), {len(wordings)} wordings\n")
        md.append("| wording | words.txt | concept |\n|---|---|---|\n")
        for w in wordings:
            hits = resolve(w, idx)
            if hits:
                md.append(f"| {w} | " + "; ".join(f"words.txt:{l} [{p}] {c}" for l, p, c, how in hits) + " | " + "; ".join(h[2] for h in hits) + " |\n")
            else:
                lx = lex.get(w, [])
                md.append(f"| {w} | none | " + ("; ".join(f"{c} ({s})" for c, s in lx) if lx else "none") + " |\n")

    # ---- @placen
    line, wordings = cl["placen"]
    md.append(f"\n## @placen (intents.txt line {line}), {len(wordings)} wordings\n")
    md.append("| wording | words.txt | concept (file:line, is) | verdict |\n|---|---|---|---|\n")
    placen_in = set()
    for w in wordings:
        hits = resolve(w, idx, "n")
        if not hits:
            md.append(f"| {w} | no word | no concept named {w} in the concept files | a wording with no concept |\n")
            continue
        parts = []
        for l, p, c, how in hits:
            e = ents.get(c)
            parts.append(f"{c} ({e['file']}:{e['line']}, is {e['is']})" if e else f"{c} (no entry)")
            placen_in.add(c)
        flag = ""
        if w == "smith":
            flag = "a person (craft_role), not a place: the smithy is the place"
        elif w == "farm":
            flag = "noun \"farm\" is the region farmstead; \"farm animal\" is livestock"
        elif w in ("house", "home"):
            flag = "both map to houses"
        elif w == "forge":
            flag = "the noun forge is the smithy; the verb is an activity"
        md.append(f"| {w} | words.txt:{hits[0][0]} | " + "; ".join(parts) + f" | in the list{'; ' + flag if flag else ''} |\n")
    kinds_p = {ents[c]["is"] for c in placen_in if c in ents}
    md.append(f"\nKinds of the listed places: {sorted(k for k in kinds_p if k)}. Entries of these kinds not in the list:\n\n")
    md.append("| concept | file:line | is | a place a person can ask the way to | reason |\n|---|---|---|---|---|\n")
    missing_p = []
    for c, e in sorted(ents.items(), key=lambda kv: kv[1]["file"] + str(kv[1]["line"])):
        if e["is"] not in kinds_p or c in placen_in:
            continue
        if e["is"] == "town_place":
            v, why = PLACEN_MISSING.get(c, ("?", "not judged"))
        elif e["is"] == "region":
            v, why = "yes", "a place near the town one can be sent to"
        else:
            continue
        missing_p.append((c, v))
        md.append(f"| {c} | {e['file']}:{e['line']} | {e['is']} | {v} | {why} |\n")

    # ---- @goods
    line, wordings = cl["goods"]
    md.append(f"\n## @goods (intents.txt line {line}), {len(wordings)} wordings\n")
    md.append("| wording | words.txt | concept (file:line, is) | note |\n|---|---|---|---|\n")
    goods_in = set()
    kinds_g = set()
    for w in wordings:
        hits = resolve(w, idx, "n")
        if not hits:
            lx = lex.get(w, [])
            base = w[:-1] if w.endswith("s") else w
            cname = [c for c in (w, base) if c in ents]
            where = f"concept {cname[0]} ({ents[cname[0]]['file']}:{ents[cname[0]]['line']})" if cname else "no concept of that name"
            md.append(f"| {w} | none | {where} | no word in words.txt |\n")
            continue
        parts, note = [], []
        for l, p, c, how in hits:
            if c.startswith("crop.") or (c not in ents):
                pass
            e = ents.get(c)
            goods_in.add(c)
            if e:
                kinds_g.add(e["is"])
                parts.append(f"{c} ({e['file']}:{e['line']}, is {e['is']})")
            else:
                parts.append(f"{c} (no entry)")
            if how != "words.txt":
                note.append(how)
            if p == "v":
                note.append("verb, not the thing")
        if w in ("wood", "food", "iron"):
            note.append("umbrella or metal; the sold things are its members")
        if w == "fish":
            note.append("resolves to creature kind: the species, not a good")
        if w == "tools":
            note.append("no word; the kind tool is an umbrella")
        if w == "salt":
            note.append("two concepts: other_stuff and spice.salt")
        md.append(f"| {w} | words.txt:{hits[0][0]} | " + "; ".join(parts) + f" | {'; '.join(note) if note else 'in the list'} |\n")
    UMBRELLA = {c for c in ents if c in {e["is"] for e in ents.values()}}
    KINDS = (kinds_g | {c for c in goods_in if c in UMBRELLA}) - {"item", "object", "creature", None}
    SOLD = {"produce": "sells: produce 60", "stores": "sells: stores 70", "fish_food": "sells: fish_food 40", "meat": "sells: meat 30",
            "grain": "sells: grain 50", "milk": "sells: milk 40", "egg": "sells: egg 40", "beer": "sells: beer 90", "salt": "sells: salt 60",
            "wood": "sells: wood 70", "iron": "sells: iron 50", "cloth": "sells: cloth 40", "candle": "sells: candle 60", "rope": "sells: rope 40"}
    md.append(f"\nKinds followed: {sorted(KINDS)} (the kinds of the listed goods and the listed kinds themselves; item, object and creature are left out, see the notes). Entries of these kinds not in the list:\n\n")
    md.append("| concept | file:line | is | a thing a person in this town can sell | reason |\n|---|---|---|---|---|\n")
    missing_g = []
    for c, e in sorted(ents.items(), key=lambda kv: kv[1]["file"] + str(kv[1]["line"])):
        if e["is"] not in KINDS or c in goods_in:
            continue
        if c in GOODS_MISSING_NO:
            v, why = "no", GOODS_MISSING_NO[c]
        elif e["is"] == "crop":
            v, why = "no", GOODS_CROP
        elif c in GOODS_TRIBUTE:
            v, why = "yes", GOODS_TRIBUTE[c]
        elif c in UMBRELLA and c in SOLD:
            v, why = "yes", f"a kind of good, sold as such ({SOLD[c]})"
        elif c in UMBRELLA:
            v, why = "no", "a kind with members under it; the members are what is sold"
        else:
            v, why = "yes", f"a {e['is']} good that is sold in the town"
        missing_g.append((c, v))
        md.append(f"| {c} | {e['file']}:{e['line']} | {e['is']} | {v} | {why} |\n")

    # ---- usage
    use = usages()
    md.append("\n## Where each class is used\n\n| class | line | pattern |\n|---|---|---|\n")
    for c in ("job", "buy", "stock", "placen", "goods"):
        lines = use.get(c, [])
        if not lines:
            md.append(f"| @{c} | none | none |\n")
        for n, pat in lines:
            md.append(f"| @{c} | {n} | {pat.replace('|', chr(92) + '|')} |\n")
    slot_rows = []
    for n, raw in enumerate(lines_of(INTENTS), 1):
        for m in re.finditer(r"\{([a-z]+):([a-z]+)\}", raw):
            slot_rows.append((m.group(2), n, raw.strip().replace("|", "\\|")))
    for c in ("placen", "goods"):
        for cc, n, pat in slot_rows:
            if cc == c:
                md.append(f"| {{slot:{c}}} | {n} | {pat} |\n")

    with OUT.open("w", encoding="utf-8", newline="\n") as f:
        f.write("".join(md))

    counts = {
        "job_wordings": len(cl["job"][1]), "buy_wordings": len(cl["buy"][1]), "stock_wordings": len(cl["stock"][1]),
        "placen_wordings": len(cl["placen"][1]), "goods_wordings": len(cl["goods"][1]),
        "job_extra_lexicon": len(job_extra),
        "job_extra_fit": sum(1 for x in job_extra if x[3] == "yes"),
        "job_extra_no": sum(1 for x in job_extra if x[3] == "no"),
        "placen_missing_yes": sum(1 for x in missing_p if x[1] == "yes"),
        "placen_missing_no": sum(1 for x in missing_p if x[1] == "no"),
        "goods_missing_yes": sum(1 for x in missing_g if x[1] == "yes"),
        "goods_missing_no": sum(1 for x in missing_g if x[1] == "no"),
    }
    for k, v in counts.items():
        print(k, v)
    print("written:", OUT)


if __name__ == "__main__":
    sys.exit(main())
