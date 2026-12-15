//! The closed lexicon: concepts, their spellings, and the function words.

/// The closed set of concepts the engine can understand and say.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Debug)]
#[repr(u16)]
pub enum Concept {
    // People
    Person,
    Man,
    Woman,
    Child,
    Friend,
    Neighbour,
    Stranger,
    Baker,
    Smith,
    Farmer,
    Builder,
    Guard,
    Trader,
    Mayor,
    Cook,
    // Things
    Name,
    Bread,
    Food,
    Meal,
    Room,
    Bed,
    Axe,
    Saw,
    Hammer,
    Tool,
    Wood,
    Plank,
    Tree,
    Forest,
    Road,
    Notebook,
    Table,
    Bowl,
    Cup,
    Coin,
    Price,
    Work,
    Job,
    Help,
    Town,
    Inn,
    Farm,
    Shop,
    Workshop,
    Home,
    Water,
    Door,
    Stone,
    Rope,
    Field,
    River,
    Bridge,
    Thing,
    Place,
    Key,
    Bag,
    Basket,
    Book,
    Letter,
    Candle,
    Knife,
    Salt,
    Milk,
    Egg,
    Fish,
    Apple,
    Wheat,
    Cart,
    Wall,
    Roof,
    Fire,
    // Time
    Day,
    Tomorrow,
    Today,
    Yesterday,
    Morning,
    Night,
    Evening,
    Week,
    // Verbs
    Be,
    Have,
    Want,
    Need,
    Know,
    Tell,
    Give,
    Take,
    Bring,
    Borrow,
    Lend,
    Buy,
    Sell,
    Pay,
    Cost,
    Build,
    Cut,
    Make,
    Go,
    Come,
    Live,
    Do,
    Own,
    Find,
    Look,
    Eat,
    Sleep,
    /// The verb "to work".
    WorkV,
    Promise,
    See,
    Say,
    Ask,
    /// The verb "to help".
    HelpV,
    Stay,
    Meet,
    Open,
}

use Concept::*;

impl Concept {
    /// Every concept, in order of the enum.
    pub const ALL: [Concept; 115] = [
        Person, Man, Woman, Child, Friend, Neighbour, Stranger, Baker, Smith, Farmer, Builder, Guard, Trader, Mayor,
        Cook, Name, Bread, Food, Meal, Room, Bed, Axe, Saw, Hammer, Tool, Wood, Plank, Tree, Forest, Road, Notebook,
        Table, Bowl, Cup, Coin, Price, Work, Job, Help, Town, Inn, Farm, Shop, Workshop, Home, Water, Door, Stone,
        Rope, Field, River, Bridge, Thing, Place, Key, Bag, Basket, Book, Letter, Candle, Knife, Salt, Milk, Egg,
        Fish, Apple, Wheat, Cart, Wall, Roof, Fire, Day, Tomorrow, Today, Yesterday, Morning, Night, Evening, Week,
        Be, Have, Want, Need, Know, Tell, Give, Take, Bring, Borrow, Lend, Buy, Sell, Pay, Cost, Build, Cut, Make,
        Go, Come, Live, Do, Own, Find, Look, Eat, Sleep, WorkV, Promise, See, Say, Ask, HelpV, Stay, Meet, Open,
    ];

    /// True for the verbs.
    pub fn is_verb(self) -> bool {
        (self as u16) >= (Be as u16)
    }

    /// The concept of this number in `ALL`.
    pub fn from_index(i: usize) -> Option<Concept> {
        Concept::ALL.get(i).copied()
    }
}

/// Which form of a verb a word is.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Form {
    Base,
    Third,
    Past,
    Ing,
}

/// One lexicon entry. Nouns: `w` is singular and plural. Verbs: base, third
/// person, past, participle, "-ing".
pub struct Lex {
    pub c: Concept,
    pub verb: bool,
    pub w: [&'static str; 5],
    pub alt: &'static [&'static str],
    pub alt_pl: &'static [&'static str],
    pub gen: Option<Concept>,
    pub mass: bool,
    pub person: bool,
}

const fn noun(c: Concept, s: &'static str, p: &'static str, gen: Concept) -> Lex {
    Lex { c, verb: false, w: [s, p, "", "", ""], alt: &[], alt_pl: &[], gen: Some(gen), mass: false, person: false }
}

const fn mass(c: Concept, s: &'static str, gen: Concept) -> Lex {
    Lex { c, verb: false, w: [s, s, "", "", ""], alt: &[], alt_pl: &[], gen: Some(gen), mass: true, person: false }
}

const fn human(c: Concept, s: &'static str, p: &'static str) -> Lex {
    Lex { c, verb: false, w: [s, p, "", "", ""], alt: &[], alt_pl: &[], gen: Some(Person), mass: false, person: true }
}

const fn verb(c: Concept, w: [&'static str; 5], gen: Option<Concept>) -> Lex {
    Lex { c, verb: true, w, alt: &[], alt_pl: &[], gen, mass: false, person: false }
}

impl Lex {
    const fn alt(mut self, a: &'static [&'static str]) -> Lex {
        self.alt = a;
        self
    }
    const fn alt_pl(mut self, a: &'static [&'static str]) -> Lex {
        self.alt_pl = a;
        self
    }
    const fn root(mut self) -> Lex {
        self.gen = None;
        self
    }
}

/// The table. The first spelling of each form is the one that is said.
pub const LEX: &[Lex] = &[
    human(Person, "person", "people").alt_pl(&["persons"]).root(),
    human(Man, "man", "men"),
    human(Woman, "woman", "women"),
    human(Child, "child", "children").alt(&["kid"]).alt_pl(&["kids"]),
    human(Friend, "friend", "friends"),
    human(Neighbour, "neighbour", "neighbours").alt(&["neighbor"]).alt_pl(&["neighbors"]),
    human(Stranger, "stranger", "strangers"),
    human(Baker, "baker", "bakers"),
    human(Smith, "smith", "smiths"),
    human(Farmer, "farmer", "farmers"),
    human(Builder, "builder", "builders"),
    human(Guard, "guard", "guards"),
    human(Trader, "trader", "traders").alt(&["merchant"]).alt_pl(&["merchants"]),
    human(Mayor, "mayor", "mayors"),
    human(Cook, "cook", "cooks"),
    noun(Name, "name", "names", Thing),
    mass(Bread, "bread", Food).alt(&["loaf"]).alt_pl(&["loaves"]),
    mass(Food, "food", Thing),
    noun(Meal, "meal", "meals", Food),
    noun(Room, "room", "rooms", Place),
    noun(Bed, "bed", "beds", Thing),
    noun(Axe, "axe", "axes", Tool),
    noun(Saw, "saw", "saws", Tool),
    noun(Hammer, "hammer", "hammers", Tool),
    noun(Tool, "tool", "tools", Thing),
    mass(Wood, "wood", Thing).alt(&["timber"]),
    noun(Plank, "plank", "planks", Wood).alt(&["board"]).alt_pl(&["boards"]),
    noun(Tree, "tree", "trees", Thing),
    noun(Forest, "forest", "forests", Place).alt(&["woods"]),
    noun(Road, "road", "roads", Place).alt(&["path"]).alt_pl(&["paths"]),
    noun(Notebook, "notebook", "notebooks", Book),
    noun(Table, "table", "tables", Thing),
    noun(Bowl, "bowl", "bowls", Thing),
    noun(Cup, "cup", "cups", Thing),
    noun(Coin, "coin", "coins", Thing),
    noun(Price, "price", "prices", Thing),
    mass(Work, "work", Thing),
    noun(Job, "job", "jobs", Work),
    mass(Help, "help", Thing),
    noun(Town, "town", "towns", Place).alt(&["village"]).alt_pl(&["villages"]),
    noun(Inn, "inn", "inns", Place).alt(&["tavern"]).alt_pl(&["taverns"]),
    noun(Farm, "farm", "farms", Place),
    noun(Shop, "shop", "shops", Place).alt(&["store"]).alt_pl(&["stores"]),
    noun(Workshop, "workshop", "workshops", Place),
    noun(Home, "home", "homes", Place).alt(&["house"]).alt_pl(&["houses"]),
    mass(Water, "water", Thing),
    noun(Door, "door", "doors", Thing),
    noun(Stone, "stone", "stones", Thing),
    noun(Rope, "rope", "ropes", Thing),
    noun(Field, "field", "fields", Place),
    noun(River, "river", "rivers", Place),
    noun(Bridge, "bridge", "bridges", Place),
    noun(Thing, "thing", "things", Thing).root(),
    noun(Place, "place", "places", Thing),
    noun(Key, "key", "keys", Thing),
    noun(Bag, "bag", "bags", Thing),
    noun(Basket, "basket", "baskets", Thing),
    noun(Book, "book", "books", Thing),
    noun(Letter, "letter", "letters", Thing),
    noun(Candle, "candle", "candles", Thing),
    noun(Knife, "knife", "knives", Tool),
    mass(Salt, "salt", Food),
    mass(Milk, "milk", Food),
    noun(Egg, "egg", "eggs", Food),
    noun(Fish, "fish", "fish", Food),
    noun(Apple, "apple", "apples", Food),
    // "flour" has no item of its own yet: the bread grain is the wheat, so the word resolves to it.
    mass(Wheat, "wheat", Food).alt(&["flour"]),
    noun(Cart, "cart", "carts", Thing),
    noun(Wall, "wall", "walls", Thing),
    noun(Roof, "roof", "roofs", Thing),
    noun(Fire, "fire", "fires", Thing),
    noun(Day, "day", "days", Thing).root(),
    mass(Tomorrow, "tomorrow", Day).root(),
    mass(Today, "today", Day).root(),
    mass(Yesterday, "yesterday", Day).root(),
    noun(Morning, "morning", "mornings", Day).root(),
    noun(Night, "night", "nights", Day).root(),
    noun(Evening, "evening", "evenings", Day).root(),
    noun(Week, "week", "weeks", Day).root(),
    verb(Be, ["be", "is", "was", "been", "being"], None).alt(&["am", "are", "were"]),
    verb(Have, ["have", "has", "had", "had", "having"], None),
    verb(Want, ["want", "wants", "wanted", "wanted", "wanting"], None),
    verb(Need, ["need", "needs", "needed", "needed", "needing"], Some(Want)),
    verb(Know, ["know", "knows", "knew", "known", "knowing"], None),
    verb(Tell, ["tell", "tells", "told", "told", "telling"], Some(Say)),
    verb(Give, ["give", "gives", "gave", "given", "giving"], None),
    verb(Take, ["take", "takes", "took", "taken", "taking"], None).alt(&["get", "gets", "got", "gotten"]),
    verb(Bring, ["bring", "brings", "brought", "brought", "bringing"], Some(Give)).alt(&["fetch"]),
    verb(Borrow, ["borrow", "borrows", "borrowed", "borrowed", "borrowing"], Some(Take)),
    verb(Lend, ["lend", "lends", "lent", "lent", "lending"], Some(Give)),
    verb(Buy, ["buy", "buys", "bought", "bought", "buying"], Some(Take)),
    verb(Sell, ["sell", "sells", "sold", "sold", "selling"], Some(Give)),
    verb(Pay, ["pay", "pays", "paid", "paid", "paying"], Some(Give)),
    verb(Cost, ["cost", "costs", "cost", "cost", "costing"], None),
    verb(Build, ["build", "builds", "built", "built", "building"], Some(Make)),
    verb(Cut, ["cut", "cuts", "cut", "cut", "cutting"], Some(Do)).alt(&["chop", "chops", "chopped"]),
    verb(Make, ["make", "makes", "made", "made", "making"], Some(Do)),
    verb(Go, ["go", "goes", "went", "gone", "going"], Some(Come)),
    verb(Come, ["come", "comes", "came", "come", "coming"], None),
    verb(Live, ["live", "lives", "lived", "lived", "living"], Some(Be)),
    verb(Do, ["do", "does", "did", "done", "doing"], None),
    verb(Own, ["own", "owns", "owned", "owned", "owning"], Some(Have)),
    verb(Find, ["find", "finds", "found", "found", "finding"], Some(Look)),
    verb(Look, ["look", "looks", "looked", "looked", "looking"], Some(Do)),
    verb(Eat, ["eat", "eats", "ate", "eaten", "eating"], Some(Do)),
    verb(Sleep, ["sleep", "sleeps", "slept", "slept", "sleeping"], Some(Do)),
    verb(WorkV, ["work", "works", "worked", "worked", "working"], Some(Do)),
    verb(Promise, ["promise", "promises", "promised", "promised", "promising"], Some(Say)),
    verb(See, ["see", "sees", "saw", "seen", "seeing"], Some(Look)),
    verb(Say, ["say", "says", "said", "said", "saying"], None),
    verb(Ask, ["ask", "asks", "asked", "asked", "asking"], Some(Say)),
    verb(HelpV, ["help", "helps", "helped", "helped", "helping"], Some(Do)),
    verb(Stay, ["stay", "stays", "stayed", "stayed", "staying"], Some(Be)),
    verb(Meet, ["meet", "meets", "met", "met", "meeting"], Some(See)),
    verb(Open, ["open", "opens", "opened", "opened", "opening"], Some(Do)),
];

/// The entry of a concept.
pub fn entry(c: Concept) -> &'static Lex {
    LEX.iter().find(|l| l.c == c).expect("every concept has an entry")
}

/// True for the nouns that name people.
pub fn is_person(c: Concept) -> bool {
    !c.is_verb() && entry(c).person
}

/// The next more general concept, if any.
pub fn general(c: Concept) -> Option<Concept> {
    entry(c).gen
}

/// A noun spelling: singular or plural.
pub fn noun_word(c: Concept, plural: bool) -> &'static str {
    let e = entry(c);
    e.w[usize::from(plural)]
}

/// A verb spelling.
pub fn verb_word(c: Concept, f: Form) -> &'static str {
    let e = entry(c);
    match f {
        Form::Base => e.w[0],
        Form::Third => e.w[1],
        Form::Past => e.w[2],
        Form::Ing => e.w[4],
    }
}

/// What the lexicon says of a spelling.
#[derive(Clone, Copy, Default, Debug)]
pub struct Hit {
    pub noun: Option<(Concept, bool)>,
    pub verb: Option<(Concept, Form)>,
}

/// Looks a lower-case word up.
pub fn lookup(word: &str) -> Hit {
    let mut hit = Hit::default();
    for e in LEX {
        if e.verb {
            if hit.verb.is_none() {
                let forms = [(0, Form::Base), (1, Form::Third), (2, Form::Past), (3, Form::Past), (4, Form::Ing)];
                if let Some((_, f)) = forms.iter().find(|(i, _)| e.w[*i] == word) {
                    hit.verb = Some((e.c, *f));
                } else if e.alt.contains(&word) {
                    let f = if matches!(word, "got" | "gotten" | "chopped") {
                        Form::Past
                    } else if matches!(word, "gets" | "chops") {
                        Form::Third
                    } else {
                        Form::Base
                    };
                    hit.verb = Some((e.c, f));
                }
            }
        } else if hit.noun.is_none() {
            if e.w[0] == word || e.alt.contains(&word) {
                hit.noun = Some((e.c, false));
            } else if e.w[1] == word || e.alt_pl.contains(&word) {
                hit.noun = Some((e.c, true));
            }
        }
    }
    hit
}

/// Words that are always understood and always available: they carry no
/// concept of the lexicon.
pub fn is_function(t: &str) -> bool {
    FUNCTION.contains(&t) || number_word(t).is_some()
}

const FUNCTION: &[&str] = &[
    // determiners and pronouns
    "a", "an", "the", "this", "that", "these", "those", "my", "your", "his", "her", "their", "our", "its", "some",
    "any", "i", "me", "you", "he", "him", "she", "it", "they", "them", "we", "us", "someone", "somebody",
    "something", "anyone", "anything", "there", "here", "'s",
    // prepositions
    "at", "in", "on", "near", "to", "for", "from", "through", "until", "till", "by", "with", "of", "about", "under",
    "over", "into", "behind", "beside", "across", "around",
    // auxiliaries and negation
    "do", "does", "did", "can", "could", "may", "might", "must", "should", "would", "will", "shall", "am", "is",
    "are", "was", "were", "be", "been", "being", "not", "never", "cannot",
    // wh words
    "who", "what", "whose", "where", "when", "why", "how", "which", "much", "many",
    // conjunctions
    "and", "or", "but", "if", "then", "because", "while", "although", "unless", "than", "so",
    // discourse
    "yes", "yeah", "no", "nope", "ok", "okay", "sure", "please", "hello", "hi", "hey", "bye", "goodbye", "farewell",
    "finished", "complete", "completed", "ready",
    "thanks", "thank", "sorry", "pardon", "excuse", "oh", "wow", "ah", "well", "maybe", "perhaps", "now", "later",
    "soon", "tonight", "very", "really", "just", "also", "too", "again", "of", "course", "certainly", "agreed",
    "deal", "gladly", "alright", "all", "right", "good", "afternoon", "greetings", "welcome", "huh", "mean",
    "expensive", "pricey", "steep", "dear",
    "understand", "think", "believe", "heard", "guess", "idea", "probably", "possibly", "let", "us", "piece",
    "pieces", "measure", "measures", "care", "so", "more", "one", "else", "other", "afraid", "glad", "everyone", "everybody",
    "still", "even", "only", "refuse", "enough", "like", "would", "indeed", "just", "fine", "away", "back",
    "bad", "dangerous", "broken", "safe", "careful", "beware", "watch", "out",
];

/// A number spelt as a word, 0 to 100 and the tens: "seven", "forty", "twenty-five".
pub fn number_word(t: &str) -> Option<u32> {
    const ONES: [&str; 20] = [
        "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
        "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
    ];
    const TENS: [&str; 8] = ["twenty", "thirty", "forty", "fifty", "sixty", "seventy", "eighty", "ninety"];
    if let Some(i) = ONES.iter().position(|w| *w == t) {
        return Some(i as u32);
    }
    if t == "hundred" {
        return Some(100);
    }
    if let Some(i) = TENS.iter().position(|w| *w == t) {
        return Some(20 + 10 * i as u32);
    }
    let (a, b) = t.split_once('-')?;
    let ten = TENS.iter().position(|w| *w == a)?;
    let one = ONES.iter().position(|w| *w == b).filter(|o| (1..10).contains(o))?;
    Some(20 + 10 * ten as u32 + one as u32)
}

/// A number said in words when small, in digits otherwise.
pub fn say_number(n: u32) -> String {
    const WORDS: [&str; 13] =
        ["zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve"];
    match WORDS.get(n as usize) {
        Some(w) => (*w).to_string(),
        None => n.to_string(),
    }
}
