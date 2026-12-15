use super::read::{content_of, gap};
use super::roles::{assign, Asked, Role, Roles};
use super::*;

fn roles(l: &str) -> Roles {
    assign(l).unwrap_or_else(|| panic!("no roles for {l:?}"))
}
fn text(r: &Roles, role: Role) -> String {
    r.text(r.get(role).unwrap_or_else(|| panic!("no {role:?} in {r:?}")))
}

#[test]
fn probe() {
    let cx = LanguageContext::everything();
    for l in ["What time is it?","What day is it?","What season is it?","Is it winter?","Will it rain?","How is the weather?","What do you think of Anna?","Do you like Anna?","What is Anna like?","What are you doing?","What do you like?","Do you have a family?","How long have you lived here?","Is it far?","How far is the inn?","Which way is the well?","How often do you bake?","Whose bread is this?","Which bread is fresh?","What kind of bread is it?","How many loaves do you bake?","Where is the inn?","Who sells bread?"] {
        let r = assign(l);
        println!("{l:34} => {:?}\n      {:?} gap={:?}", r.as_ref().map(|r| (&r.asked, &r.lemma, &r.class, &r.filled, &r.subject)), r.as_ref().and_then(|r| content_of(r,&cx)).map(|(a,c)|(a,c.pred,c.agent,c.thing,c.place)), r.as_ref().and_then(|r| gap(r,&cx)));
    }
}
