use std::collections::BTreeSet;

use super::lexicon as lex;
use super::Concept as C;
use super::*;

// ---- a tiny notation for expected meanings ----

fn t(c: Concept, det: Det) -> Arg {
    Arg::Thing { concept: c, det, referent: None }
}
fn b(c: Concept) -> Arg {
    t(c, Det::Bare)
}
fn the(c: Concept) -> Arg {
    t(c, Det::The)
}
fn a(c: Concept) -> Arg {
    t(c, Det::A)
}
fn nm(s: &str) -> Arg {
    Arg::Name(s.to_string())
}
const S: Arg = Arg::Speaker;
const U: Arg = Arg::Addressee;
const WE: Arg = Arg::Third(4);
const IT: Arg = Arg::Third(2);

fn k(pred: Concept) -> Content {
    Content::new(pred)
}

trait B: Sized {
    fn ag(self, x: Arg) -> Self;
    fn pa(self, x: Arg) -> Self;
    fn th(self, x: Arg) -> Self;
    fn ow(self, x: Arg) -> Self;
    fn pl(self, x: Arg) -> Self;
    fn tm(self, x: Time) -> Self;
    fn qt(self, n: u32) -> Self;
    fn co(self, n: u32) -> Self;
    fn ng(self) -> Self;
    fn on(self) -> Self;
    fn rs(self, r: Content) -> Self;
}

impl B for Content {
    fn ag(mut self, x: Arg) -> Self {
        self.agent = x;
        self
    }
    fn pa(mut self, x: Arg) -> Self {
        self.patient = x;
        self
    }
    fn th(mut self, x: Arg) -> Self {
        self.thing = x;
        self
    }
    fn ow(mut self, x: Arg) -> Self {
        self.owner = x;
        self
    }
    fn pl(mut self, x: Arg) -> Self {
        self.place = x;
        self
    }
    fn tm(mut self, x: Time) -> Self {
        self.time = x;
        self
    }
    fn qt(mut self, n: u32) -> Self {
        self.qty = Some(n);
        self
    }
    fn co(mut self, n: u32) -> Self {
        self.coins = Some(n);
        self
    }
    fn ng(mut self) -> Self {
        self.neg = true;
        self
    }
    fn on(mut self) -> Self {
        self.ongoing = true;
        self
    }
    fn rs(mut self, r: Content) -> Self {
        self.reason = Some(Box::new(r));
        self
    }
}

fn until(x: Time) -> Time {
    Time::Until(Box::new(x))
}

fn name_q(owner: Arg) -> Content {
    k(C::Name).ow(owner).th(Arg::Asked)
}
fn name_is(owner: Arg, n: &str) -> Content {
    k(C::Name).ow(owner).th(nm(n))
}

type Row = (&'static str, Act, Option<Content>);

fn row(s: &'static str, act: Act, c: Option<Content>) -> Row {
    (s, act, c)
}

fn social(s: &'static str, act: Act) -> Row {
    (s, act, None)
}

fn table() -> Vec<Row> {
    use Act::*;
    use Wh::*;
    let ada = nm("Ada");
    vec![
        // greetings, farewells, thanks, apologies, answers
        social("Hello.", Greet),
        social("Hi!", Greet),
        social("Good morning.", Greet),
        social("Hey there", Greet),
        social("Hello 🙂", Greet),
        // 1L2: "how are you" asks about the addressee's state
        row("How are you?", AskWh(What), Some(super::analyze::wellbeing())),
        social("Hello, Ada.", Greet),
        social("Goodbye.", Farewell),
        social("Bye!", Farewell),
        social("See you.", Farewell),
        social("Good night", Farewell),
        row("See you tomorrow.", Farewell, Some(k(C::See).ag(S).pa(U).tm(Time::Tomorrow))),
        social("Thanks!", Thank),
        social("Thank you very much.", Thank),
        social("Sorry.", Apologize),
        social("I'm sorry.", Apologize),
        social("Excuse me", Apologize),
        social("Yes.", Accept),
        social("Okay", Accept),
        social("Of course.", Accept),
        social("No.", Refuse),
        social("No thanks.", Refuse),
        social("What do you mean?", Clarify),
        social("Pardon?", Clarify),
        social("I don't understand.", Clarify),
        row("Say that again", Request, Some(k(C::Say).ag(U))),
        social("Which one?", Clarify),
        social("What?", Clarify),
        social("Oh!", Exclaim),
        social("Wow!", Exclaim),
        // names
        row("What's your name?", AskWh(What), Some(name_q(U))),
        row("What is your name?", AskWh(What), Some(name_q(U))),
        row("I'm Ada.", Assert, Some(name_is(S, "Ada"))),
        row("My name is Ada.", Assert, Some(name_is(S, "Ada"))),
        row("I am Bram.", Assert, Some(name_is(S, "Bram"))),
        row("Call me Ada.", Assert, Some(name_is(S, "Ada"))),
        row("Who are you?", AskWh(Who), Some(name_q(U))),
        row("Hello, I'm Ada.", Assert, Some(name_is(S, "Ada"))),
        row("Is your name Ada?", AskIf, Some(name_is(U, "Ada"))),
        row("Your name is Ada.", Assert, Some(name_is(U, "Ada"))),
        row("Who is Ada?", AskWh(Who), Some(k(C::Be).ag(ada.clone()).th(Arg::Asked))),
        // activities
        row("I work at the farm.", Assert, Some(k(C::WorkV).ag(S).pl(the(C::Farm)))),
        row("Where do you work?", AskWh(Where), Some(k(C::WorkV).ag(U).pl(Arg::Asked))),
        row("What do you do?", AskWh(What), Some(k(C::Do).ag(U).th(Arg::Asked))),
        row("I live in the town.", Assert, Some(k(C::Live).ag(S).pl(the(C::Town)))),
        row("Where do you live?", AskWh(Where), Some(k(C::Live).ag(U).pl(Arg::Asked))),
        row("I am a baker.", Assert, Some(k(C::Be).ag(S).th(a(C::Baker)))),
        row("Are you a farmer?", AskIf, Some(k(C::Be).ag(U).th(a(C::Farmer)))),
        row("I build roads.", Assert, Some(k(C::Build).ag(S).th(b(C::Road)))),
        row("I cut wood today.", Assert, Some(k(C::Cut).ag(S).th(b(C::Wood)).tm(Time::Today))),
        row("I sleep at the inn.", Assert, Some(k(C::Sleep).ag(S).pl(the(C::Inn)))),
        row("I'm going to the shop.", Assert, Some(k(C::Go).ag(S).pl(the(C::Shop)).on())),
        row("I am cutting wood.", Assert, Some(k(C::Cut).ag(S).th(b(C::Wood)).on())),
        row("She works at the farm.", Assert, Some(k(C::WorkV).ag(Arg::Third(1)).pl(the(C::Farm)))),
        row("Ada works at the shop.", Assert, Some(k(C::WorkV).ag(ada.clone()).pl(the(C::Shop)))),
        row("What does Ada do?", AskWh(What), Some(k(C::Do).ag(ada.clone()).th(Arg::Asked))),
        row("Do you work today?", AskIf, Some(k(C::WorkV).ag(U).tm(Time::Today))),
        row("I eat bread.", Assert, Some(k(C::Eat).ag(S).th(b(C::Bread)))),
        row("We sleep in the room.", Assert, Some(k(C::Sleep).ag(WE).pl(the(C::Room)))),
        // needs
        row("I need wood.", Assert, Some(k(C::Need).ag(S).th(b(C::Wood)))),
        row("I need a room.", Assert, Some(k(C::Need).ag(S).th(a(C::Room)))),
        row("I need work.", Assert, Some(k(C::Need).ag(S).th(b(C::Work)))),
        // "I need help." asks for it (the paraphrase class help-me, docs/lingua.md 20.8).
        row("I need help.", Request, Some(k(C::HelpV).ag(U).pa(S))),
        row("I want bread.", Assert, Some(k(C::Want).ag(S).th(b(C::Bread)))),
        row("I need to build a road.", Assert, Some(k(C::Need).ag(S).th(b(C::Build)).pa(a(C::Road)))),
        row("I want to eat.", Assert, Some(k(C::Want).ag(S).pa(Arg::Unknown).th(b(C::Eat)))),
        row("What do you need?", AskWh(What), Some(k(C::Need).ag(U).th(Arg::Asked))),
        row("Do you need help?", AskIf, Some(k(C::Need).ag(U).th(b(C::Help)))),
        row("I don't need wood.", Assert, Some(k(C::Need).ag(S).th(b(C::Wood)).ng())),
        row("I need 5 coins.", Assert, Some(k(C::Need).ag(S).co(5))),
        row("I need ten coins.", Assert, Some(k(C::Need).ag(S).co(10))),
        row("I need an axe tomorrow.", Assert, Some(k(C::Need).ag(S).th(a(C::Axe)).tm(Time::Tomorrow))),
        row("I need two planks.", Assert, Some(k(C::Need).ag(S).th(b(C::Plank)).qt(2))),
        row("Why do you need wood?", AskWh(Why), Some(k(C::Need).ag(U).th(b(C::Wood)))),
        row("Why do you want bread?", AskWh(Why), Some(k(C::Want).ag(U).th(b(C::Bread)))),
        // objects and owners
        row("Whose notebook is on this table?", AskWh(Whose), Some(k(C::Be).ag(b(C::Notebook)).ow(Arg::Asked).pl(t(C::Table, Det::This)))),
        row("Whose axe is this?", AskWh(Whose), Some(k(C::Be).ag(b(C::Axe)).ow(Arg::Asked))),
        row("Whose key is this?", AskWh(Whose), Some(k(C::Be).ag(b(C::Key)).ow(Arg::Asked))),
        row("This is my notebook.", Assert, Some(k(C::Be).ag(IT).th(t(C::Notebook, Det::My)).ow(S))),
        row("That's my axe.", Assert, Some(k(C::Be).ag(IT).th(t(C::Axe, Det::My)).ow(S))),
        row("The axe is on the table.", Assert, Some(k(C::Be).ag(the(C::Axe)).pl(the(C::Table)))),
        row("It's on the table.", Assert, Some(k(C::Be).ag(IT).pl(the(C::Table)))),
        row("Where is the inn?", AskWh(Where), Some(k(C::Be).ag(the(C::Inn)).pl(Arg::Asked))),
        row("Where is Ada?", AskWh(Where), Some(k(C::Be).ag(ada.clone()).pl(Arg::Asked))),
        row("Is the axe on the table?", AskIf, Some(k(C::Be).ag(the(C::Axe)).pl(the(C::Table)))),
        row("Ada's axe is at the inn.", Assert, Some(k(C::Be).ag(the(C::Axe)).ow(ada.clone()).pl(the(C::Inn)))),
        row("Who has the axe?", AskWh(Who), Some(k(C::Have).ag(Arg::Asked).th(the(C::Axe)))),
        row("I have your notebook.", Assert, Some(k(C::Have).ag(S).th(t(C::Notebook, Det::Your)).ow(U))),
        row("Is there bread at the inn?", AskIf, Some(k(C::Be).ag(b(C::Bread)).pl(the(C::Inn)))),
        row("There is a bowl on the table.", Assert, Some(k(C::Be).ag(a(C::Bowl)).pl(the(C::Table)))),
        row("What is on the table?", AskWh(What), Some(k(C::Be).ag(Arg::Asked).pl(the(C::Table)))),
        row("The axe is in the workshop.", Assert, Some(k(C::Be).ag(the(C::Axe)).pl(the(C::Workshop)))),
        row("Who owns the farm?", AskWh(Who), Some(k(C::Own).ag(Arg::Asked).th(the(C::Farm)))),
        row("I own a shop.", Assert, Some(k(C::Own).ag(S).th(a(C::Shop)))),
        row("Whose bread is on the table?", AskWh(Whose), Some(k(C::Be).ag(b(C::Bread)).ow(Arg::Asked).pl(the(C::Table)))),
        row("Do you know Ada?", AskIf, Some(k(C::Know).ag(U).pa(ada.clone()))),
        row("Does Ada have the key?", AskIf, Some(k(C::Have).ag(ada.clone()).th(the(C::Key)))),
        // places
        row("Where is the shop?", AskWh(Where), Some(k(C::Be).ag(the(C::Shop)).pl(Arg::Asked))),
        row("I'm at the inn.", Assert, Some(k(C::Be).ag(S).pl(the(C::Inn)))),
        row("Are you at home?", AskIf, Some(k(C::Be).ag(U).pl(the(C::Home)))),
        row("Come to the farm.", Request, Some(k(C::Come).ag(U).pl(the(C::Farm)))),
        row("Let's go to the forest.", Propose, Some(k(C::Go).ag(WE).pl(the(C::Forest)))),
        row("Where can I find wood?", AskWh(Where), Some(k(C::Find).ag(S).th(b(C::Wood)).pl(Arg::Asked))),
        row("Go to the town tomorrow.", Request, Some(k(C::Go).ag(U).pl(the(C::Town)).tm(Time::Tomorrow))),
        row("Is the inn near the river?", AskIf, Some(k(C::Be).ag(the(C::Inn)).pl(the(C::River)))),
        row("Where did you find the key?", AskWh(Where), Some(k(C::Find).ag(U).th(the(C::Key)).pl(Arg::Asked))),
        // offers
        row("I can sell you bread.", Offer, Some(k(C::Sell).ag(S).pa(U).th(b(C::Bread)))),
        row("I can give you a room.", Offer, Some(k(C::Give).ag(S).pa(U).th(a(C::Room)))),
        row("I sell bread.", Assert, Some(k(C::Sell).ag(S).th(b(C::Bread)))),
        row("Would you like some bread?", Offer, Some(k(C::Give).ag(S).pa(U).th(b(C::Bread)))),
        row("Shall I bring wood?", Offer, Some(k(C::Bring).ag(S).th(b(C::Wood)))),
        row("I can help you.", Offer, Some(k(C::HelpV).ag(S).pa(U))),
        row("I can lend you my axe.", Offer, Some(k(C::Lend).ag(S).pa(U).th(t(C::Axe, Det::My)).ow(S))),
        row("I can make a table for you.", Offer, Some(k(C::Make).ag(S).th(a(C::Table)).pa(U))),
        row("I can sell you bread for 3 coins.", Offer, Some(k(C::Sell).ag(S).pa(U).th(b(C::Bread)).co(3))),
        row("I can't help you.", Refuse, Some(k(C::HelpV).ag(S).pa(U))),
        // prices and quantities
        row("How much is it?", AskWh(HowMuch), Some(k(C::Cost).th(IT))),
        row("How much is the axe?", AskWh(HowMuch), Some(k(C::Cost).th(the(C::Axe)))),
        row("How much does the axe cost?", AskWh(HowMuch), Some(k(C::Cost).th(the(C::Axe)))),
        row("How much for the axe?", AskWh(HowMuch), Some(k(C::Cost).th(the(C::Axe)))),
        row("How much do two loaves cost?", AskWh(HowMuch), Some(k(C::Cost).th(b(C::Bread)).qt(2))),
        row("The axe costs 5 coins.", Assert, Some(k(C::Cost).th(the(C::Axe)).co(5))),
        row("It's 5 coins.", Assert, Some(k(C::Cost).th(IT).co(5))),
        row("Bread is 3 coins.", Assert, Some(k(C::Cost).th(b(C::Bread)).co(3))),
        row("Two loaves for 6 coins.", Offer, Some(k(C::Sell).ag(S).th(b(C::Bread)).qt(2).co(6))),
        row("Do you have bread?", AskIf, Some(k(C::Have).ag(U).th(b(C::Bread)))),
        row("How many loaves do you have?", AskWh(HowMany), Some(k(C::Have).ag(U).th(b(C::Bread)))),
        row("I have three planks.", Assert, Some(k(C::Have).ag(S).th(b(C::Plank)).qt(3))),
        row("Do you have two axes?", AskIf, Some(k(C::Have).ag(U).th(b(C::Axe)).qt(2))),
        row("Is it 5 coins?", AskIf, Some(k(C::Cost).th(IT).co(5))),
        row("How many coins do you need?", AskWh(HowMany), Some(k(C::Need).ag(U).th(b(C::Coin)))),
        row("I have twenty five coins.", Assert, Some(k(C::Have).ag(S).co(25))),
        // requests
        row("Can I borrow your axe until tomorrow?", Request, Some(k(C::Borrow).ag(S).th(t(C::Axe, Det::Your)).ow(U).tm(until(Time::Tomorrow)))),
        row("Can you help me?", Request, Some(k(C::HelpV).ag(U).pa(S))),
        row("Could you bring wood tomorrow?", Request, Some(k(C::Bring).ag(U).th(b(C::Wood)).tm(Time::Tomorrow))),
        row("Please give me bread.", Request, Some(k(C::Give).ag(U).pa(S).th(b(C::Bread)))),
        row("Give me the axe.", Request, Some(k(C::Give).ag(U).pa(S).th(the(C::Axe)))),
        row("Can I have a room?", Request, Some(k(C::Have).ag(S).th(a(C::Room)))),
        row("Can I stay at the inn?", Request, Some(k(C::Stay).ag(S).pl(the(C::Inn)))),
        row("Don't give him the axe.", Request, Some(k(C::Give).ag(U).pa(Arg::Third(0)).th(the(C::Axe)).ng())),
        row("Can I borrow it?", Request, Some(k(C::Borrow).ag(S).th(IT))),
        row("Would you lend me a hammer?", Request, Some(k(C::Lend).ag(U).pa(S).th(a(C::Hammer)))),
        row("Let me see the notebook.", Request, Some(k(C::See).ag(S).th(the(C::Notebook)))),
        row("Bring me wood.", Request, Some(k(C::Bring).ag(U).pa(S).th(b(C::Wood)))),
        row("Tell me the price.", Request, Some(k(C::Tell).ag(U).pa(S).th(the(C::Price)))),
        row("Help me with the roof.", Request, Some(k(C::HelpV).ag(U).pa(S).th(the(C::Roof)))),
        row("Could I have some water?", Request, Some(k(C::Have).ag(S).th(b(C::Water)))),
        row("Can you sell me two loaves?", Request, Some(k(C::Sell).ag(U).pa(S).th(b(C::Bread)).qt(2))),
        // promises
        row("I can bring wood tomorrow.", Promise, Some(k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Tomorrow))),
        row("I will bring the planks on day 5.", Promise, Some(k(C::Bring).ag(S).th(t(C::Plank, Det::The)).tm(Time::Day(4)))),
        row("I'll build the table.", Promise, Some(k(C::Build).ag(S).th(the(C::Table)))),
        row("I promise to pay you tomorrow.", Promise, Some(k(C::Pay).ag(S).pa(U).tm(Time::Tomorrow))),
        row("I promise not to take the axe.", Promise, Some(k(C::Take).ag(S).th(the(C::Axe)).ng())),
        row("I will help you later.", Promise, Some(k(C::HelpV).ag(S).pa(U).tm(Time::Later))),
        row("I'll pay 5 coins.", Promise, Some(k(C::Pay).ag(S).co(5))),
        row("I will pay you 5 coins for the axe.", Promise, Some(k(C::Pay).ag(S).pa(U).co(5).th(the(C::Axe)))),
        row("I will come tomorrow.", Promise, Some(k(C::Come).ag(S).tm(Time::Tomorrow))),
        row("I won't tell.", Refuse, Some(k(C::Tell).ag(S))),
        // proposals
        row("Why don't we build a road through the forest?", Propose, Some(k(C::Build).ag(WE).th(a(C::Road)).pl(the(C::Forest)))),
        row("Let's cut some wood.", Propose, Some(k(C::Cut).ag(WE).th(b(C::Wood)))),
        row("Shall we eat?", Propose, Some(k(C::Eat).ag(WE))),
        row("We could build a bridge over the river.", Propose, Some(k(C::Build).ag(WE).th(a(C::Bridge)).pl(the(C::River)))),
        row("How about building a shop?", Propose, Some(k(C::Build).ag(WE).th(a(C::Shop)))),
        row("Let's not go to the forest.", Propose, Some(k(C::Go).ag(WE).pl(the(C::Forest)).ng())),
        row("Should we build a road?", Propose, Some(k(C::Build).ag(WE).th(a(C::Road)))),
        row("Why don't we meet at the inn tomorrow?", Propose, Some(k(C::Meet).ag(WE).pl(the(C::Inn)).tm(Time::Tomorrow))),
        // reasons
        row("I need wood because I want to build a road.", Assert, Some(k(C::Need).ag(S).th(b(C::Wood)).rs(k(C::Want).ag(S).th(b(C::Build)).pa(a(C::Road))))),
        row("I'm going to the shop because I need bread.", Assert, Some(k(C::Go).ag(S).pl(the(C::Shop)).rs(k(C::Need).ag(S).th(b(C::Bread))))),
        row("I want bread because I need food.", Assert, Some(k(C::Want).ag(S).th(b(C::Bread)).rs(k(C::Need).ag(S).th(b(C::Food))))),
        row("Because I need bread.", Assert, Some(k(C::Be).rs(k(C::Need).ag(S).th(b(C::Bread))))),
        // yes/no and wh
        row("Do you have a room?", AskIf, Some(k(C::Have).ag(U).th(a(C::Room)))),
        row("Did you sell the axe?", AskIf, Some(k(C::Sell).ag(U).th(the(C::Axe)))),
        row("Is Ada at the inn?", AskIf, Some(k(C::Be).ag(ada.clone()).pl(the(C::Inn)))),
        row("Are you coming tomorrow?", AskIf, Some(k(C::Come).ag(U).tm(Time::Tomorrow).on())),
        row("Who told you that?", AskWh(Who), Some(k(C::Tell).ag(Arg::Asked).pa(U).th(IT))),
        row("When can I come?", AskWh(When), Some(k(C::Come).ag(S))),
        row("When do you open the shop?", AskWh(When), Some(k(C::Open).ag(U).th(the(C::Shop)))),
        row("Who sells bread?", AskWh(Who), Some(k(C::Sell).ag(Arg::Asked).th(b(C::Bread)))),
        row("What do you sell?", AskWh(What), Some(k(C::Sell).ag(U).th(Arg::Asked))),
        row("Who can help me?", AskWh(Who), Some(k(C::HelpV).ag(Arg::Asked).pa(S))),
        row("What did you say?", AskWh(What), Some(k(C::Say).ag(U).th(Arg::Asked))),
        row("Why are you at the inn?", AskWh(Why), Some(k(C::Be).ag(U).pl(the(C::Inn)))),
        // negation
        row("I don't have bread.", Assert, Some(k(C::Have).ag(S).th(b(C::Bread)).ng())),
        row("I can't build a road.", Refuse, Some(k(C::Build).ag(S).th(a(C::Road)))),
        row("Ada doesn't live here.", Assert, Some(k(C::Live).ag(ada.clone()).ng())),
        row("You aren't at home.", Assert, Some(k(C::Be).ag(U).pl(the(C::Home)).ng())),
        row("There isn't any bread.", Assert, Some(k(C::Be).ag(t(C::Bread, Det::Some)).ng())),
        row("I never take the axe.", Assert, Some(k(C::Take).ag(S).th(the(C::Axe)).ng())),
        row("Don't you have bread?", AskIf, Some(k(C::Have).ag(U).th(b(C::Bread)).ng())),
        // time
        row("I need wood today.", Assert, Some(k(C::Need).ag(S).th(b(C::Wood)).tm(Time::Today))),
        row("I was at the inn yesterday.", Assert, Some(k(C::Be).ag(S).pl(the(C::Inn)).tm(Time::Yesterday))),
        row("Come now.", Request, Some(k(C::Come).ag(U).tm(Time::Now))),
        row("I can bring wood later.", Promise, Some(k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Later))),
        row("I need the axe until day 3.", Assert, Some(k(C::Need).ag(S).th(the(C::Axe)).tm(until(Time::Day(2))))),
        row("On day 5 I work at the farm.", Assert, Some(k(C::WorkV).ag(S).pl(the(C::Farm)).tm(Time::Day(4)))),
        row("Tomorrow I can bring wood.", Promise, Some(k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Tomorrow))),
        row("Tonight I sleep at the inn.", Assert, Some(k(C::Sleep).ag(S).pl(the(C::Inn)).tm(Time::Today))),
        // clarifications
        row("I mean the axe.", Clarify, Some(k(C::Be).th(the(C::Axe)))),
        row("Do you mean the axe?", Clarify, Some(k(C::Be).th(the(C::Axe)))),
        // certainty (the content, the certainty is in its own test)
        row("I think Ada has the key.", Assert, Some(k(C::Have).ag(ada.clone()).th(the(C::Key)))),
        row("I heard that Bram sells bread.", Assert, Some(k(C::Sell).ag(nm("Bram")).th(b(C::Bread)))),
        row("Maybe I have bread.", Assert, Some(k(C::Have).ag(S).th(b(C::Bread)))),
        row("I don't know if Ada has the key.", Assert, Some(k(C::Have).ag(ada).th(the(C::Key)))),
        // cues do not change the meaning
        row("Do you have bread? 🙂", AskIf, Some(k(C::Have).ag(U).th(b(C::Bread)))),
        row("I need wood :(", Assert, Some(k(C::Need).ag(S).th(b(C::Wood)))),
        row("Can you help me? ;)", Request, Some(k(C::HelpV).ag(U).pa(S))),
        row("Hello, can I borrow your axe?", Request, Some(k(C::Borrow).ag(S).th(t(C::Axe, Det::Your)).ow(U))),
        // negated refusals
        row("I won't lend it.", Refuse, Some(k(C::Lend).ag(S).th(IT))),
        row("I will not lend it.", Refuse, Some(k(C::Lend).ag(S).th(IT))),
        row("I don't want to sell it.", Refuse, Some(k(C::Sell).ag(S).th(IT))),
        row("I do not want to sell it.", Refuse, Some(k(C::Sell).ag(S).th(IT))),
        row("I can't help you today.", Refuse, Some(k(C::HelpV).ag(S).pa(U).tm(Time::Today))),
        row("I cannot help you today.", Refuse, Some(k(C::HelpV).ag(S).pa(U).tm(Time::Today))),
        row("I'm not going to sell the axe.", Refuse, Some(k(C::Sell).ag(S).th(the(C::Axe)))),
        row("I am not going to give you bread.", Refuse, Some(k(C::Give).ag(S).pa(U).th(b(C::Bread)))),
        row("I refuse to sell the axe.", Refuse, Some(k(C::Sell).ag(S).th(the(C::Axe)))),
        row("I refuse to help you.", Refuse, Some(k(C::HelpV).ag(S).pa(U))),
        row("No, I won't.", Refuse, None),
        row("I can't.", Refuse, None),
        row("No, I won't lend you the axe.", Refuse, Some(k(C::Lend).ag(S).pa(U).th(the(C::Axe)))),
        row("I won't sell wood tomorrow.", Refuse, Some(k(C::Sell).ag(S).th(b(C::Wood)).tm(Time::Tomorrow))),
        row("I won't help you because I need bread.", Refuse, Some(k(C::HelpV).ag(S).pa(U).rs(k(C::Need).ag(S).th(b(C::Bread))))),
        row("I don't want to build a road.", Refuse, Some(k(C::Build).ag(S).th(a(C::Road)))),
        row("I can't build a road because I need wood.", Refuse, Some(k(C::Build).ag(S).th(a(C::Road)).rs(k(C::Need).ag(S).th(b(C::Wood))))),
        row("I will not give you the axe.", Refuse, Some(k(C::Give).ag(S).pa(U).th(the(C::Axe)))),
        row("I'm not going to bring wood.", Refuse, Some(k(C::Bring).ag(S).th(b(C::Wood)))),
        row("I refuse to build a bridge.", Refuse, Some(k(C::Build).ag(S).th(a(C::Bridge)))),
        row("I won't pay you.", Refuse, Some(k(C::Pay).ag(S).pa(U))),
        // times of day
        social("Good day.", Greet),
        social("Good evening.", Greet),
        social("Good afternoon.", Greet),
        social("Good night.", Farewell),
        row("Yes, I will bring wood tomorrow.", Promise, Some(k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Tomorrow))),
        row("No, I don't have bread.", Assert, Some(k(C::Have).ag(S).th(b(C::Bread)).ng())),
    ]
}

fn best(text: &str) -> Option<Reading> {
    Engine.analyze(text, &LanguageContext::everything()).readings.into_iter().next()
}

#[test]
fn parse_table() {
    let rows = table();
    assert!(rows.len() >= 150, "only {} rows", rows.len());
    let mut bad = Vec::new();
    for (text, act, content) in &rows {
        match best(text) {
            Some(r) if r.utt.act == *act && r.utt.content.as_ref().map(without_mirrored_ends) == *content => {}
            // `Content`'s debug text leaves its typed participants out, so a row that differs only there prints alike: show them
            Some(r) => bad.push(format!(
                "{text:?}\n   got  {:?} {:?} participants {:?}\n   want {act:?} {content:?} participants {:?}",
                r.utt.act,
                r.utt.content,
                r.utt.content.as_ref().map(|c| &c.participants),
                content.as_ref().map(|c| &c.participants)
            )),
            None => bad.push(format!("{text:?}: no reading")),
        }
    }
    assert!(bad.is_empty(), "{} of {} rows differ:\n{}", bad.len(), rows.len(), bad.join("\n"));
}

#[test]
fn table_inputs_are_unique() {
    let rows = table();
    let set: BTreeSet<&str> = rows.iter().map(|r| r.0).collect();
    assert_eq!(set.len(), rows.len());
}

#[test]
fn certainty_is_read() {
    let cx = LanguageContext::everything();
    for (text, want) in [
        ("I have bread.", Certainty::Sure),
        ("I think I have bread.", Certainty::Think),
        ("I heard that Ada has bread.", Certainty::Heard),
        ("Maybe I have bread.", Certainty::Guess),
        ("I don't know.", Certainty::DontKnow),
        ("I don't know if I have bread.", Certainty::DontKnow),
    ] {
        let a = Engine.analyze(text, &cx);
        assert_eq!(a.readings[0].certainty, want, "{text}");
    }
    let a = Engine.analyze("I don't know.", &cx);
    assert_eq!(a.readings[0].utt.act, Act::Assert);
    assert_eq!(a.readings[0].utt.content, None);
}

#[test]
fn cues_are_ambiguous_looks() {
    let cx = LanguageContext::everything();
    let cue = |s: &str| Engine.analyze(s, &cx).readings[0].utt.cue;
    assert_eq!(cue("Hello 🙂"), Some(Cue::Smile));
    assert_eq!(cue("Hello :)"), Some(Cue::Smile));
    assert_eq!(cue("Hello ;)"), Some(Cue::Wink));
    assert_eq!(cue("Hello :("), Some(Cue::Frown));
    assert_eq!(cue("Hello :D"), Some(Cue::Laugh));
    assert_eq!(cue("Hello 👋🏽"), Some(Cue::Wave));
    assert_eq!(cue("Hello 🤷‍♀️"), Some(Cue::Shrug));
    assert_eq!(cue("Hello"), None);
    // a cue is not an emotion and changes no act
    assert_eq!(Engine.analyze("Hello 😠", &cx).readings[0].utt.act, Act::Greet);
}

// ---- unknown words, restricted vocabularies ----

fn without(cs: &[Concept]) -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.knows.retain(|c| !cs.contains(c));
    cx
}

#[test]
fn the_same_line_is_understood_differently() {
    let line = "Do you have bread?";
    let full = Engine.analyze(line, &LanguageContext::everything());
    let poor = Engine.analyze(line, &without(&[C::Bread]));
    assert!(full.unknown.is_empty());
    assert_eq!(poor.unknown, vec![(12, 17)]);
    assert!(poor.readings[0].confidence < full.readings[0].confidence);
    assert_eq!(poor.readings[0].utt.content.as_ref().map(|c| c.thing.clone()), Some(Arg::Unknown));
    assert_eq!(full.readings[0].utt.act, poor.readings[0].utt.act);
    // an unknown verb is still a clause, with less confidence
    let a = Engine.analyze("I can build a road.", &without(&[C::Build]));
    assert_eq!(a.unknown.len(), 1);
    assert!(a.readings[0].confidence < 92);
    // a word that is not in the lexicon at all
    let a = Engine.analyze("Do you have a zorble?", &LanguageContext::everything());
    assert_eq!(a.unknown, vec![(14, 20)]);
}

#[test]
fn unsupported_syntax_gives_no_reading() {
    let cx = LanguageContext::everything();
    // a condition is read since packet 5L4; a list with an article after "and" is not
    let a = Engine.analyze("If you give me bread then I will pay.", &cx);
    assert!(a.readings.first().is_some_and(|r| r.utt.content.as_ref().is_some_and(|c| c.link.is_some())));
    // two things joined as one role are read since packet A2b: the message holds the same event twice
    let a = Engine.analyze("I need a hammer and a saw.", &cx);
    let m = speech::heard(a.readings.first().expect("a reading")).0;
    let Some(crate::mcl::Node::Op { op: crate::mcl::Op::And, args }) = m.nodes.first() else { panic!("not an And: {}", m.spell()) };
    assert!(args.iter().all(|x| matches!(m.nodes.get(x.0 as usize), Some(crate::mcl::Node::Ev { concept, .. }) if crate::mcl::legend::name_of(*concept) == "Need")));
    assert!(a.unsupported.is_none());
    // free text is never a command: a bare word has no meaning
    let a = Engine.analyze("quit", &cx);
    assert!(a.readings.is_empty());
    assert!(!a.unknown.is_empty());
    // a bare thing says no more than that there is such a thing: it asks for nothing
    let a = Engine.analyze("Bread.", &cx);
    assert!(a.readings.iter().all(|r| r.utt.act == Act::Assert && r.utt.content.as_ref().is_some_and(|c| c.pred == C::Exist)));
}

#[test]
fn missing_roles_are_reported() {
    let cx = LanguageContext::everything();
    assert_eq!(Engine.analyze("I need.", &cx).missing, vec![Role::Thing]);
    assert_eq!(Engine.analyze("Can I borrow?", &cx).missing, vec![Role::Thing]);
    assert!(Engine.analyze("I need wood.", &cx).missing.is_empty());
}

// ---- follow-ups ----

fn with_last(u: Utterance) -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.last = Some(u);
    cx
}

fn said(act: Act, c: Content) -> Utterance {
    Utterance { act, content: Some(c), cue: None }
}

#[test]
fn follow_ups_resolve_through_the_context() {
    // A single noun answers the clarification asked by the trade path; the same fragment stays unsupported alone.
    let cx = with_last(said(Act::Clarify, k(C::Be).th(Arg::Asked)));
    let r = Engine.analyze("bread", &cx);
    assert_eq!(r.readings.first().map(|r| r.utt.act), Some(Act::Assert));
    assert_eq!(r.readings.first().and_then(|r| r.utt.content.clone()), Some(k(C::Exist).ag(b(C::Bread))));

    // "How much is it?" with one thing spoken of
    let mut cx = LanguageContext::everything();
    cx.referents = vec![Referent { id: 7, concept: C::Axe, person: false, name: None }];
    let r = &Engine.analyze("How much is it?", &cx).readings[0];
    assert_eq!(
        r.utt.content,
        Some(k(C::Cost).th(Arg::Thing { concept: C::Axe, det: Det::The, referent: Some(7) }))
    );
    // "Can I borrow it?" through the last thing said
    let cx = with_last(said(Act::Offer, k(C::Sell).ag(S).th(b(C::Hammer))));
    let a = Engine.analyze("Can I borrow it?", &cx);
    assert_eq!(a.readings[0].utt.content, Some(k(C::Borrow).ag(S).th(the(C::Hammer))));
    assert!(!a.ambiguous_ref);
    // "What about tomorrow?" keeps the question and moves its time
    let cx = with_last(said(Act::AskIf, k(C::Have).ag(U).th(b(C::Bread))));
    let r = &Engine.analyze("What about tomorrow?", &cx).readings[0];
    assert_eq!(r.utt.act, Act::AskIf);
    assert_eq!(r.utt.content, Some(k(C::Have).ag(U).th(b(C::Bread)).tm(Time::Tomorrow)));
    // "Why?" asks about the last claim
    let cx = with_last(said(Act::Assert, k(C::Have).ag(S).th(b(C::Bread)).ng()));
    let r = &Engine.analyze("Why?", &cx).readings[0];
    assert_eq!(r.utt.act, Act::AskWh(Wh::Why));
    assert_eq!(r.utt.content, Some(k(C::Have).ag(S).th(b(C::Bread)).ng()));
    assert!(r.confidence < 92);
    // "Who told you that?" needs no context and does not bind "that" to a thing
    let mut cx = LanguageContext::everything();
    cx.referents = vec![Referent { id: 1, concept: C::Axe, person: false, name: None }];
    let a = Engine.analyze("Who told you that?", &cx);
    assert_eq!(a.readings[0].utt.content, Some(k(C::Tell).ag(Arg::Asked).pa(U).th(IT)));
    assert!(!a.ambiguous_ref);
    // a short answer fills the gap of the question before it
    let cx = with_last(said(Act::AskWh(Wh::HowMuch), k(C::Cost).th(the(C::Axe))));
    let r = &Engine.analyze("Five coins.", &cx).readings[0];
    assert_eq!(r.utt.act, Act::Assert);
    assert_eq!(r.utt.content, Some(k(C::Cost).th(the(C::Axe)).co(5)));
    let cx = with_last(said(Act::AskWh(Wh::Where), k(C::Live).ag(U).pl(Arg::Asked)));
    let r = &Engine.analyze("At the farm.", &cx).readings[0];
    assert_eq!(r.utt.content, Some(k(C::Live).ag(U).pl(the(C::Farm))));
    // and without a question before it, a bare answer has no meaning
    assert!(Engine.analyze("Five coins.", &LanguageContext::everything()).readings.is_empty());
}

include!("tests/part_2.rs");
include!("tests/part_3.rs");
