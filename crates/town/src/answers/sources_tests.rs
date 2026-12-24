use super::told_by_whom;
use lingua::mcl::Message;

#[test]
fn a_line_of_who_told_it_is_no_account_of_being_there() {
    let head = "mcl1 Assert sp:speaker ad:addressee c:Sure s:None";
    let told = Message::parse(&format!("{head} | n0 Ev Tell agent:n1 recipient:n2 t:past | n1 En name:0 | n2 En speaker | names Fana")).expect("a message");
    assert!(told_by_whom(&told).flatten().is_some());
    let own = Message::parse(&format!("{head} | n0 Ev Help agent:n1 t:past | n1 En speaker")).expect("a message");
    assert!(told_by_whom(&own).is_none());
}
