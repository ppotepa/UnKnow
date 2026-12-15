use super::*;
#[test]
fn probe() {
    let cx = LanguageContext::everything();
    for l in ["What time is it?","What day is it?","What season is it?","Is it winter?","Will it rain?","How is the weather?","What do you think of Anna?","Do you like Anna?","What is Anna like?","What are you doing?","What do you like?","Do you have a family?","How long have you lived here?","Is it far?","How far is the inn?","Which way is the well?","How often do you bake?","Whose bread is this?","Which bread is fresh?","What kind of bread is it?","Where is the inn?","Do you have a child?"] {
        let a = Engine.analyze(l,&cx);
        println!("{l:40} => {:?} unk={:?} unsup={:?}", a.readings.first().map(|r|&r.utt), a.unknown, a.unsupported);
    }
}
#[test]
fn probe_seg() {
    for l in ["What time is it?","What day is it?","What season is it?","Is it winter?","Will it rain?","How is the weather?","What do you think of Anna?","Do you like Anna?","What is Anna like?","What are you doing?","What do you like?","Do you have a family?","How long have you lived here?","Is it far?","How far is the inn?","Which way is the well?","How often do you bake?","Whose bread is this?","Which bread is fresh?","What kind of bread is it?","How much is the bread?"] {
        let toks: Vec<String> = super::token::tokenize(l).iter().filter(|t| matches!(t.k, super::token::TK::Word|super::token::TK::Num(_)|super::token::TK::Punct('?')|super::token::TK::Punct('.'))).map(|t| t.t.clone()).collect();
        let r: Vec<&str> = toks.iter().map(|s| s.as_str()).collect();
        let s = super::segment::segment(&r);
        println!("{l:34} => n={} {:?}", s.len(), s.first().map(|g| g.segments.iter().map(|x| (x.form, x.verb.clone(), x.subject.clone(), x.readings.first().map(|r| (r.group.lemma, r.group.tense.clone(), r.group.progressive, r.group.perfect)))).collect::<Vec<_>>()));
    }
}
#[test]
fn probe_well() {
    let cx = LanguageContext::everything();
    for l in ["Where is the well?", "Where is the shrine?", "Where is the square?"] {
        let a = Engine.analyze(l,&cx);
        println!("WELL {l} => {:?} unk={:?}", a.readings.first().map(|r| r.utt.content.as_ref().map(|c| (c.agent.clone(), c.place.clone()))), a.unknown);
    }
    let r = super::roles::assign("What are you doing?").unwrap();
    println!("GROUP {:?}", r.group);
}
#[test]
fn probe_vg() {
    for t in [vec!["are","you","doing"], vec!["do","you","think"], vec!["have","you","lived"], vec!["is","it"], vec!["will","it","rain"], vec!["do","you","like"], vec!["you","are","doing"]] {
        println!("VG {:?} => {:?}", t, super::chunk::read_verb_group(&t).iter().map(|v| (v.group.lemma, v.form, v.group.progressive)).collect::<Vec<_>>());
    }
}
