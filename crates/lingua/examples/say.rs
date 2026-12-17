//! Says MCL messages and reads lines, for probing the composer and the reader by hand.
//!   cargo run -p lingua --example say -- "mcl1 Assert sp:speaker ad:addressee c:Sure s:None | n0 Ev ..."
//!   cargo run -p lingua --example say -- "read:I have lived here for 17 years."
//! A message is validated, said back (`speech::said_back`) and read again; a line is read and its message said.

use lingua::english::adapt::reading_to_mcl;
use lingua::english::{speech, Engine, LanguageContext, LanguageEngine};
use lingua::mcl::Message;

fn main() {
    let cx = LanguageContext::everything();
    for arg in std::env::args().skip(1) {
        if let Some(line) = arg.strip_prefix("read:") {
            let a = Engine.analyze(line, &cx);
            match a.readings.first() {
                Some(r) => {
                    let (m, lost) = reading_to_mcl(r);
                    println!("{line}\n  read  {}\n  lost  {:?}\n  says  {:?}", m.spell().replace('\n', " "), lost.0, speech::said_back(&m));
                }
                None => println!("{line}\n  read  nothing"),
            }
            continue;
        }
        match Message::parse(&arg) {
            Ok(m) => {
                let said = speech::said_back(&m);
                let back = said.as_deref().and_then(|t| Engine.analyze(t, &cx).readings.first().map(|r| reading_to_mcl(r).0.spell().replace('\n', " ")));
                println!("{}\n  valid {:?}\n  says  {said:?}\n  reads {back:?}", m.spell().replace('\n', " "), m.validate());
                // as the town says it: the message made a plan that carries it, realized with the composer on
                lingua::english::set_composer(true);
                let plan = speech::plan_of_message(&m, lingua::english::Register::Plain);
                println!("  plan  {:?}", plan.as_ref().map(|p| Engine.realize(p, &cx).text));
                if std::env::var_os("SAY_PLAN").is_some() {
                    println!("  content {:?}", plan.as_ref().and_then(|p| p.utt.content.as_ref()).map(|c| (&c.source, &c.agent, &c.patient, &c.thing, c.neg)));
                }
            }
            Err(e) => println!("{arg}\n  does not parse: {e:?}"),
        }
    }
}
