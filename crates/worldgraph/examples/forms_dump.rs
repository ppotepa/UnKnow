//! Prints every form the lexicon makes for the words of the packs, one line a form, sorted:
//! `pos<TAB>lemma<TAB>form kind<TAB>form`. The proof that a change of the form rules moves only the forms it should.
//!
//! `cargo run -p worldgraph --example forms_dump > forms.txt`

fn main() {
    let mut lines: Vec<String> = vec![];
    for l in worldgraph::graph().words.lexemes.iter() {
        for (f, s) in l.forms() {
            lines.push(format!("{}\t{}\t{:?}\t{}", l.pos.code(), l.lemma, f, s));
        }
    }
    lines.sort();
    lines.dedup();
    println!("{}", lines.join("\n"));
}
