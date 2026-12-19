//! Shows the links at work: a few typed questions answered from the files alone.
//!   cargo run -p worldgraph --example ask
//!   cargo run -p worldgraph --example ask -- "Who shears here?"

use worldgraph::lexicon::Form;
use worldgraph::sample::World;

fn main() {
    let g = worldgraph::load(None).expect("the files were checked when the crate was built");
    let w = World::load(&g);
    let typed: Vec<String> = std::env::args().skip(1).collect();
    if !typed.is_empty() {
        for q in typed {
            println!("{q}\n    {}", g.ask(&w, &q).unwrap_or_else(|| "(no answer from the links)".into()));
        }
        return;
    }
    println!("-- one word, two concepts");
    for form in ["cooks", "drank", "ferries", "promise", "mill"] {
        let readings: Vec<String> = g.words.find(form).iter().map(|h| {
            let l = g.words.lexeme(h.lexeme);
            format!("{} \"{}\" {:?}{} -> {}", l.pos.code(), l.lemma, h.form, if h.whole { "" } else { " (first word)" }, g.node(l.concept).id)
        }).collect();
        println!("{form:10} {}", readings.join("  |  "));
    }
    println!("\n-- the forms of a verb");
    for id in ["bake", "go_fishing", "drink_ale", "chop_wood", "levy_tax", "ferry_across", "blow_glass"] {
        let v = g.look(id).and_then(|n| g.words.verb(n)).expect("an activity has a verb");
        let f = |x| v.form(x).unwrap_or("-");
        println!("{id:13} {} | {} | {} | {} | {}", f(Form::Base), f(Form::Third), f(Form::Past), f(Form::Done), f(Form::Ing));
    }
    println!("\n-- questions");
    for q in [
        "Who bakes here?", "What does the baker do?", "What do you need to bake bread?", "Where does flour come from?", "Who makes flour?",
        "Who cooks here?", "What does the cook do?", "What does the blacksmith do?", "Who forges around here?", "What does the miller do?",
        "Who levies tax?", "Where does honey come from?", "What does the innkeeper do?",
        "Who ferries here?", "What does the ferryman do?", "What does the glassblower do?", "What do you need to blow glass?",
        "Where do bottles come from?", "Who blows glass around here?",
    ] {
        println!("{q:34} {}", g.ask(&w, q).unwrap_or_else(|| "(no answer from the links)".into()));
    }
    println!("\n-- described from their features");
    for id in ["ferry", "bottle", "glassblower", "ferryman", "blow_glass"] {
        println!("{id:13} {}", g.describe(g.look(id).unwrap(), 2, &[]));
    }
}
