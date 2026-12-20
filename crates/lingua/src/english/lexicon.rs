//! The closed lexicon: the spellings of the concepts of [`crate::concepts`], and the function words.

use super::Quality;
use crate::concepts::Concept::{self, *};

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
    human(Friend, "friend", "friends").alt(&["mate"]),
    human(Neighbour, "neighbour", "neighbours").alt(&["neighbor"]).alt_pl(&["neighbors"]),
    human(Stranger, "stranger", "strangers").alt(&["traveller"]),
    human(Baker, "baker", "bakers"),
    human(Smith, "smith", "smiths"),
    human(Farmer, "farmer", "farmers"),
    human(Builder, "builder", "builders").alt(&["carpenter"]).alt_pl(&["carpenters"]),
    human(Guard, "guard", "guards").alt(&["warden"]).alt_pl(&["wardens"]),
    human(Trader, "trader", "traders").alt(&["merchant", "stallkeeper"]).alt_pl(&["merchants", "stallkeepers"]),
    human(Mayor, "mayor", "mayors"),
    human(Cook, "cook", "cooks"),
    noun(Name, "name", "names", Thing),
    mass(Bread, "bread", Food).alt(&["loaf"]).alt_pl(&["loaves"]),
    mass(Food, "food", Thing),
    noun(Meal, "meal", "meals", Food).alt(&["stew"]).alt_pl(&["stews"]),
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
    noun(Road, "road", "roads", Place).alt(&["path", "way"]).alt_pl(&["paths"]),
    noun(Notebook, "notebook", "notebooks", Book),
    noun(Table, "table", "tables", Thing),
    noun(Bowl, "bowl", "bowls", Thing),
    noun(Cup, "cup", "cups", Thing),
    noun(Coin, "coin", "coins", Thing).alt(&["money"]),
    noun(Price, "price", "prices", Thing),
    mass(Work, "work", Thing),
    noun(Job, "job", "jobs", Work),
    // "a hand" (as in "needs a hand") is the sense of help. "favour" is not a sense here: as help it is
    // answered with a refusal ("No thanks."), where it is asked about now (pin_said).
    mass(Help, "help", Thing).alt(&["hand"]),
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
    // Keep the crop, the milled ingredient, and the general crop matter as separate mass nouns.
    mass(Wheat, "wheat", Food),
    mass(Flour, "flour", Food),
    noun(Cart, "cart", "carts", Thing),
    noun(Wall, "wall", "walls", Thing),
    noun(Roof, "roof", "roofs", Thing),
    noun(Fire, "fire", "fires", Thing),
    noun(Day, "day", "days", Thing).root(),
    mass(Tomorrow, "tomorrow", Day).root(),
    mass(Today, "today", Day).root(),
    mass(Yesterday, "yesterday", Day).root(),
    noun(Morning, "morning", "mornings", Day).root().alt(&["dawn"]),
    noun(Night, "night", "nights", Day).root(),
    noun(Evening, "evening", "evenings", Day).root(),
    noun(Week, "week", "weeks", Day).root(),
    verb(Be, ["be", "is", "was", "been", "being"], None).alt(&["am", "are", "were", "feel", "feels", "felt", "feeling"]),
    verb(Have, ["have", "has", "had", "had", "having"], None).alt(&["keep", "keeps", "kept", "keeping"]),
    verb(Want, ["want", "wants", "wanted", "wanted", "wanting"], None),
    verb(Need, ["need", "needs", "needed", "needed", "needing"], Some(Want)),
    verb(Know, ["know", "knows", "knew", "known", "knowing"], None),
    verb(Tell, ["tell", "tells", "told", "told", "telling"], Some(Say)).alt(&["show", "shows", "showed", "shown", "showing"]),
    verb(Give, ["give", "gives", "gave", "given", "giving"], None).alt(&["spare", "spares", "spared", "sparing"]),
    verb(Take, ["take", "takes", "took", "taken", "taking"], None).alt(&["get", "gets", "got", "gotten"]),
    verb(Bring, ["bring", "brings", "brought", "brought", "bringing"], Some(Give)).alt(&["fetch", "carry", "carries", "carried", "carrying"]),
    verb(Borrow, ["borrow", "borrows", "borrowed", "borrowed", "borrowing"], Some(Take)),
    verb(Lend, ["lend", "lends", "lent", "lent", "lending"], Some(Give)),
    verb(Buy, ["buy", "buys", "bought", "bought", "buying"], Some(Take)),
    verb(Sell, ["sell", "sells", "sold", "sold", "selling"], Some(Give)).alt(&["serve", "serves", "served", "serving"]),
    verb(Pay, ["pay", "pays", "paid", "paid", "paying"], Some(Give)).alt(&["spend", "spends", "spent", "spending"]),
    verb(Cost, ["cost", "costs", "cost", "cost", "costing"], None),
    verb(Build, ["build", "builds", "built", "built", "building"], Some(Make)),
    verb(Cut, ["cut", "cuts", "cut", "cut", "cutting"], Some(Do)).alt(&["chop", "chops", "chopped"]),
    verb(Make, ["make", "makes", "made", "made", "making"], Some(Do)),
    verb(Go, ["go", "goes", "went", "gone", "going"], Some(Come)).alt(&["walk", "walks", "walked", "walking", "travel", "travels", "travelled", "travelling", "lead", "leads", "led"]),
    verb(Come, ["come", "comes", "came", "come", "coming"], None),
    verb(Live, ["live", "lives", "lived", "lived", "living"], Some(Be)).alt(&["settle"]),
    verb(Do, ["do", "does", "did", "done", "doing"], None),
    verb(Own, ["own", "owns", "owned", "owned", "owning"], Some(Have)),
    verb(Find, ["find", "finds", "found", "found", "finding"], Some(Look)),
    verb(Look, ["look", "looks", "looked", "looked", "looking"], Some(Do)),
    verb(Eat, ["eat", "eats", "ate", "eaten", "eating"], Some(Do)).alt(&["drink", "drinks", "drank", "drunk", "drinking"]),
    verb(Sleep, ["sleep", "sleeps", "slept", "slept", "sleeping"], Some(Do)),
    verb(WorkV, ["work", "works", "worked", "worked", "working"], Some(Do)),
    verb(Promise, ["promise", "promises", "promised", "promised", "promising"], Some(Say)),
    verb(See, ["see", "sees", "saw", "seen", "seeing"], Some(Look)),
    verb(Say, ["say", "says", "said", "said", "saying"], None),
    verb(Ask, ["ask", "asks", "asked", "asked", "asking"], Some(Say)),
    verb(HelpV, ["help", "helps", "helped", "helped", "helping"], Some(Do)),
    verb(Stay, ["stay", "stays", "stayed", "stayed", "staying"], Some(Be)).alt(&["wait", "waits", "waited", "waiting"]),
    verb(Meet, ["meet", "meets", "met", "met", "meeting"], Some(See)),
    verb(Open, ["open", "opens", "opened", "opened", "opening"], Some(Do)),
    // The concepts the reader understands and a villager does not yet say (`Concept::MORE`).
    human(Newcomer, "newcomer", "newcomers"),
    human(Host, "host", "hosts"),
    human(Keeper, "keeper", "keepers").alt(&["shopkeeper"]).alt_pl(&["shopkeepers"]),
    human(Clerk, "clerk", "clerks"),
    human(Acolyte, "acolyte", "acolytes"),
    human(Weaver, "weaver", "weavers"),
    human(Potter, "potter", "potters"),
    human(Tailor, "tailor", "tailors"),
    human(Cooper, "cooper", "coopers"),
    human(Basketmaker, "basketmaker", "basketmakers"),
    noun(Seed, "seed", "seeds", Thing),
    noun(Spade, "spade", "spades", Tool),
    noun(Spear, "spear", "spears", Tool),
    noun(Bow, "bow", "bows", Tool),
    noun(Jerkin, "jerkin", "jerkins", Thing),
    noun(Coat, "coat", "coats", Thing),
    noun(Draught, "draught", "draughts", Food),
    noun(Tonic, "tonic", "tonics", Food),
    mass(Meat, "meat", Food),
    noun(Hide, "hide", "hides", Thing),
    noun(Lamp, "lamp", "lamps", Thing),
    noun(Shelf, "shelf", "shelves", Thing),
    noun(Counter, "counter", "counters", Thing),
    noun(Barrel, "barrel", "barrels", Thing),
    noun(Chest, "chest", "chests", Thing),
    noun(Bench, "bench", "benches", Thing),
    noun(Hearth, "hearth", "hearths", Thing),
    noun(Altar, "altar", "altars", Thing),
    noun(Anvil, "anvil", "anvils", Thing),
    noun(Crate, "crate", "crates", Thing),
    noun(Bush, "bush", "bushes", Thing),
    noun(Flower, "flower", "flowers", Thing),
    noun(Stores, "supply", "supplies", Thing).alt(&["stock"]).alt_pl(&["stocks"]),
    mass(Iron, "iron", Thing),
    mass(Clay, "clay", Thing),
    mass(Cloth, "cloth", Thing),
    mass(Paper, "paper", Thing),
    mass(Grain, "grain", Thing),
    noun(Shrine, "shrine", "shrines", Place),
    noun(Square, "square", "squares", Place),
    noun(Well, "well", "wells", Place),
    noun(Boar, "boar", "boars", Animal),
    noun(Wolf, "wolf", "wolves", Animal),
    noun(Deer, "deer", "deer", Animal),
    noun(Squirrel, "squirrel", "squirrels", Animal),
    mass(Noon, "noon", Day).root(),
    mass(Spring, "spring", Day).root(),
    mass(Summer, "summer", Day).root(),
    mass(Autumn, "autumn", Day).root(),
    mass(Winter, "winter", Day).root(),
    mass(Joy, "joy", Thing),
    mass(Relief, "relief", Thing),
    mass(Hope, "hope", Thing),
    mass(Gratitude, "gratitude", Thing).alt(&["thanks"]),
    mass(Pride, "pride", Thing),
    mass(Fear, "fear", Thing),
    mass(Anxiety, "anxiety", Thing),
    mass(Suspicion, "suspicion", Thing),
    mass(Surprise, "surprise", Thing),
    mass(Sadness, "sadness", Thing),
    mass(Frustration, "frustration", Thing),
    mass(Anger, "anger", Thing),
    mass(Shame, "shame", Thing),
    mass(Guilt, "guilt", Thing),
    mass(Interest, "interest", Thing),
    mass(Boredom, "boredom", Thing),
    mass(Liking, "liking", Thing),
    mass(Trust, "trust", Thing),
    mass(Contempt, "contempt", Thing),
    mass(Safety, "safety", Thing),
    mass(Hunger, "hunger", Thing),
    mass(Belonging, "belonging", Thing),
    mass(Regard, "regard", Thing),
    mass(Curiosity, "curiosity", Thing),
    mass(Rest, "rest", Thing),
    mass(ReadSkill, "reading", Thing),
    mass(SpeakSkill, "speech", Thing),
    mass(CharmSkill, "charm", Thing),
    mass(GuileSkill, "guile", Thing),
    mass(GritSkill, "grit", Thing),
    mass(LoreSkill, "lore", Thing),
    mass(News, "news", Thing),
    noun(Illness, "illness", "illnesses", Thing).alt(&["sickness"]).alt_pl(&["sicknesses"]),
    noun(Mistake, "mistake", "mistakes", Thing),
    mass(Rain, "rain", Thing),
    mass(Weather, "weather", Thing).alt(&["storm"]),
    mass(Trouble, "trouble", Thing).alt(&["problem"]),
    noun(Danger, "danger", "dangers", Thing),
    noun(Shortage, "shortage", "shortages", Thing),
    noun(Season, "season", "seasons", Thing),
    noun(Family, "family", "families", Thing),
    verb(Like, ["like", "likes", "liked", "liked", "liking"], Some(Want)).alt(&["prefer", "prefers", "preferred", "preferring"]),
    noun(Distance, "distance", "distances", Thing),
    noun(Duration, "duration", "durations", Thing).alt(&["while", "minute", "time"]).alt_pl(&["minutes", "times"]),
    // The words of the news and of the talk of the town (5L3c). "notice board" is one entry of two words:
    // the tokenizer joins the words of a line that spell it (`UNITS`), so "board" alone stays a plank.
    verb(Happen, ["happen", "happens", "happened", "happened", "happening"], None),
    verb(Talk, ["talk", "talks", "talked", "talked", "talking"], Some(Say)),
    noun(NoticeBoard, "notice board", "notice boards", Thing),
    verb(Arrive, ["arrive", "arrives", "arrived", "arrived", "arriving"], Some(Come)),
    verb(Remember, ["remember", "remembers", "remembered", "remembered", "remembering"], Some(Know)),
    verb(Lose, ["lose", "loses", "lost", "lost", "losing"], None),
    // The words of the development corpus (5L7).
    human(Brother, "brother", "brothers"),
    mass(Harvest, "harvest", Thing),
    noun(Mill, "mill", "mills", Place),
    noun(Market, "market", "markets", Place),
    verb(Start, ["start", "starts", "started", "started", "starting"], None),
    verb(Leave, ["leave", "leaves", "left", "left", "leaving"], Some(Go)),
    noun(Year, "year", "years", Thing),
    mass(Earlier, "earlier", Thing).root(),
    mass(North, "north", Place),
    noun(Coast, "coast", "coasts", Place),
    human(Helper, "helper", "helpers"),
    verb(Hear, ["hear", "hears", "heard", "heard", "hearing"], Some(See)),
    verb(Use, ["use", "uses", "used", "used", "using"], Some(Do)),
    verb(Wash, ["wash", "washes", "washed", "washed", "washing"], Some(Do)),
    // The verbs of the town's events (4S6).
    verb(Attack, ["attack", "attacks", "attacked", "attacked", "attacking"], Some(Do)),
    verb(Fight, ["fight", "fights", "fought", "fought", "fighting"], Some(Do)),
    verb(Kill, ["kill", "kills", "killed", "killed", "killing"], Some(Do)),
    verb(Quarrel, ["quarrel", "quarrels", "quarrelled", "quarrelled", "quarrelling"], Some(Say)),
    verb(Frighten, ["frighten", "frightens", "frightened", "frightened", "frightening"], Some(Do)),
    verb(Ruin, ["ruin", "ruins", "ruined", "ruined", "ruining"], Some(Do)),
    // A theft is its own word; `Take` is its general view (the legend's `Steal` is a `KindOf: Take`), not its reading.
    verb(Steal, ["steal", "steals", "stole", "stolen", "stealing"], Some(Take)),
    // The kin without a sex (4S4).
    human(Spouse, "spouse", "spouses"),
    human(Parent, "parent", "parents"),
    human(Sibling, "sibling", "siblings"),
    noun(Forge, "forge", "forges", Place),
    noun(Purse, "purse", "purses", Bag),
    // The requests of the notice board, the days of the week and the kind of every beast.
    verb(Post, ["post", "posts", "posted", "posted", "posting"], Some(Do)),
    noun(Notice, "notice", "notices", Thing),
    noun(Reward, "reward", "rewards", Thing),
    noun(Monday, "monday", "mondays", Day).root(),
    noun(Tuesday, "tuesday", "tuesdays", Day).root(),
    noun(Wednesday, "wednesday", "wednesdays", Day).root(),
    noun(Thursday, "thursday", "thursdays", Day).root(),
    noun(Friday, "friday", "fridays", Day).root(),
    noun(Saturday, "saturday", "saturdays", Day).root(),
    noun(Sunday, "sunday", "sundays", Day).root(),
    noun(Animal, "animal", "animals", Thing),
    // The words of the legends and of the canon (docs/lingua.md#contracts-of-reading).
    noun(Dragon, "dragon", "dragons", Animal),
    human(King, "king", "kings"),
    noun(Sea, "sea", "seas", Place),
    noun(Capital, "capital", "capitals", Place),
    noun(Mountains, "mountain", "mountains", Place),
    noun(Legend, "legend", "legends", Thing),
    verb(Exist, ["exist", "exists", "existed", "existed", "existing"], None),
    human(Grandfather, "grandfather", "grandfathers"),
    human(Grandmother, "grandmother", "grandmothers"),
    verb(Refuse, ["refuse", "refuses", "refused", "refused", "refusing"], None),
    mass(East, "east", Place),
    mass(South, "south", Place),
    mass(West, "west", Place),
];

/// The spellings of two words that are read as one unit before any single word: the entries of `LEX`
/// that hold a space, and the times of `TIME_UNITS`. The tokenizer joins them; a test keeps this list the
/// same as the two tables, so the composer, which writes from `LEX`, spells what the reader reads.
pub const UNITS: &[&str] = &["notice board", "notice boards", "these days"];

/// The times that are spelled by more than one word, and the time they are: "these days" is now.
pub const TIME_UNITS: &[(&str, super::Time)] = &[("these days", super::Time::Now)];

/// The time a word or unit spells among those of `TIME_UNITS` and the single words that mean a period
/// up to now ("lately", "recently").
pub fn time_unit(t: &str) -> Option<super::Time> {
    if matches!(t, "lately" | "recently") {
        return Some(super::Time::Now);
    }
    TIME_UNITS.iter().find(|(w, _)| *w == t).map(|(_, k)| k.clone())
}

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

/// The form an alternative spelling of a verb is: the irregular pasts by name, the rest by their ending.
fn alt_form(word: &str) -> Form {
    if matches!(word, "got" | "gotten" | "kept" | "drank" | "drunk" | "spent" | "led" | "shown" | "fought") {
        Form::Past
    } else if word.ends_with("ing") {
        Form::Ing
    } else if word.ends_with("ed") {
        Form::Past
    } else if word.ends_with('s') && !word.ends_with("ss") {
        Form::Third
    } else {
        Form::Base
    }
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
                    hit.verb = Some((e.c, alt_form(word)));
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
    FUNCTION.contains(&t) || number_word(t).is_some() || time_unit(t).is_some()
}

/// The spellings of the qualities added with legend version 2: said after "is" ("the bread is
/// stale") and before a noun ("a stale bread"). A word of the older six qualities ("good",
/// "bad", "fine", "ready", "dangerous", "broken") is read after "is" only and is not here.
pub const QUALITY_WORDS: &[(&str, Quality)] = &[
    ("hot", Quality::Hot),
    ("cold", Quality::Cold),
    ("warm", Quality::Warm),
    ("cool", Quality::Cool),
    ("shut", Quality::Shut),
    ("closed", Quality::Shut),
    ("full", Quality::Full),
    ("empty", Quality::Empty),
    ("ill", Quality::Ill),
    ("sick", Quality::Ill),
    ("tired", Quality::Tired),
    ("exhausted", Quality::Tired),
    ("wet", Quality::Wet),
    ("dry", Quality::Dry),
    ("old", Quality::Old),
    ("new", Quality::New),
    ("young", Quality::Young),
    ("big", Quality::Big),
    ("large", Quality::Big),
    ("small", Quality::Small),
    ("heavy", Quality::Heavy),
    ("light", Quality::Light),
    ("sharp", Quality::Sharp),
    ("blunt", Quality::Blunt),
    ("clean", Quality::Clean),
    ("dirty", Quality::Dirty),
    ("fresh", Quality::Fresh),
    ("stale", Quality::Stale),
    ("quiet", Quality::Quiet),
    ("loud", Quality::Loud),
    ("busy", Quality::Busy),
    ("free", Quality::Free),
    ("kind", Quality::Kind),
    ("cruel", Quality::Cruel),
    ("honest", Quality::Honest),
    ("angry", Quality::Angry),
    ("sad", Quality::Sad),
    ("happy", Quality::Happy),
    ("afraid", Quality::Afraid),
    ("safe", Quality::Safe),
    ("poor", Quality::Poor),
    ("rich", Quality::Rich),
    ("late", Quality::Late),
    ("early", Quality::Early),
    ("far", Quality::Far),
    ("near", Quality::Near),
    ("close", Quality::Near),
    ("nearby", Quality::Near),
    ("nearest", Quality::Nearest),
    ("next", Quality::Near),
    ("hungry", Quality::Hungry),
    ("starving", Quality::Hungry),
    ("long", Quality::Long),
    // The qualities of the corpus (5L7): evaluation, difficulty, height, colour, manner, the feelings felt and a state.
    ("best", Quality::Best),
    ("better", Quality::Better),
    ("interesting", Quality::Interesting),
    ("hard", Quality::Hard),
    ("high", Quality::High),
    ("red", Quality::Red),
    ("cautious", Quality::Cautious),
    ("grateful", Quality::Grateful),
    ("surprised", Quality::Surprised),
    ("rude", Quality::Rude),
    ("lost", Quality::Lost),
    ("hurt", Quality::Hurt),
    ("cloudy", Quality::Cloudy),
    ("foggy", Quality::Foggy),
    ("rainy", Quality::Rainy),
    ("snowy", Quality::Snowy),
    ("pleased", Quality::Happy),
];

/// The quality a word spells, among those of [`QUALITY_WORDS`].
pub fn quality_word(t: &str) -> Option<Quality> {
    QUALITY_WORDS.iter().find(|(w, _)| *w == t).map(|(_, q)| *q)
}

const FUNCTION: &[&str] = &[
    "against", "alongside",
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
    // Grammatical words of the 5L7 corpus: prepositions, conjunctions, quantifiers and adverbs, with no concept.
    "as", "before", "since", "whether", "without", "down", "along", "quite", "such", "each", "ever",
    "hardly", "rather", "seldom", "neither", "nor", "nobody", "anywhere", "goodnight",
    "congratulations", "cheers", "last",
    // Discourse and idiom words of the 5L7 corpus whose idea the world lacks: no concept (apologies, forgiveness, luck,
    // the wish "I wonder", "I gather", "supposing", the idioms "in charge", "under no circumstances", "cut to the chase").
    "after", "already", "always", "every", "lot", "used", "little", "mind", "apologies", "appreciate", "forgive", "bless",
    "luck", "travels", "repeat", "catch", "interrupt", "seems", "supposing", "circumstances", "chase",
    "wonder", "gather", "afford", "agree", "meant", "thought", "thinking", "began",
];

const ONES: [&str; 20] = [
    "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine", "ten", "eleven", "twelve",
    "thirteen", "fourteen", "fifteen", "sixteen", "seventeen", "eighteen", "nineteen",
];

/// A number spelt as a word, 0 to 100 and the tens: "seven", "forty", "twenty-five".
pub fn number_word(t: &str) -> Option<u32> {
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
    if n <= 12 { ONES[n as usize].to_string() } else { n.to_string() }
}

#[cfg(test)]
mod item_term_tests {
    use super::{entry, lookup, noun_word};
    use crate::concepts::Concept;

    #[test]
    fn wheat_flour_and_grain_are_separate_mass_nouns() {
        for (word, concept) in [
            ("wheat", Concept::Wheat),
            ("flour", Concept::Flour),
            ("grain", Concept::Grain),
        ] {
            assert_eq!(lookup(word).noun, Some((concept, false)), "{word}");
            assert!(entry(concept).mass, "{word} is a mass noun");
            assert_eq!(noun_word(concept, false), word);
            assert_eq!(noun_word(concept, true), word);
            assert_eq!(lookup(&format!("{word}s")).noun, None, "no plural form for {word}");
        }
        assert_ne!(lookup("wheat").noun, lookup("flour").noun);
        assert_ne!(lookup("wheat").noun, lookup("grain").noun);
        assert_ne!(lookup("flour").noun, lookup("grain").noun);
    }
}
