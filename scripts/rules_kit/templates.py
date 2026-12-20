"""What `new` writes for a rule (C-RULE v3): the manifest, the module and its test."""
from .core import CONTRACT, CONTRACT_VERSION


def manifest(rid, after):
    return f"contract = {CONTRACT}\nversion = {CONTRACT_VERSION}\nid = {rid}\nenabled = false\nafter = {', '.join(after)}\n"


def mod_rs(rid):
    return (
        f"//! Motive rule `{rid}` (created by scripts/rules.py new; contract {CONTRACT_VERSION}: fill in the body, keep the signature).\n"
        "//!\n"
        "//! Disabled until its manifest says `enabled = true` and `register` has been run. The rule reads the view (the\n"
        "//! resident's place, neighbours, observations, evidence and a summary of the built-in candidates; no `Life`,\n"
        "//! no `Sim`) and adds candidates only through the emitter, which gives each its id or refuses at the cap.\n\n"
        "use crate::motive::candidates::{Emitter, RuleView};\n\n"
        f'pub(super) const ID: &str = "{rid}";\n\n'
        "pub(super) fn source(v: &RuleView<'_>, e: &mut Emitter<'_>) {\n"
        "    let _ = (v, e);\n"
        "}\n\n"
        "#[cfg(test)]\nmod tests;\n"
    )


def tests_rs(rid):
    return (
        f"//! Tests of the generated motive rule `{rid}`.\n\n"
        "use super::super::{CONTRACT, MODULE_IDS, RULES};\n\n"
        "#[test]\nfn registered_in_the_generated_index() {\n"
        "    let n = RULES.iter().filter(|r| r.id == super::ID).count();\n"
        "    assert_eq!(n, 1, \"run `python -I scripts/rules.py register`\");\n"
        "    assert!(MODULE_IDS.contains(&super::ID));\n"
        "    assert_eq!(CONTRACT, crate::motive::candidates::RULE_CONTRACT);\n"
        "}\n"
    )
