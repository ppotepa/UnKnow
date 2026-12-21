//! How the one who answers is: afraid, angry, sad, glad, hungry and tired, each as a state of the speaker and denied when
//! its number is under the bar (`Me`). A reserved resident who hardly knows the asker keeps them to itself.
use lingua::acts::Act;
use lingua::concepts::Concept;
use lingua::marks::Quality;
use lingua::say::{Np, Say};

use super::{keep, Cx};
use crate::answers::me::Me;

/// The state and whether it holds, in the order they are told.
pub(super) fn states(me: &Me) -> [(Quality, bool); 6] {
    [
        (Quality::Afraid, me.afraid()),
        (Quality::Angry, me.angry()),
        (Quality::Sad, me.sad()),
        (Quality::Happy, me.glad()),
        (Quality::Hungry, me.hungry()),
        (Quality::Tired, me.tired()),
    ]
}

pub(super) fn add(out: &mut Vec<lingua::mcl::Message>, cx: &Cx) {
    if cx.private {
        return;
    }
    for (quality, holds) in states(cx.state) {
        keep(out, Say::new(Act::Assert, Concept::Be).agent(Np::Speaker).quality(quality).negated(!holds), cx.me, cx.asker);
    }
}
