use super::*;

#[test]
fn him_is_the_person_we_speak_of() {
    let mut f = at_the_counter(1);
    f.life.set_organic(crate::features::Organic { idiolect: false, ..crate::features::Organic::all() });
    let (host, visitor) = (f.host, f.visitor);
    let (whom, name) = f.sim.world().people.iter().find(|p| p.id != host).map(|p| (p.id, p.name.clone())).expect("another resident");
    // The host is open with the visitor, and knows and trusts the one spoken of.
    for (to, liking, trust) in [(visitor, 30, 60), (whom, 40, 60)] {
        let r = f.soc.minds.relation(host, to);
        f.soc.minds.adjust(host, to, 70 - i16::from(r.familiarity), liking - i16::from(r.liking), trust - i16::from(r.trust));
    }
    let _ = asked(&mut f, &format!("Do you know {name}?"));
    let said = asked(&mut f, "Do you trust him?");
    assert!(said.contains(&name) && said.contains("trust"), "{said}");
}
