//! The compiled recipes of a loaded grammar, kept so that a parse does not compile its construction again (round R4). A
//! recipe is reused only while its construction still has the lines it was compiled from.

use std::cell::RefCell;
use std::collections::BTreeMap;
use std::rc::Rc;

use super::{compile, Recipe};
use grammar::Construction;

/// What a construction compiled to, with the lines it was compiled from: the cache of [`recipe`].
type Compiled = (Vec<String>, Vec<(String, String)>, Vec<grammar::Given>, Rc<Result<Option<Recipe>, String>>);

thread_local! {
    /// The compiled recipes by construction name. An entry is used only while the construction still has the lines it was
    /// compiled from, so a grammar swapped by `graph::load` (or another grammar with the same names) never reads a stale
    /// recipe, and no hook into `load` is needed.
    static CACHE: RefCell<BTreeMap<String, Compiled>> = const { RefCell::new(BTreeMap::new()) };
    /// The faults of recipes met on this thread, each once, for the lab and the tests: a bad recipe under a kept `means`
    /// would otherwise fall back to the `means` without a trace.
    static FAULTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
    /// What a construction with no recipe compiles to: one value, shared, so asking again compiles and allocates nothing.
    static NONE: Rc<Result<Option<Recipe>, String>> = Rc::new(Ok(None));
}

/// The compiled recipe of a construction, compiled once while its lines stay the same ([`compile`] is what it caches).
pub(crate) fn recipe(c: &Construction) -> Rc<Result<Option<Recipe>, String>> {
    if c.semantics.is_empty() && c.fields.iter().all(|(k, _)| k != "ignore") {
        return NONE.with(Rc::clone);
    }
    CACHE.with(|cache| {
        let mut cache = cache.borrow_mut();
        if let Some((lines, fields, gives, done)) = cache.get(&c.name) {
            if *lines == c.semantics && *fields == c.fields && *gives == c.gives {
                return Rc::clone(done);
            }
        }
        let done = Rc::new(compile(c));
        if let Err(why) = &*done {
            FAULTS.with(|f| {
                let mut f = f.borrow_mut();
                if !f.contains(why) {
                    f.push(why.clone());
                }
            });
        }
        cache.insert(c.name.clone(), (c.semantics.clone(), c.fields.clone(), c.gives.clone(), Rc::clone(&done)));
        done
    })
}

/// The faults of the recipes this thread has compiled through [`recipe`], in the order met.
#[allow(dead_code)] // read by the lab
pub(crate) fn faults() -> Vec<String> {
    FAULTS.with(|f| f.borrow().clone())
}
