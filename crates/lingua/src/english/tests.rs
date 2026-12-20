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
        social("Say that again", Clarify),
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
        row("I'm going to the shop.", Assert, Some(k(C::Go).ag(S).pl(the(C::Shop)))),
        row("I am cutting wood.", Assert, Some(k(C::Cut).ag(S).th(b(C::Wood)))),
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
        // "I need help." asks for it (the paraphrase class help-me, docs/lingua.md#paraphrase-classes).
        row("I need help.", Request, Some(k(C::HelpV).ag(U).pa(S))),
        row("I want bread.", Assert, Some(k(C::Want).ag(S).th(b(C::Bread)))),
        row("I need to build a road.", Assert, Some(k(C::Need).ag(S).th(b(C::Build)).pa(a(C::Road)))),
        row("I want to eat.", Assert, Some(k(C::Want).ag(S).th(b(C::Eat)))),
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
        row("Are you at home?", AskIf, Some(k(C::Be).ag(U).pl(b(C::Home)))),
        row("Come to the farm.", Request, Some(k(C::Come).ag(U).pl(the(C::Farm)))),
        row("Let's go to the forest.", Propose, Some(k(C::Go).ag(WE).pl(the(C::Forest)))),
        row("Where can I find wood?", AskWh(Where), Some(k(C::Find).ag(S).th(b(C::Wood)).pl(Arg::Asked))),
        row("Go to the town tomorrow.", Request, Some(k(C::Go).ag(U).pl(the(C::Town)).tm(Time::Tomorrow))),
        row("Is the inn near the river?", AskIf, Some(k(C::Be).ag(the(C::Inn)).pl(the(C::River)))),
        row("Where did you find the key?", AskWh(Where), Some(k(C::Find).ag(U).th(the(C::Key)).pl(Arg::Asked))),
        // offers
        row("I can sell you bread.", Offer, Some(k(C::Sell).ag(S).pa(U).th(b(C::Bread)))),
        row("I can give you a room.", Offer, Some(k(C::Give).ag(S).pa(U).th(a(C::Room)))),
        row("I sell bread.", Offer, Some(k(C::Sell).ag(S).th(b(C::Bread)))),
        row("Would you like some bread?", Offer, Some(k(C::Give).ag(S).pa(U).th(t(C::Bread, Det::Some)))),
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
        row("Could I have some water?", Request, Some(k(C::Have).ag(S).th(t(C::Water, Det::Some)))),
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
        row("Let's cut some wood.", Propose, Some(k(C::Cut).ag(WE).th(t(C::Wood, Det::Some)))),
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
        row("Are you coming tomorrow?", AskIf, Some(k(C::Come).ag(U).tm(Time::Tomorrow))),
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
        row("You aren't at home.", Assert, Some(k(C::Be).ag(U).pl(b(C::Home)).ng())),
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
            Some(r) if r.utt.act == *act && r.utt.content == *content => {}
            Some(r) => bad.push(format!("{text:?}\n   got  {:?} {:?}\n   want {act:?} {content:?}", r.utt.act, r.utt.content)),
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
    let a = Engine.analyze("I need a hammer and a saw.", &cx);
    assert!(a.readings.is_empty());
    assert_eq!(a.unsupported.map(|s| &"I need a hammer and a saw."[s.0..s.1]), Some("and a saw"));
    // free text is never a command: a bare word has no meaning
    let a = Engine.analyze("quit", &cx);
    assert!(a.readings.is_empty());
    assert!(!a.unknown.is_empty());
    let a = Engine.analyze("Bread.", &cx);
    assert!(a.readings.is_empty());
    assert!(a.unsupported.is_some());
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
    assert_eq!(r.readings.first().and_then(|r| r.utt.content.clone()), Some(k(C::Be).th(b(C::Bread))));
    assert!(Engine.analyze("Bread.", &LanguageContext::everything()).readings.is_empty());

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

#[test]
fn an_ambiguous_pronoun_is_marked() {
    let mut cx = LanguageContext::everything();
    cx.referents = vec![
        Referent { id: 1, concept: C::Axe, person: false, name: None },
        Referent { id: 2, concept: C::Bread, person: false, name: None },
    ];
    let a = Engine.analyze("Can I borrow it?", &cx);
    assert!(a.ambiguous_ref);
    // the most recent fits best, with less confidence
    assert_eq!(
        a.readings[0].utt.content.as_ref().map(|c| c.thing.clone()),
        Some(Arg::Thing { concept: C::Bread, det: Det::The, referent: Some(2) })
    );
    let clear = Engine.analyze("Can I borrow the axe?", &cx);
    assert!(!clear.ambiguous_ref);
    assert!(a.readings[0].confidence < clear.readings[0].confidence);
    // two people fit "he"
    let mut cx = LanguageContext::everything();
    cx.referents = vec![
        Referent { id: 1, concept: C::Man, person: true, name: Some("Bram".into()) },
        Referent { id: 2, concept: C::Man, person: true, name: Some("Cor".into()) },
    ];
    assert!(Engine.analyze("Does he have bread?", &cx).ambiguous_ref);
    // the thing said last settles which one is meant
    let mut cx = LanguageContext::everything();
    cx.referents = vec![
        Referent { id: 1, concept: C::Axe, person: false, name: None },
        Referent { id: 2, concept: C::Bread, person: false, name: None },
    ];
    cx.last = Some(said(Act::Offer, k(C::Sell).ag(S).th(b(C::Axe))));
    let a = Engine.analyze("Can I borrow it?", &cx);
    assert!(!a.ambiguous_ref);
    assert_eq!(
        a.readings[0].utt.content.as_ref().map(|c| c.thing.clone()),
        Some(Arg::Thing { concept: C::Axe, det: Det::The, referent: Some(1) })
    );
}

#[test]
fn names_of_the_speakers_are_recognised() {
    let mut cx = LanguageContext::everything();
    cx.speaker_name = Some("Ada".into());
    cx.addressee_name = Some("Bram".into());
    let r = &Engine.analyze("Bram, can you help Ada?", &cx).readings[0];
    assert_eq!(r.utt.content, Some(k(C::HelpV).ag(U).pa(S)));
}

// ---- unicode ----

#[test]
fn spans_stay_on_character_boundaries() {
    let pieces: Vec<&str> = vec![
        "a", "b", "bread", "Bread", "axe", "I", "you", "have", "need", "want", " ", " ", " ", ",", ".", "?", "!", "'",
        "’", "-", ":", ";", ":)", ":(", ";)", ":D", "<3", "ą", "ć", "ę", "ł", "ń", "ó", "ś", "ź", "ż", "Ł", "Ż",
        "Zażółć", "gęślą", "jaźń", "chleb", "🙂", "😂", "👍🏽", "👨\u{200D}👩\u{200D}👧", "🇵🇱", "🤷\u{200D}♀\u{FE0F}",
        "\u{200D}", "\u{FE0F}", "\u{0301}", "e\u{0301}", "日本語", "שלום", "١٢٣", "42", "3.5", "don't", "can't",
        "what's", "I'm", "Ada's", "tomorrow", "coins", "\u{2026}", "\u{2014}", "\n", "\t", "\u{1F3FB}", "\u{E0067}",
    ];
    let contexts = [LanguageContext::everything(), without(&[C::Bread, C::Have, C::Tomorrow]), {
        let mut cx = LanguageContext::everything();
        cx.knows.clear();
        cx
    }];
    for n in 0..2000u64 {
        let len = 1 + kernel::draw_below(77, 3, n, 0, 0, 24) as usize;
        let mut text = String::new();
        for j in 0..len {
            let p = kernel::draw_below(77, 3, n, 1 + j as u64, 1, pieces.len() as u32) as usize;
            text.push_str(pieces[p]);
        }
        for cx in &contexts {
            let a = Engine.analyze(&text, cx);
            let mut spans = a.unknown.clone();
            spans.extend(a.unsupported);
            for (s, e) in spans {
                assert!(s <= e && e <= text.len(), "{text:?} span {s}..{e}");
                assert!(text.is_char_boundary(s) && text.is_char_boundary(e), "{text:?} span {s}..{e}");
            }
            for r in &a.readings {
                assert!(r.confidence <= 100);
            }
        }
    }
}

#[test]
fn tokens_keep_their_spans() {
    let text = "Zażółć gęślą jaźń, don't 👍🏽 stop";
    for t in token::tokenize(text) {
        assert!(text.is_char_boundary(t.s) && text.is_char_boundary(t.e), "{t:?}");
        assert!(t.s < t.e);
    }
    let toks: Vec<String> = token::tokenize("I'm sure it's what we'll do, isn't it? Can't won't").into_iter().map(|t| t.t).collect();
    assert_eq!(
        toks,
        ["i", "am", "sure", "it", "is", "what", "we", "will", "do", ",", "is", "not", "it", "?", "can", "not", "will", "not"]
    );
    // a skin tone and a joined family are one cue each
    let cues = token::tokenize("👍🏽👨\u{200D}👩\u{200D}👧").into_iter().filter(|t| matches!(t.k, token::TK::Cue(_))).count();
    assert_eq!(cues, 2);
}

// ---- the lexicon ----

#[test]
fn the_lexicon_is_complete_and_consistent() {
    for (i, c) in Concept::ALL.iter().enumerate() {
        assert_eq!(*c as usize, i);
        let e = lex::entry(*c);
        assert_eq!(e.c, *c);
        assert_eq!(e.verb, c.is_verb());
        let hit = lex::lookup(e.w[0]);
        assert!(
            hit.noun.is_some_and(|h| h.0 == *c) || hit.verb.is_some_and(|h| h.0 == *c),
            "{c:?} is not found by its own word {:?}",
            e.w[0]
        );
    }
    assert!(Concept::ALL.len() >= 100);
    let base = LanguageContext::everything();
    assert_eq!(base.knows, base.says);
    assert_eq!(base.knows, Concept::ALL.into_iter().chain([Concept::Grain, Concept::Flour]).collect::<Vec<_>>());
    assert!(Concept::ALL.windows(2).all(|w| w[0] < w[1]), "the lists are sorted");
    // more general concepts chain to an end
    for c in Concept::ALL {
        let mut cur = c;
        for _ in 0..8 {
            match lex::general(cur) {
                Some(g) => cur = g,
                None => break,
            }
        }
        assert!(lex::general(cur).is_none(), "{c:?} loops");
    }
}

// ---- realization ----

fn plan(act: Act, c: Option<Content>) -> SpeechPlan {
    SpeechPlan {
        utt: Utterance { act, content: c, cue: None },
        certainty: Certainty::Sure,
        register: Register::Plain,
        emoji: false,
    }
}

fn say(p: &SpeechPlan) -> String {
    Engine.realize(p, &LanguageContext::everything()).text
}

#[test]
fn some_lines_read_well() {
    let p = plan(Act::AskIf, Some(k(C::Have).ag(U).th(b(C::Bread))));
    assert_eq!(say(&p), "Do you have bread?");
    let p = plan(Act::Request, Some(k(C::Borrow).ag(S).th(t(C::Axe, Det::Your)).ow(U).tm(until(Time::Tomorrow))));
    assert_eq!(say(&p), "Can I borrow your axe until tomorrow?");
    let p = plan(Act::Offer, Some(k(C::Sell).ag(S).pa(U).th(b(C::Bread)).qt(2).co(6)));
    assert_eq!(say(&p), "I can sell you two loaves for 6 coins.");
    let p = plan(Act::Propose, Some(k(C::Build).ag(WE).th(a(C::Road)).pl(the(C::Forest))));
    assert_eq!(say(&p), "Why don't we build a road through the forest?");
    let p = plan(Act::Promise, Some(k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Tomorrow)));
    assert_eq!(say(&p), "I will bring wood tomorrow.");
    let p = plan(Act::AskWh(Wh::Whose), Some(k(C::Be).ag(b(C::Notebook)).ow(Arg::Asked).pl(t(C::Table, Det::This))));
    assert_eq!(say(&p), "Whose notebook is on this table?");
    let p = plan(Act::Assert, Some(k(C::Have).ag(S).th(b(C::Bread)).ng()));
    assert_eq!(say(&p), "I don't have bread.");
    let mut p = plan(Act::Assert, Some(k(C::Have).ag(S).th(b(C::Bread))));
    p.certainty = Certainty::Heard;
    assert_eq!(say(&p), "I heard that I have bread.");
    p.certainty = Certainty::Think;
    p.emoji = true;
    assert_eq!(say(&p), "I think I have bread. 🙂");
    let mut p = plan(Act::Assert, None);
    p.certainty = Certainty::DontKnow;
    assert_eq!(say(&p), "I don't know.");
    let mut p = plan(Act::Request, Some(k(C::HelpV).ag(U).pa(S)));
    p.register = Register::Curt;
    assert_eq!(say(&p), "Help me.");
    p.register = Register::Polite;
    assert_eq!(say(&p), "Could you help me, please?");
}


// ---- round trips ----

fn normalise(c: &Content) -> Content {
    let mut c = c.clone();
    let owned = c.owner != Arg::None;
    let qty = c.qty.is_some();
    let on_thing = matches!(c.thing, Arg::Thing { .. });
    let flat = |a: &mut Arg, holder: bool| {
        if let Arg::Thing { det, referent, .. } = a {
            *referent = None;
            if holder && (owned || (qty && *det == Det::A)) {
                *det = Det::Bare;
            }
        }
    };
    flat(&mut c.agent, !on_thing);
    flat(&mut c.thing, on_thing);
    flat(&mut c.patient, false);
    flat(&mut c.place, false);
    if let Some(r) = &c.reason {
        c.reason = Some(Box::new(normalise(r)));
    }
    c
}

struct Gen {
    out: Vec<SpeechPlan>,
}

const REGS: [Register; 4] = [Register::Plain, Register::Warm, Register::Curt, Register::Polite];
const CERTS: [Certainty; 5] =
    [Certainty::Sure, Certainty::Think, Certainty::Heard, Certainty::Guess, Certainty::DontKnow];

impl Gen {
    /// One plan with a register and certainty drawn from the seed.
    fn add(&mut self, act: Act, c: Content, statement: bool) {
        let n = self.out.len() as u64;
        let reg = REGS[kernel::draw_below(5, 1, n, 0, 0, 4) as usize];
        let cert = if statement { CERTS[kernel::draw_below(5, 1, n, 1, 0, 4) as usize] } else { Certainty::Sure };
        let emoji = kernel::draw_below(5, 1, n, 2, 0, 9) == 0;
        self.out.push(SpeechPlan { utt: Utterance { act, content: Some(c), cue: None }, certainty: cert, register: reg, emoji });
    }

    /// Every register and certainty for one content.
    fn cross(&mut self, act: Act, c: Content, statement: bool) {
        for reg in REGS {
            let certs: &[Certainty] = if statement { &CERTS[..4] } else { &CERTS[..1] };
            for cert in certs {
                self.out.push(SpeechPlan { utt: Utterance { act, content: Some(c.clone()), cue: None }, certainty: *cert, register: reg, emoji: false });
            }
        }
    }
}

fn plans() -> Vec<SpeechPlan> {
    let mut g = Gen { out: Vec::new() };
    let times = [Time::None, Time::Today, Time::Tomorrow, Time::Day(3), Time::Later, Time::Now, Time::Yesterday, until(Time::Tomorrow)];
    let things = [b(C::Bread), the(C::Axe), a(C::Room), b(C::Wood), the(C::Notebook), b(C::Help), a(C::Hammer), b(C::Plank)];
    let agents = [S, U, nm("Ada"), Arg::Third(0), Arg::Third(1), WE, Arg::Third(3)];
    let places = [the(C::Inn), the(C::Farm), b(C::Home), the(C::Forest), the(C::Table), the(C::Workshop)];
    // statements about having, needing and wanting
    for pred in [C::Have, C::Need, C::Want, C::Own] {
        for ag in &agents {
            for th in &things {
                for neg in [false, true] {
                    let tm = times[(g.out.len() * 7 + 3) % times.len()].clone();
                    let mut c = k(pred).ag(ag.clone()).th(th.clone()).tm(tm);
                    c.neg = neg;
                    g.add(Act::Assert, c, true);
                }
            }
        }
    }
    // being somewhere
    for ag in [S, U, nm("Ada"), Arg::Third(1), the(C::Axe), b(C::Bread), a(C::Bowl)] {
        for pl in &places {
            for neg in [false, true] {
                let tm = times[(g.out.len() * 5 + 1) % times.len()].clone();
                let mut c = k(C::Be).ag(ag.clone()).pl(pl.clone()).tm(tm);
                c.neg = neg;
                g.add(Act::Assert, c, true);
                let mut q = k(C::Be).ag(ag.clone()).pl(pl.clone());
                q.neg = neg;
                g.add(Act::AskIf, q, false);
            }
            g.add(Act::AskWh(Wh::Where), k(C::Be).ag(ag.clone()).pl(Arg::Asked), false);
        }
        g.add(Act::AskWh(Wh::What), k(C::Be).ag(Arg::Asked).pl(places[0].clone()), false);
    }
    // jobs and homes
    for pred in [C::WorkV, C::Live, C::Sleep, C::Stay] {
        for ag in [S, U, nm("Bram")] {
            for pl in &places {
                g.add(Act::Assert, k(pred).ag(ag.clone()).pl(pl.clone()), true);
            }
            g.add(Act::AskWh(Wh::Where), k(pred).ag(U).pl(Arg::Asked), false);
        }
    }
    // prices
    for th in [the(C::Axe), b(C::Bread), a(C::Room), the(C::Notebook), b(C::Wood)] {
        for coins in [1, 5, 12] {
            for neg in [false, true] {
                let mut c = k(C::Cost).th(th.clone()).co(coins);
                c.neg = neg;
                g.add(Act::Assert, c.clone(), true);
                g.add(Act::AskIf, c, false);
            }
        }
        g.add(Act::AskWh(Wh::HowMuch), k(C::Cost).th(th.clone()), false);
        g.add(Act::AskWh(Wh::HowMuch), k(C::Cost).th(th.clone()).qt(2), false);
        g.add(Act::Assert, k(C::Cost).th(th.clone()).qt(3).co(9), true);
        g.add(Act::AskWh(Wh::HowMuch), k(C::Cost).th(IT), false);
    }
    // names
    for ow in [S, U, nm("Bram")] {
        g.add(Act::Assert, name_is(ow.clone(), "Ada"), true);
        g.add(Act::AskWh(Wh::What), name_q(ow.clone()), false);
        g.add(Act::AskIf, name_is(ow, "Cor"), false);
    }
    // quantities and owners
    for (c, n) in [(C::Plank, 1), (C::Plank, 2), (C::Bread, 2), (C::Axe, 3), (C::Wood, 5)] {
        for ag in [S, U] {
            g.add(Act::Assert, k(C::Have).ag(ag.clone()).th(b(c)).qt(n), true);
            g.add(Act::AskIf, k(C::Have).ag(U).th(b(c)).qt(n), false);
            g.add(Act::Assert, k(C::Need).ag(ag).th(the(c)).qt(n), true);
        }
        g.add(Act::AskWh(Wh::HowMany), k(C::Have).ag(U).th(b(c)), false);
        g.add(Act::AskWh(Wh::HowMany), k(C::Need).ag(S).th(b(c)), false);
    }
    for ow in [S, U, nm("Ada"), Arg::Third(0), Arg::Third(1), Arg::Third(3)] {
        for th in [C::Axe, C::Notebook, C::Bowl, C::Key] {
            g.add(Act::Assert, k(C::Have).ag(S).th(the(th)).ow(ow.clone()), true);
            g.add(Act::AskIf, k(C::Have).ag(U).th(the(th)).ow(ow.clone()), false);
            g.add(Act::Assert, k(C::Be).ag(the(th)).ow(ow.clone()).pl(the(C::Table)), true);
        }
    }
    for th in [C::Axe, C::Notebook, C::Bowl, C::Key, C::Bed] {
        g.add(Act::AskWh(Wh::Whose), k(C::Be).ag(b(th)).ow(Arg::Asked), false);
        g.add(Act::AskWh(Wh::Whose), k(C::Be).ag(b(th)).ow(Arg::Asked).pl(the(C::Table)), false);
        g.add(Act::AskWh(Wh::Whose), k(C::Have).ag(U).th(b(th)).ow(Arg::Asked), false);
    }
    // questions
    for th in &things {
        g.add(Act::AskIf, k(C::Have).ag(U).th(th.clone()), false);
        g.add(Act::AskIf, k(C::Need).ag(U).th(th.clone()), false);
        g.add(Act::AskWh(Wh::Why), k(C::Need).ag(U).th(th.clone()), false);
        g.add(Act::AskWh(Wh::Why), k(C::Want).ag(U).th(th.clone()), false);
        g.add(Act::AskWh(Wh::Who), k(C::Have).ag(Arg::Asked).th(th.clone()), false);
        g.add(Act::AskWh(Wh::Who), k(C::Sell).ag(Arg::Asked).th(th.clone()), false);
        g.add(Act::AskWh(Wh::What), k(C::Sell).ag(U).th(Arg::Asked), false);
        g.add(Act::AskWh(Wh::Where), k(C::Find).ag(S).th(th.clone()).pl(Arg::Asked), false);
        g.add(Act::AskWh(Wh::When), k(C::Bring).ag(U).th(th.clone()), false);
    }
    for tm in times.iter().skip(1) {
        g.add(Act::AskIf, k(C::Come).ag(U).tm(tm.clone()), false);
        g.add(Act::AskWh(Wh::When), k(C::Come).ag(S), false);
    }
    // requests
    for ag in [U, S] {
        for pred in [C::Bring, C::Give, C::Borrow, C::Take, C::Buy, C::Make, C::Find, C::Lend] {
            for th in [b(C::Wood), the(C::Axe), a(C::Hammer), b(C::Bread)] {
                for tm in [Time::None, Time::Tomorrow, until(Time::Tomorrow), Time::Day(4), Time::Now] {
                    let mut c = k(pred).ag(ag.clone()).th(th.clone()).tm(tm);
                    if pred == C::Give || pred == C::Lend {
                        c = c.pa(if ag == U { S } else { U });
                    }
                    g.add(Act::Request, c, false);
                }
                if ag == U {
                    g.add(Act::Request, k(pred).ag(U).th(th.clone()).ng(), false);
                }
            }
        }
        g.add(Act::Request, k(C::HelpV).ag(ag.clone()).pa(if ag == U { S } else { U }), false);
        g.add(Act::Request, k(C::HelpV).ag(ag.clone()).pa(if ag == U { S } else { U }).th(the(C::Roof)), false);
        g.add(Act::Request, k(C::Come).ag(ag.clone()).pl(the(C::Farm)), false);
        g.add(Act::Request, k(C::Stay).ag(ag).pl(the(C::Inn)), false);
    }
    g.add(Act::Request, k(C::Borrow).ag(S).th(t(C::Axe, Det::Your)).ow(U).tm(until(Time::Tomorrow)), false);
    g.add(Act::Request, k(C::Borrow).ag(S).th(t(C::Axe, Det::My)).ow(Arg::Third(0)).tm(until(Time::Tomorrow)), false);
    // offers and promises
    for pred in [C::Sell, C::Give, C::Lend, C::Bring, C::Make, C::Build, C::HelpV] {
        for th in [b(C::Bread), a(C::Table), the(C::Axe), b(C::Wood)] {
            for coins in [None, Some(3), Some(8)] {
                for refusal in [false, true] {
                    for pa in [Arg::None, U] {
                        let mut c = k(pred).ag(S).th(th.clone()).pa(pa);
                        c.coins = coins;
                        if pred != C::HelpV || coins.is_none() {
                            let tm = [Time::None, Time::Now, Time::Today][g.out.len() % 3].clone();
                            // a negated offer is a refusal now
                            let act = if refusal { Act::Refuse } else { Act::Offer };
                            g.add(act, Content { time: tm, ..c }, !refusal);
                        }
                    }
                }
            }
        }
        for tm in [Time::Tomorrow, Time::Later, Time::Day(3), Time::None] {
            for neg in [false, true] {
                let mut c = k(pred).ag(S).th(b(C::Wood)).tm(tm.clone());
                c.neg = neg;
                g.add(Act::Promise, c, true);
            }
        }
    }
    for tm in [Time::Tomorrow, Time::Later, Time::None] {
        g.add(Act::Promise, k(C::Pay).ag(S).pa(U).tm(tm.clone()), true);
        g.add(Act::Promise, k(C::Pay).ag(S).co(5).tm(tm.clone()), true);
        g.add(Act::Promise, k(C::Pay).ag(S).pa(U).co(7).th(the(C::Axe)).tm(tm.clone()), true);
        g.add(Act::Promise, k(C::Come).ag(S).tm(tm), true);
    }
    // proposals
    for (pred, th, pl) in [
        (C::Build, a(C::Road), the(C::Forest)),
        (C::Build, a(C::Bridge), the(C::River)),
        (C::Cut, b(C::Wood), the(C::Forest)),
        (C::Make, a(C::Table), the(C::Workshop)),
    ] {
        for neg in [false, true] {
            for tm in [Time::None, Time::Tomorrow, Time::Day(2)] {
                let mut c = k(pred).ag(WE).th(th.clone()).pl(pl.clone()).tm(tm);
                c.neg = neg;
                g.add(Act::Propose, c, false);
            }
        }
    }
    for pl in &places {
        g.add(Act::Propose, k(C::Meet).ag(WE).pl(pl.clone()), false);
        g.add(Act::Propose, k(C::Go).ag(WE).pl(pl.clone()), false);
    }
    // reasons
    for (p1, t1, p2, t2) in [
        (C::Need, b(C::Wood), C::Want, b(C::Bread)),
        (C::Want, b(C::Bread), C::Need, b(C::Food)),
        (C::Need, a(C::Room), C::Have, b(C::Coin)),
    ] {
        for ag in [S, U, nm("Ada")] {
            g.add(Act::Assert, k(p1).ag(ag.clone()).th(t1.clone()).rs(k(p2).ag(S).th(t2.clone())), true);
            g.add(Act::AskWh(Wh::Why), k(p1).ag(U).th(t1.clone()), false);
        }
        g.add(Act::Assert, k(C::Be).rs(k(p2).ag(S).th(t2.clone())), true);
        g.add(Act::Assert, k(C::Go).ag(S).pl(the(C::Shop)).rs(k(p2).ag(S).th(t2)), true);
    }
    // a few contents across every register and certainty
    for c in [
        k(C::Have).ag(S).th(b(C::Bread)),
        k(C::Need).ag(Arg::Third(1)).th(the(C::Axe)).tm(Time::Tomorrow).ng(),
        k(C::Cost).th(the(C::Axe)).co(5),
        k(C::Be).ag(U).pl(the(C::Inn)),
        k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Tomorrow),
    ] {
        g.cross(Act::Assert, c, true);
    }
    g.cross(Act::Offer, k(C::Sell).ag(S).pa(U).th(b(C::Bread)).qt(2).co(6), true);
    g.cross(Act::Promise, k(C::Bring).ag(S).th(b(C::Wood)).tm(Time::Tomorrow), true);
    g.cross(Act::Request, k(C::Borrow).ag(S).th(t(C::Axe, Det::Your)).ow(U).tm(until(Time::Tomorrow)), false);
    g.cross(Act::Request, k(C::Bring).ag(U).th(b(C::Wood)).tm(Time::Tomorrow), false);
    g.cross(Act::Propose, k(C::Build).ag(WE).th(a(C::Road)).pl(the(C::Forest)), false);
    g.cross(Act::AskIf, k(C::Have).ag(U).th(b(C::Bread)), false);
    g.cross(Act::AskWh(Wh::HowMuch), k(C::Cost).th(the(C::Axe)), false);
    // social acts
    for reg in REGS {
        for act in [Act::Greet, Act::Farewell, Act::Thank, Act::Apologize, Act::Accept, Act::Refuse, Act::Clarify, Act::Exclaim] {
            g.out.push(SpeechPlan { utt: Utterance { act, content: None, cue: None }, certainty: Certainty::Sure, register: reg, emoji: false });
        }
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Farewell, content: Some(k(C::See).ag(S).pa(U).tm(Time::Tomorrow)), cue: None },
            certainty: Certainty::Sure,
            register: reg,
            emoji: false,
        });
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Clarify, content: Some(k(C::Be).th(the(C::Axe))), cue: None },
            certainty: Certainty::Sure,
            register: reg,
            emoji: false,
        });
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Assert, content: None, cue: None },
            certainty: Certainty::DontKnow,
            register: reg,
            emoji: false,
        });
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Refuse, content: Some(k(C::Give).ag(S).pa(U).th(the(C::Axe))), cue: None },
            certainty: Certainty::Sure,
            register: reg,
            emoji: false,
        });
        g.out.push(SpeechPlan {
            utt: Utterance { act: Act::Exclaim, content: Some(k(C::Have).ag(S).th(b(C::Bread))), cue: None },
            certainty: Certainty::Sure,
            register: reg,
            emoji: false,
        });
    }
    g.out
}

#[test]
fn analyze_after_realize_keeps_the_meaning() {
    let cx = LanguageContext::everything();
    let all = plans();
    assert!(all.len() >= 100);
    let mut bad = Vec::new();
    for p in &all {
        let r = Engine.realize(p, &cx);
        if r.text.is_empty() || !r.lost.is_empty() {
            bad.push(format!("{p:?}\n   realized {:?} lost {:?}", r.text, r.lost));
            continue;
        }
        let a = Engine.analyze(&r.text, &cx);
        let Some(got) = a.readings.first() else {
            bad.push(format!("{:?} -> {:?}: no reading (unsupported {:?})", p.utt, r.text, a.unsupported));
            continue;
        };
        let want_cert = if matches!(p.utt.act, Act::Assert | Act::Offer | Act::Promise) { p.certainty } else { Certainty::Sure };
        let same_content = match (&got.utt.content, &p.utt.content) {
            (Some(g), Some(w)) => normalise(g) == normalise(w),
            (None, None) => true,
            _ => false,
        };
        let cue_ok = got.utt.cue == if p.emoji { Some(Cue::Smile) } else { None };
        let content_free = p.utt.act == Act::Refuse || p.utt.act == Act::Exclaim && p.utt.content.is_none();
        // a refusal keeps what is refused, as a plain content
        let same_content = same_content || (content_free && p.utt.act == Act::Refuse && got.utt.content.is_some());
        if got.utt.act != p.utt.act || !same_content || got.certainty != want_cert || !cue_ok || !a.unknown.is_empty() || a.unsupported.is_some() {
            bad.push(format!(
                "{:?} {:?} {:?}\n   text {:?}\n   got  {:?} {:?} {:?} cue {:?} unknown {:?} unsup {:?}",
                p.utt.act, p.utt.content, p.certainty, r.text, got.utt.act, got.utt.content, got.certainty, got.utt.cue, a.unknown, a.unsupported
            ));
        }
    }
    let shown: Vec<String> = bad.iter().take(25).cloned().collect();
    assert!(bad.is_empty(), "{} of {} plans failed:\n{}", bad.len(), all.len(), shown.join("\n"));
}

#[test]
fn the_realizations_are_many_and_distinct() {
    let cx = LanguageContext::everything();
    let texts: BTreeSet<String> = plans().iter().map(|p| Engine.realize(p, &cx).text).collect();
    assert!(texts.len() >= 500, "{} unique texts", texts.len());
    assert!(!texts.contains(""));
}

fn poor() -> LanguageContext {
    let mut cx = LanguageContext::everything();
    cx.says = vec![
        C::Be, C::Have, C::Do, C::Want, C::Need, C::Give, C::Take, C::Know, C::Say, C::Bread, C::Food, C::Tool,
        C::Thing, C::Wood, C::Place, C::Person, C::Coin, C::Inn, C::Today,
    ];
    cx.says.sort();
    cx
}

#[test]
fn realization_stays_inside_the_vocabulary() {
    let cx = poor();
    let mut tried = 0;
    for p in plans() {
        let r = Engine.realize(&p, &cx);
        for c in &r.used {
            assert!(cx.says.contains(c), "{c:?} used outside the vocabulary in {:?}", r.text);
        }
        for tok in token::tokenize(&r.text) {
            if !matches!(tok.k, token::TK::Word) || lex::is_function(&tok.t) || tok.cap {
                continue;
            }
            let hit = lex::lookup(&tok.t);
            if hit.noun.is_none() && hit.verb.is_none() {
                continue;
            }
            let ok = hit.noun.is_some_and(|h| cx.says.contains(&h.0)) || hit.verb.is_some_and(|h| cx.says.contains(&h.0));
            assert!(ok, "{:?} says {:?}, which it cannot", p.utt.content, tok.t);
        }
        if r.text.is_empty() {
            assert!(p.utt.content.is_some() && !r.lost.is_empty() || p.utt.content.is_none(), "{p:?}");
        }
        tried += 1;
    }
    assert!(tried >= 100);
}

#[test]
fn a_missing_word_is_paraphrased_or_reported() {
    let cx = poor();
    // an axe is said as a tool
    let p = plan(Act::Assert, Some(k(C::Need).ag(S).th(a(C::Axe))));
    let r = Engine.realize(&p, &cx);
    assert_eq!(r.text, "I need a tool.");
    assert!(r.used.contains(&C::Tool) && !r.used.contains(&C::Axe));
    assert!(r.lost.is_empty());
    // a build is said as a make, a make as a do: here neither is known beyond Do
    let r = Engine.realize(&plan(Act::Assert, Some(k(C::Build).ag(S).th(b(C::Wood)))), &cx);
    assert_eq!(r.text, "I do wood.");
    // a time that cannot be said is reported, the rest is kept
    let r = Engine.realize(&plan(Act::Assert, Some(k(C::Need).ag(S).th(b(C::Bread)).tm(Time::Tomorrow))), &cx);
    assert_eq!(r.text, "I need bread.");
    assert_eq!(r.lost, vec![Role::Time]);
    // a thing with no general word is reported with its quantity and owner
    let c = k(C::Need).ag(S).th(the(C::Day)).qt(2).ow(U);
    let r = Engine.realize(&plan(Act::Assert, Some(c)), &cx);
    assert!(r.lost.contains(&Role::Thing) && r.lost.contains(&Role::Qty) && r.lost.contains(&Role::Owner));
    // coins need the word for coins
    let mut cx2 = poor();
    cx2.says.retain(|c| *c != C::Coin);
    let r = Engine.realize(&plan(Act::Assert, Some(k(C::Need).ag(S).co(5))), &cx2);
    assert!(r.lost.contains(&Role::Qty));
    // a verb with no general word cannot be said at all, and everything is reported
    let mut cx3 = poor();
    cx3.says.retain(|c| *c != C::Do);
    let r = Engine.realize(&plan(Act::Assert, Some(k(C::Sleep).ag(S).pl(the(C::Inn)))), &cx3);
    assert!(r.text.is_empty());
    assert!(r.lost.contains(&Role::Agent) && r.lost.contains(&Role::Place));
    // certainty is worded with known words, or with plain ones
    let mut p = plan(Act::Assert, None);
    p.certainty = Certainty::DontKnow;
    assert_eq!(Engine.realize(&p, &cx).text, "I don't know.");
    let mut cx4 = poor();
    cx4.says.retain(|c| *c != C::Know);
    assert_eq!(Engine.realize(&p, &cx4).text, "I am not sure.");
}

#[test]
fn registers_change_wording_not_meaning() {
    let cx = LanguageContext::everything();
    let c = k(C::Bring).ag(U).th(b(C::Wood)).tm(Time::Tomorrow);
    let mut seen = BTreeSet::new();
    for reg in REGS {
        let mut p = plan(Act::Request, Some(c.clone()));
        p.register = reg;
        let text = Engine.realize(&p, &cx).text;
        let r = Engine.analyze(&text, &cx).readings[0].clone();
        assert_eq!(r.utt.content, Some(c.clone()), "{text}");
        seen.insert(text);
    }
    assert_eq!(seen.len(), 4);
}

#[test]
fn a_greeting_uses_the_name_of_the_listener() {
    let mut cx = LanguageContext::everything();
    cx.addressee_name = Some("Ada".into());
    let mut p = plan(Act::Greet, None);
    p.register = Register::Warm;
    assert_eq!(Engine.realize(&p, &cx).text, "Hello, Ada!");
    assert_eq!(Engine.analyze("Hello, Ada!", &cx).readings[0].utt.act, Act::Greet);
}

#[test]
fn negated_refusals_that_are_not_supported_give_no_reading() {
    let cx = LanguageContext::everything();
    for text in ["I won't not help.", "I refuse to not help.", "I can't not help you.", "I'm not going to not sell it."] {
        let a = Engine.analyze(text, &cx);
        assert!(a.readings.is_empty() && a.unsupported.is_some(), "{text:?}: {:?}", a);
    }
}

fn refusals() -> Vec<SpeechPlan> {
    let mut out = Vec::new();
    let preds = [C::Lend, C::Sell, C::Give, C::HelpV, C::Build, C::Bring];
    let things = [IT, the(C::Axe), b(C::Bread), b(C::Wood), a(C::Road)];
    let times = [Time::None, Time::Today, Time::Tomorrow, Time::Later];
    for (i, pred) in preds.iter().enumerate() {
        for (j, th) in things.iter().enumerate() {
            for pa in [Arg::None, U] {
                let mut c = k(*pred).ag(S).th(th.clone()).pa(pa.clone()).tm(times[(i + j) % times.len()].clone());
                if pred == &C::HelpV {
                    c.thing = Arg::None;
                    if pa == Arg::None {
                        c.patient = U;
                    }
                }
                if (i + j) % 3 == 0 {
                    c = c.rs(k(C::Need).ag(S).th(b(C::Wood)));
                }
                for reg in [Register::Plain, Register::Curt, Register::Warm, Register::Polite] {
                    out.push(SpeechPlan {
                        utt: Utterance { act: Act::Refuse, content: Some(c.clone()), cue: None },
                        certainty: Certainty::Sure,
                        register: reg,
                        emoji: false,
                    });
                }
            }
        }
    }
    out
}

#[test]
fn refusals_round_trip_with_the_negation_kept() {
    let cx = LanguageContext::everything();
    let all = refusals();
    assert!(all.len() >= 30);
    let mut texts = BTreeSet::new();
    for p in &all {
        let r = Engine.realize(p, &cx);
        assert!(r.lost.is_empty(), "{:?} lost {:?}", p.utt, r.lost);
        assert!(r.text.contains("won't") || r.text.contains("will not"), "{:?}", r.text);
        texts.insert(r.text.clone());
        let a = Engine.analyze(&r.text, &cx);
        let got = a.readings.first().unwrap_or_else(|| panic!("{:?}: no reading", r.text));
        assert_eq!(got.utt.act, Act::Refuse, "{:?}", r.text);
        let want = p.utt.content.as_ref().map(normalise);
        assert_eq!(got.utt.content.as_ref().map(normalise), want, "{:?}", r.text);
        assert!(a.unsupported.is_none() && a.unknown.is_empty(), "{:?}", r.text);
    }
    assert!(texts.len() >= 30, "{} distinct", texts.len());
    let p = plan(Act::Refuse, Some(k(C::Lend).ag(S).th(IT)));
    assert_eq!(say(&p), "I won't lend it.");
    let p = plan(Act::Refuse, Some(k(C::HelpV).ag(S).pa(U).rs(k(C::Need).ag(S).th(b(C::Bread)))));
    assert_eq!(say(&p), "I won't help you because I need bread.");
}

#[test]
fn greetings_and_farewells_follow_the_time_of_day() {
    let mut cx = LanguageContext::everything();
    let said = |cx: &LanguageContext, act: Act, reg: Register| {
        let mut p = plan(act, None);
        p.register = reg;
        Engine.realize(&p, cx).text
    };
    assert_eq!(said(&cx, Act::Greet, Register::Plain), "Hello.");
    assert_eq!(said(&cx, Act::Farewell, Register::Plain), "Goodbye.");
    for (d, greet, bye) in [
        (Daypart::Morning, "Good morning.", "Goodbye."),
        (Daypart::Day, "Good day.", "Goodbye."),
        (Daypart::Evening, "Good evening.", "Goodbye."),
        (Daypart::Night, "Good evening.", "Good night."),
    ] {
        cx.daypart = Some(d);
        assert_eq!(said(&cx, Act::Greet, Register::Plain), greet);
        assert_eq!(said(&cx, Act::Farewell, Register::Plain), bye);
        assert_eq!(said(&cx, Act::Greet, Register::Curt), "Hi.");
        for reg in [Register::Plain, Register::Warm, Register::Curt, Register::Polite] {
            for act in [Act::Greet, Act::Farewell] {
                let text = said(&cx, act, reg);
                let a = Engine.analyze(&text, &LanguageContext::everything());
                let r = a.readings.first().unwrap_or_else(|| panic!("{text:?}: no reading"));
                assert_eq!((r.utt.act, r.utt.content.is_none()), (act, true), "{text:?}");
            }
        }
    }
    cx.daypart = Some(Daypart::Morning);
    let mut p = plan(Act::Greet, None);
    p.register = Register::Warm;
    cx.addressee_name = Some("Ada".into());
    assert_eq!(Engine.realize(&p, &cx).text, "Good morning, Ada!");
}

#[test]
fn the_road_status_is_asked_and_answered() {
    let cx = LanguageContext::everything();
    let q = k(C::Build).pa(Arg::Asked).th(the(C::Road));
    let ask = plan(Act::AskWh(Wh::What), Some(q.clone()));
    assert_eq!(say(&ask), "How goes the road?");
    for text in ["How goes the road?", "Is the road finished?", "What about the road?", "How is the road going?"] {
        let a = Engine.analyze(text, &cx);
        let r = a.readings.first().unwrap_or_else(|| panic!("{text}: no reading"));
        assert!(r.confidence >= 50 && a.missing.is_empty() && a.unknown.is_empty(), "{text}");
        assert_eq!(r.utt.act, Act::AskWh(Wh::What), "{text}");
        assert_eq!(r.utt.content, Some(q.clone()), "{text}");
    }
    let said = |c: Content| say(&plan(Act::Assert, Some(c)));
    assert_eq!(said(q.clone().qt(4).co(6)), "We have laid 4 of 6 tiles.");
    assert_eq!(said(q.clone().qt(6).co(6)), "The road is finished.");
    assert_eq!(said(q.clone().qt(0).co(6)), "We have not started.");
    assert_eq!(said(q.clone().qt(2).co(6).rs(k(C::Have).th(b(C::Axe)))), "Work stopped; nobody has an axe.");
    assert_eq!(said(q.ng()), "I don't know of a road.");
}

#[test]
fn warnings_name_the_danger_and_ask_about_an_unknown_one() {
    let cx = LanguageContext::everything();
    let a = Engine.analyze("Beware of the grunnel.", &cx);
    let r = &a.readings[0].utt;
    assert_eq!(r.act, Act::Warn);
    assert_eq!(r.content.as_ref().map(|c| c.agent.clone()), Some(Arg::Unknown));
    assert!(matches!(repair(&a, &[]), Some(Repair::UnknownWord(_))));
    let a = Engine.analyze("Watch out!", &cx);
    assert_eq!((a.readings[0].utt.act, a.readings[0].utt.content.is_none()), (Act::Warn, true));
}

#[test]
fn a_report_keeps_its_source_and_a_need_stays_a_statement() {
    let cx = LanguageContext::everything();
    let a = Engine.analyze("The smith said the bread is ready.", &cx);
    let r = &a.readings[0];
    assert_eq!(r.certainty, Certainty::Heard);
    let c = r.utt.content.as_ref().unwrap();
    assert!(matches!(c.source, Arg::Thing { concept: Concept::Smith, .. }));
    assert_eq!(c.quality, Some(Quality::Ready));
    let a = Engine.analyze("I need bread.", &cx);
    assert_eq!(a.readings[0].utt.act, Act::Assert);
    assert_eq!(a.readings[0].utt.content.as_ref().map(|c| c.pred), Some(Concept::Need));
}

#[test]
fn will_sell_to_you_is_an_offer_and_yes_will_buy_an_acceptance() {
    let cx = LanguageContext::everything();
    assert_eq!(Engine.analyze("I will sell you bread for four coins.", &cx).readings[0].utt.act, Act::Offer);
    assert_eq!(Engine.analyze("I will bring you bread.", &cx).readings[0].utt.act, Act::Promise);
    assert_eq!(Engine.analyze("Yes, I will buy it.", &cx).readings[0].utt.act, Act::Accept);
}

#[test]
fn quantity_words_are_read_on_the_thing() {
    let cx = LanguageContext::everything();
    for (text, want) in [
        ("I'll take two loaves.", 2),
        ("I'll take 3 loaves.", 3),
        ("I'll take a couple of loaves.", 2),
        ("I'll take a few loaves.", 3),
        ("I'll take another loaf.", 1),
        ("I'll take twelve loaves.", 12),
    ] {
        let a = Engine.analyze(text, &cx);
        assert!(a.unknown.is_empty() && a.missing.is_empty(), "{text}: {a:?}");
        assert!(!a.readings.is_empty(), "{text}: {a:?}");
        let r = &a.readings[0].utt;
        assert_eq!(r.act, Act::Promise, "{text}");
        assert_eq!(r.content.as_ref().and_then(|c| c.qty), Some(want), "{text}");
    }
}

// ---- 1L1 to 1L3 and 2L11: repair, social lines, sentences against choices, casual forms ----

fn first(text: &str) -> Option<Utterance> {
    Engine.analyze(text, &LanguageContext::everything()).readings.into_iter().next().map(|r| r.utt)
}

fn say_text(act: Act, c: Option<Content>) -> String {
    let p = SpeechPlan { utt: Utterance { act, content: c, cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
    Engine.realize(&p, &LanguageContext::everything()).text
}

/// 1L1: no question that asks for a repair repeats a word the line does not contain.
#[test]
fn repair_questions_repeat_only_whole_words_of_the_line() {
    let cx = LanguageContext::everything();
    let mut asked = 0;
    for line in super::b2c1::DEV {
        let a = Engine.analyze(line.text, &cx);
        let Some(r) = repair(&a, &[]) else { continue };
        let q = repair_question(&r, line.text);
        if let Some(w) = q.strip_prefix("What is a ").or_else(|| q.strip_prefix("What is an ")) {
            let w = w.trim_end_matches('?');
            let words: Vec<String> = line.text.split(|c: char| !c.is_alphanumeric() && c != '\'').map(str::to_lowercase).collect();
            assert!(words.iter().any(|x| x == w), "{:?} asks about {w:?}", line.text);
            asked += 1;
        } else {
            let word_of_line = q.strip_prefix("What do you mean, ").and_then(|w| w.strip_suffix('?')).is_some_and(|w| line.text.to_lowercase().contains(w));
            assert!(word_of_line || matches!(q.as_str(), "What do you mean?" | "Which one do you mean?"), "{:?}: {q}", line.text);
        }
    }
    let _ = asked;
    // the old nonsense
    for line in ["what's up", "You look busy.", "Hi! What do you have to eat today, and how much is a loaf of bread? I am very hungry after the road"] {
        let a = Engine.analyze(line, &cx);
        if let Some(r) = repair(&a, &[]) {
            let q = repair_question(&r, line);
            assert!(!q.contains(" up?") && !q.contains("busy") && !q.contains("hungry after"), "{line}: {q}");
        }
    }
    // two unknown words together are never one phrase; a short or adjective-like word is not asked about
    assert_eq!(repair_question(&Repair::UnknownWord((0, 12)), "hungry after"), "What do you mean?");
    assert_eq!(repair_question(&Repair::UnknownWord((0, 2)), "up"), "What do you mean?");
    assert_eq!(repair_question(&Repair::UnknownWord((0, 5)), "busy"), "What do you mean?");
    assert_eq!(repair_question(&Repair::UnknownWord((12, 25)), "Do you have zorbleberries?"), "What is a zorbleberry?");
}

/// 1L2: each social line has a reading, and the realizer words a fitting answer that reads back.
#[test]
fn social_lines_are_read_and_answered() {
    use Act::*;
    for (line, act) in [
        ("Thanks!", Thank),
        ("Thank you very much.", Thank),
        ("I really appreciate it.", Thank),
        ("Sorry.", Apologize),
        ("I'm sorry about that.", Apologize),
        ("Please forgive me.", Apologize),
        ("How are you?", AskWh(Wh::What)),
        ("How are you doing today?", AskWh(Wh::What)),
        ("How's it going?", AskWh(Wh::What)),
        ("hows it going mate", AskWh(Wh::What)),
        ("Hello there, how are you doing today?", AskWh(Wh::What)),
        ("And you?", AskWh(Wh::What)),
        ("Nice to meet you.", Greet),
        ("Pleased to meet you, I'm Tom.", Greet),
        ("Yes.", Accept),
        ("Right.", Accept),
        ("Of course.", Accept),
        ("Really?", AskIf),
        ("Are you sure?", AskIf),
        ("Say that again.", Clarify),
        ("Sorry, I didn't catch that.", Clarify),
        ("Never mind.", Exclaim),
        ("You're welcome.", Exclaim),
        ("No problem.", Exclaim),
    ] {
        let u = first(line).unwrap_or_else(|| panic!("{line}: no reading"));
        assert_eq!(u.act, act, "{line}: {u:?}");
    }
    // a compliment is a statement of quality
    let u = first("This bread is good.").unwrap();
    assert_eq!((u.act, u.content.as_ref().and_then(|c| c.quality)), (Assert, Some(Quality::Good)));
    let u = first("You're right.").unwrap();
    assert_eq!((u.act, u.content.as_ref().and_then(|c| c.quality)), (Assert, Some(Quality::Right)));
    // "I'm fine, thanks." is about oneself, not a thanks
    let u = first("I'm fine, thanks.").unwrap();
    assert_eq!((u.act, u.content.as_ref().and_then(|c| c.quality)), (Assert, Some(Quality::Fine)));
    // the answers: worded, and read back as what they were meant to be
    let welcome = say_text(Exclaim, Some(super::analyze::welcome()));
    assert_eq!(welcome, "You are welcome.");
    assert_eq!(first(&welcome).unwrap().act, Exclaim);
    let fine = say_text(Exclaim, Some(super::analyze::reassurance()));
    assert_eq!(fine, "No harm done.");
    assert_eq!(first(&fine).unwrap().content.map(|c| c.quality), Some(Some(Quality::Fine)));
    // the acknowledgements of a statement, read back as what they were meant to be
    for (c, text) in [(super::analyze::pity(), "I am sorry to hear that."), (super::analyze::gladness(), "I am glad."), (super::analyze::understanding(), "I see.")] {
        let said = say_text(Exclaim, Some(c.clone()));
        assert_eq!(said, text);
        let u = first(&said).unwrap();
        assert_eq!((u.act, u.content), (Exclaim, Some(c)), "{said}");
    }
    for c in [super::analyze::wellbeing(), super::analyze::going()] {
        let q = say_text(AskWh(Wh::What), Some(c.clone()));
        assert!(q == "How are you?" || q == "How is it going?", "{q}");
        // "How is it going?" is read as "How are you?" (class `wellbeing` of data/intents.txt): the older reading
        // of it as a question about "it" went on to the answer "Which one do you mean?"
        let want = if c == super::analyze::going() { super::analyze::wellbeing() } else { c };
        assert_eq!(first(&q).unwrap().content, Some(want));
    }
    assert_eq!(say_text(Greet, Some(super::analyze::meeting())), "Nice to meet you.");
    assert_eq!(first("Nice to meet you.").unwrap().content, Some(super::analyze::meeting()));
    assert_eq!(say_text(AskIf, Some(super::analyze::sure_question())), "Are you sure?");
    // a mood for "how are you"
    let mut mood = Content::new(Concept::Be);
    mood.agent = Arg::Speaker;
    mood.quality = Some(Quality::Well);
    assert_eq!(say_text(Assert, Some(mood)), "I am well.");
    let mut tired = Content::new(Concept::Be);
    tired.agent = Arg::Speaker;
    tired.quality = Some(Quality::Bad);
    assert_eq!(say_text(Assert, Some(tired)), "I am bad.");
}

/// 1L3: a line of several sentences is a sequence; an ambiguous sentence is a choice.
#[test]
fn several_sentences_are_told_from_an_ambiguous_one() {
    let cx = LanguageContext::everything();
    let a = Engine.analyze("Hello! How much is a loaf of bread? Do you have eggs?", &cx);
    let acts: Vec<Act> = a.sentences.iter().map(|r| r.utt.act).collect();
    assert_eq!(acts, vec![Act::Greet, Act::AskWh(Wh::HowMuch), Act::AskIf]);
    assert!(a.alternatives.is_empty());
    // `readings` keeps its meaning: best first, the social sentence after the substantive ones
    assert_eq!(a.readings[0].utt.act, Act::AskWh(Wh::HowMuch));
    assert_eq!(a.readings.len(), 3);

    let a = Engine.analyze("Could you pass the salt?", &cx);
    assert_eq!(a.sentences.len(), 1);
    assert_eq!(a.alternatives.len(), 1);
    assert_eq!(a.sentences[0].utt.act, Act::Request);
    assert_eq!(a.alternatives[0].utt.act, Act::AskIf);
    assert_eq!(a.readings.len(), 2, "the choice is also in readings, as before");

    // the composer joins up to three plans in order
    let plan = |act, c| SpeechPlan { utt: Utterance { act, content: c, cue: None }, certainty: Certainty::Sure, register: Register::Plain, emoji: false };
    let mut price = Content::new(Concept::Cost);
    price.thing = a_thing(Concept::Bread);
    price.coins = Some(2);
    let plans = [plan(Act::Greet, None), plan(Act::Assert, Some(price)), plan(Act::Thank, None), plan(Act::Farewell, None)];
    let r = Engine.realize_many(&plans, &cx, Variation::default());
    assert_eq!(r.text, "Hello. The bread costs 2 coins. Thank you.");
    assert_eq!(Engine.realize_many(&plans[..1], &cx, Variation::default()).text, Engine.realize(&plans[0], &cx).text);
    assert_eq!(Engine.realize_many(&[], &cx, Variation::default()).text, "");
}

fn a_thing(c: Concept) -> Arg {
    Arg::Thing { concept: c, det: Det::The, referent: None }
}

/// 2L11: casual spellings read as the full forms.
#[test]
fn casual_forms_read_as_their_full_forms() {
    let same = |casual: &str, full: &str| {
        let (c, f) = (first(casual), first(full));
        assert!(f.is_some(), "{full}: no reading");
        assert_eq!(c, f, "{casual:?} against {full:?}");
    };
    same("i dont have bread", "I don't have bread.");
    same("whats your name", "What's your name?");
    same("hows the road going", "How is the road going?");
    same("i cant sell it", "I can't sell it.");
    same("im hungry", "I am hungry.");
    same("i wanna buy bread", "I want to buy bread.");
    same("im gonna sell bread tomorrow", "I am going to sell bread tomorrow.");
    same("do you have bread", "Do you have bread?");
    same("where is the inn", "Where is the inn?");
    same("how much is bread", "How much is bread?");
    // "'s" is "is", "has" or a possessive by what follows
    same("The baker's here.", "The baker is here.");
    let words = |t: &str| super::token::tokenize(t).into_iter().map(|k| k.t).collect::<Vec<_>>().join(" ");
    assert_eq!(words("She's been to the inn."), "she has been to the inn .");
    assert_eq!(words("It's good."), "it is good .");
    assert_eq!(words("Ada's axe"), "ada 's axe");
    assert_eq!(words("I'd been there"), "i had been there");
    assert_eq!(words("I'd like it"), "i would like it");
    let u = first("Ada's axe is here.").unwrap();
    assert_eq!(u.content.as_ref().map(|c| c.owner.clone()), Some(Arg::Name("Ada".into())));
    // names and "I" in lower case
    assert!(first("my name is pawel").is_some());
}

#[test]
fn a_known_compound_is_not_split() {
    // "notice board" is one unit of the lexicon (5L3c): no word is known by class alone, and the board is
    // the notice board, where "board" alone stays a plank.
    let a = Engine.analyze("What is on the notice board?", &LanguageContext::everything());
    assert!(a.class_only.is_empty(), "{a:?}");
    let c = a.readings[0].utt.content.as_ref().unwrap();
    assert_eq!(c.quality, None);
    assert!(matches!(c.place, Arg::Thing { concept: Concept::NoticeBoard, .. }), "{c:?}");
    let p = Engine.analyze("Where is the board?", &LanguageContext::everything());
    assert!(format!("{:?}", p.readings[0].utt.content).contains("Plank"), "{p:?}");
    // a word known only by class is marked
    let b = Engine.analyze("I linger.", &LanguageContext::everything());
    assert_eq!(b.class_only.len(), 1);
}

#[test]
fn where_is_your_axe_is_said_and_read() {
    use Act::*;
    let mut k = Content::new(Concept::Be);
    k.agent = Arg::Thing { concept: Concept::Axe, det: Det::Your, referent: None };
    k.owner = Arg::Addressee;
    k.place = Arg::Asked;
    let said = say_text(AskWh(Wh::Where), Some(k.clone()));
    assert_eq!(said, "Where is your axe?");
    let u = first(&said).unwrap();
    assert_eq!((u.act, u.content), (AskWh(Wh::Where), Some(k)));
}

// ---- stock gaps: a line that says a stock is out is read as the negated Have it means (read.rs, `stock_line`) ----

/// The line reads as the model line does: the same act and the same content.
fn reads_as(line: &str, model: &str) {
    let want = best(model).map(|r| r.utt);
    assert!(want.is_some(), "{model:?} has no reading");
    assert_eq!(best(line).map(|r| r.utt), want, "{line:?} reads as {model:?}");
}

#[test]
fn existential_no_reads_as_we_have_no() {
    // The plain reader already gives some of these lines a reading of its own (`Be`, negated); the typed line goes through
    // `stock_line` in the town's reader, so the line that says it in full is what is pinned here.
    for line in ["There is no bread.", "There's no bread.", "There isn't any bread.", "There are no bread."] {
        assert_eq!(super::read::stock_line(line).as_deref(), Some("We have no bread."), "{line}");
    }
}

#[test]
fn existential_no_with_a_place_reads_as_we_have_no() {
    for line in ["There is no bread in the town.", "There is no bread here.", "There is no bread anywhere."] {
        reads_as(line, "We have no bread.");
    }
}

#[test]
fn out_of_reads_as_a_negated_have() {
    for line in ["We are out of bread.", "We're out of bread.", "We have run out of bread."] {
        reads_as(line, "We have no bread.");
    }
    reads_as("I am out of bread.", "I have no bread.");
}

#[test]
fn the_town_is_out_of_reads_as_the_town_has_no() {
    reads_as("The town is out of bread.", "The town has no bread.");
}

#[test]
fn ran_out_reads_as_a_past_negated_have() {
    // Unverified here: the reading of "We didn't have bread." is what the rewrite leans on (see the report).
    reads_as("We ran out of bread.", "We didn't have bread.");
}

#[test]
fn positive_existential_and_other_lines_are_no_stock_gap() {
    use super::read::stock_line;
    assert_eq!(stock_line("There is a bread."), None);
    assert_eq!(stock_line("There is bread."), None);
    assert_eq!(stock_line("There is no problem with the bridge."), None);
    assert_eq!(stock_line("We have no bread."), None);
    assert_eq!(stock_line("We are out of bread and ale."), None);
    assert_eq!(stock_line("There is no bread in the town."), Some("We have no bread.".to_string()));
}
