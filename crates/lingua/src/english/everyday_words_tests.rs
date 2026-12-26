//! The everyday words of `lexicon/words-4.ron`, by class, and what a listener asks about of a clause it does not follow.

use super::morph::{analyse, Cat};
use super::read::analyze;
use crate::speech_plan::LanguageContext;

const CLASSES: &[(Cat, &str)] = &[
    // colours
    (Cat::Noun, "purple brown pink violet shade"),
    // times of day
    (Cat::Noun, "midday midnight sunrise sunset dusk daybreak nightfall daytime lunchtime suppertime bedtime weekday weekend  \
        fortnight"),
    // kitchen
    (Cat::Noun, "bean pea tray kettle pan ladle jug mug dish fork whisk apron cupboard pantry larder cauldron churn cork jar  \
        tub basin yeast dough crumb crust porridge broth gravy cream vinegar mustard pepper syrup jam dumpling pasty  \
        pudding sausage bacon ham onion leek turnip carrot cabbage parsnip garlic parsley thyme sage mint nut plum  \
        pear cherry berry oat barley rye malt cider"),
    // farm
    (Cat::Noun, "coop pen hayloft paddock pasture meadow furrow plough harrow scythe sickle pitchfork rake hoe trough bucket  \
        pail wagon harness bridle saddle rein straw fodder manure compost seedling sapling stubble orchard hedge ditch  \
        rooster chick duck drake lamb fleece horn tail feather beak"),
    // trade and craft
    (Cat::Noun, "fabric linen wool cotton silk thread needle loom spindle dye leather chisel mallet plane clamp peg hinge latch  \
        bolt chain twine cord coil shavings sawdust shingle thatch brick slate tar varnish horseshoe joinery smithing  \
        weaving baking brewing tanning carpentry sale bargain receipt parcel bundle"),
    // house
    (Cat::Noun, "carpet rug curtain shutter sill doorstep threshold porch attic cellar loft stair ladder banister chimney flue  \
        grate poker broom mop duster rag soap sponge bucket wick tallow lantern mirror comb brush cradle cot mattress  \
        blanket quilt sheet stool cabinet drawer trunk latch"),
    // feelings and character
    (Cat::Noun, "grumpiness patience temper sorrow grief delight dread fright envy jealousy pity mercy courage despair worry  \
        loneliness kindness honesty greed cunning sense cause mood spite malice"),
    // weather and land
    (Cat::Noun, "drizzle downpour sleet hail thaw frost gale breeze gust thunder lightning puddle mud slush brook creek pond  \
        ford bank ridge slope hollow nettle moss fern reed willow oak elm birch beech"),
    // people and body
    (Cat::Noun, "carcass neighbourhood lodger apprentice widow widower orphan midwife herbalist elbow ankle wrist heel shin  \
        thumb knuckle palm cheek chin brow eyelid rib hip blister bruise scratch splinter cough sneeze fever chill  \
        ache rash"),
    // colours
    (Cat::Adj, "purple pink violet silvery ruddy"),
    // character
    (Cat::Adj, "grumpy gloomy sullen moody cross surly gruff meek crafty witty sensible impatient reckless kindly spiteful  \
        fickle nosy chatty lively idle diligent thrifty wasteful"),
    // feelings
    (Cat::Adj, "content fretful restless weary drowsy peckish homesick hopeful wretched cheerless"),
    // state of things
    (Cat::Adj, "proper sturdy flimsy rickety shabby untidy grimy spotless soggy mouldy rusty jagged coarse fine-grained lumpy  \
        sticky greasy slippery brittle supple limp hollow loose snug cramped roomy lopsided frayed torn patched  \
        cracked chipped dented stained faded skinny plump scrawny sodden parched unripe spicy bland crisp chewy tender  \
        leaky draughty stuffy"),
    // particles
    (Cat::Adv, "down overnight twice sometime sooner soonest ahead aside forth apart indoors outdoors downstairs downhill  \
        uphill elsewhere anywhere"),
    // manner
    (Cat::Adv, "properly neatly gently softly loudly firmly calmly sadly crossly kindly rudely hardly nearly barely lately  \
        afterwards beforehand meanwhile"),
    // household
    (Cat::Verb, "mop scrub dust polish rinse launder darn stitch hem knit churn knead peel dice grate stir boil simmer fry  \
        roast toast pickle strain ladle pour spill soak drain tidy replace fold latch unlatch"),
    // farm and craft
    (Cat::Verb, "plough reap thresh winnow weed hoe rake graze milk herd hatch harness saddle forge weld varnish thatch dye  \
        unload stack haul shovel leak flood coil"),
    // doing and feeling
    (Cat::Verb, "shift grumble sulk fret pout chuckle giggle sigh yawn sneeze cough itch ache blush doze nap gossip brag boast  \
        nag tease scold pester cheer comfort soothe startle amuse annoy dread pity bargain haggle"),
];

#[test]
fn every_everyday_word_is_analysed_with_its_class() {
    for &(cat, words) in CLASSES {
        for word in words.split_whitespace() {
            assert!(analyse(word).iter().any(|a| a.lemma == word && a.cat == cat), "{word} is no {cat:?}");
        }
    }
}

#[test]
fn irregular_forms_are_analysed() {
    for (form, lemma) in [("midwives", "midwife"), ("mown", "mow"), ("sheared", "shear"), ("skinnier", "skinny"), ("grumpier", "grumpy")] {
        assert!(analyse(form).iter().any(|a| a.lemma == lemma), "{form} is no form of {lemma}");
    }
}

#[test]
fn a_clause_that_was_not_followed_is_no_word_to_ask_about() {
    let cx = LanguageContext::everything();
    for line in [
        "I quarrelled with my sister and it has not stopped hurting.",
        "Your bread is so hard I could knock a door down with it.",
        "How much does a bowl of soup cost here?",
        "Sala, someone broke into my cart last night.",
    ] {
        for (a, b) in analyze(line, &cx).unknown {
            assert!(line[a..b].split_whitespace().count() <= 2, "{line}: {}", &line[a..b]);
        }
    }
}
