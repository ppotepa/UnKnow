//! Where the order of a claim's message differs from the order of its frame (docs/lingua.md 13.9,
//! step 4L1p). Today memories are sorted by the frame's derived order (verb, agent, patient,
//! thing, place, time, mode); after 4L1a they are sorted by the message. This test measures,
//! over the set of frames of `claim_diff.rs`, which pairs would change places, in the two orders
//! a message has: its text (`Message::cmp`, what `Ord for Message` is today) and its canonical
//! bytes. Nothing here changes any code; the counts are pinned so that a change of either
//! order, or of the set, shows. Run with `--nocapture` for the list of kinds.
#[allow(dead_code)]
#[path = "claim_diff.rs"]
mod set;

use know::claim::Claim;
use lingua::mcl::frame_conv::from_frame;
use std::cmp::Ordering;
use std::collections::BTreeMap;
use world::Frame;

/// The first field (in the frame's order) where two frames differ, and whether their modes differ.
fn deciding(a: &Frame, b: &Frame) -> String {
    let field = if a.verb != b.verb {
        "verb"
    } else if a.agent != b.agent {
        "agent"
    } else if a.patient != b.patient {
        "patient"
    } else if a.thing != b.thing {
        "thing"
    } else if a.place != b.place {
        "place"
    } else if a.time != b.time {
        "time"
    } else {
        "mode"
    };
    format!("{field} decides in the frame, modes {}", if a.mode == b.mode { "equal" } else { "differ" })
}

/// A frame without the field names, for the list.
fn short(f: &Frame) -> String {
    format!("{:?} {:?} {:?} {:?} {:?} {:?} {:?}", f.verb, f.agent, f.patient, f.thing, f.place, f.time, f.mode)
}

struct Tally {
    pairs: u64,
    inverted: u64,
    kinds: BTreeMap<String, (u64, u64, String)>,
}

fn tally(frames: &[Frame], keys: &[Vec<u8>]) -> Tally {
    let mut t = Tally { pairs: 0, inverted: 0, kinds: BTreeMap::new() };
    for i in 0..frames.len() {
        for j in i + 1..frames.len() {
            // frames[i] < frames[j] by the frame's order (the set is sorted and deduplicated).
            // Frames of one verb are contiguous in that order; the loop ends with the verb.
            if frames[i].verb != frames[j].verb {
                break;
            }
            t.pairs += 1;
            let flip = keys[i].cmp(&keys[j]) == Ordering::Greater;
            let e = t.kinds.entry(deciding(&frames[i], &frames[j])).or_insert((0, 0, String::new()));
            e.0 += 1;
            if flip {
                t.inverted += 1;
                e.1 += 1;
                if e.2.is_empty() {
                    e.2 = format!("{}  after  {}", short(&frames[i]), short(&frames[j]));
                }
            }
        }
    }
    t
}

fn report(name: &str, t: &Tally) {
    println!("order by {name}: {} of {} same-verb pairs change places; kinds that do (pairs, of all such pairs):", t.inverted, t.pairs);
    for (kind, (all, flipped, example)) in &t.kinds {
        if *flipped > 0 {
            println!("  {kind}: {flipped} of {all}   e.g. {example}");
        }
    }
}

#[test]
fn how_the_messages_order_differs_from_the_frames() {
    let frames = set::all_frames();
    for w in frames.windows(2) {
        assert!(w[0] < w[1], "the set is sorted by the frame's order, without repeats");
    }
    let messages: Vec<_> = frames.iter().map(from_frame).collect();
    let spells: Vec<Vec<u8>> = messages.iter().map(|m| m.spell().into_bytes()).collect();
    let bytes: Vec<Vec<u8>> = messages.iter().map(|m| m.to_bytes()).collect();

    // Equality: different frames that make one message (they would merge in a memory).
    let mut by_spell: BTreeMap<&[u8], usize> = BTreeMap::new();
    for s in &spells {
        *by_spell.entry(s).or_default() += 1;
    }
    let merged_pairs: usize = by_spell.values().map(|n| n * (n - 1) / 2).sum();
    println!("{} frames, {} distinct messages, {merged_pairs} pairs of frames with one message", frames.len(), by_spell.len());

    // The order of the verbs themselves: the rank of each verb's first frame in the three orders.
    let rank = |keys: &[Vec<u8>]| {
        let mut firsts: Vec<(&Vec<u8>, String)> = Vec::new();
        for (i, f) in frames.iter().enumerate() {
            if i == 0 || frames[i - 1].verb != f.verb {
                let least = (i..frames.len()).take_while(|&j| frames[j].verb == f.verb).map(|j| &keys[j]).min().unwrap();
                firsts.push((least, format!("{:?}", f.verb)));
            }
        }
        firsts.sort();
        firsts.into_iter().map(|(_, v)| v).collect::<Vec<_>>()
    };
    let by_frame: Vec<String> = frames.iter().enumerate().filter(|(i, f)| *i == 0 || frames[i - 1].verb != f.verb).map(|(_, f)| format!("{:?}", f.verb)).collect();
    println!("verbs in the frame's order: {}", by_frame.join(" "));
    println!("verbs in the text order:    {}", rank(&spells).join(" "));
    println!("verbs in the byte order:    {}", rank(&bytes).join(" "));
    // Whether the frames of a verb stay together in each message order (so that a verb's place is a rank).
    let together = |keys: &[Vec<u8>]| {
        let mut order: Vec<usize> = (0..frames.len()).collect();
        order.sort_by(|a, b| keys[*a].cmp(&keys[*b]));
        let mut runs = 0;
        for w in order.windows(2) {
            if frames[w[0]].verb != frames[w[1]].verb {
                runs += 1;
            }
        }
        runs + 1
    };
    println!("runs of one verb in the text order: {} (verbs: {})", together(&spells), by_frame.len());
    println!("runs of one verb in the byte order: {} (verbs: {})", together(&bytes), by_frame.len());

    let text = tally(&frames, &spells);
    let canon = tally(&frames, &bytes);
    report("the message's text (Message::cmp)", &text);
    report("the message's canonical bytes", &canon);

    // Pinned over the set of 7,121 frames: see the report of 4L1p.
    assert_eq!(frames.len(), 7121);
    assert_eq!((merged_pairs, text.inverted, canon.inverted), PINNED, "the order or the set changed: read the report above");
}

/// (pairs of frames with one message, pairs that change places by text, by bytes).
const PINNED: (usize, u64, u64) = (3889, 692_222, 605_116);

/// Step 4L1a: `Claim`'s order is a key of its message that reproduces the frame's order. Over the
/// whole set, every pair of frames sorts as the frame sorts it, except the pairs that make one
/// message (a question about a role the frame also fills): those are equal claims, so they sort
/// together. The pairs that invert are those with a claim that is not exact (a question that
/// names a role it also fills: the message holds `asked` where the frame held the value, so it
/// reads as the frame with that role empty); none has two exact claims. Pinned with the kinds.
#[test]
fn claims_sort_as_the_frames_do() {
    let frames = set::all_frames();
    let claims: Vec<Claim> = frames.iter().map(Claim::from_frame).collect();
    let inexact = claims.iter().filter(|c| !c.exact()).count();
    let (mut less, mut equal, mut inverted) = (0u64, 0u64, 0u64);
    let mut inverted_exact = 0u64;
    let mut kinds: BTreeMap<String, u64> = BTreeMap::new();
    let mut shared_kinds: BTreeMap<String, u64> = BTreeMap::new();
    for i in 0..frames.len() {
        for j in i + 1..frames.len() {
            match claims[i].cmp(&claims[j]) {
                Ordering::Less => less += 1,
                Ordering::Equal => {
                    equal += 1;
                    assert_eq!(claims[i], claims[j], "equal in order is equal");
                    *shared_kinds.entry(deciding(&frames[i], &frames[j])).or_default() += 1;
                }
                Ordering::Greater => {
                    inverted += 1;
                    inverted_exact += u64::from(claims[i].exact() && claims[j].exact());
                    *kinds.entry(deciding(&frames[i], &frames[j])).or_default() += 1;
                }
            }
        }
    }
    assert_eq!(inverted_exact, 0, "two exact claims always sort as their frames");
    println!("{} frames, {inexact} claims not exact; pairs: {less} sorted as the frame, {equal} one message, {inverted} inverted", frames.len());
    for (k, n) in &shared_kinds {
        println!("  one message, {k}: {n}");
    }
    for (k, n) in &kinds {
        println!("  inverted, {k}: {n}");
    }
    // Equal order and equal claim agree both ways.
    assert_eq!(equal as usize, claims.iter().enumerate().map(|(i, a)| claims[i + 1..].iter().filter(|b| a == *b).count()).sum::<usize>());
    // The pairs the claim sorts differently from the frame are exactly those the message cannot tell apart
    // or reads as another frame: pinned so that a change of the key shows.
    assert_eq!((less + equal, inverted), PINNED_CLAIMS, "the claim order changed: read the report above");
}

/// (pairs that sort as the frame or tie, pairs inverted).
const PINNED_CLAIMS: (u64, u64) = (25_163_011, 187_749);
