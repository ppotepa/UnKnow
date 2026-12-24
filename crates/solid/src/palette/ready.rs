//! The ready palettes (`PALETTES`). Ramps of our own that bend in hue: cold darks, warm lights.
use super::hex;

/// A ready palette: its colours and those of them kept for skin, each written `rrggbb` with a space between.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ready {
    /// Its key in the style file.
    pub key: &'static str,
    /// What a control calls it.
    pub name: &'static str,
    /// One line about it.
    pub about: &'static str,
    all: &'static str,
    skin: &'static str,
}

impl Ready {
    /// The ready palette of this key.
    pub fn named(key: &str) -> Option<&'static Ready> {
        READY.iter().find(|r| r.key == key)
    }
    /// Its colours.
    pub fn colours(&self) -> Vec<[u8; 3]> {
        parts(self.all)
    }
    /// The colours kept for skin; empty when the table names none.
    pub fn skin_colours(&self) -> Vec<[u8; 3]> {
        parts(self.skin)
    }
    /// The places of the skin's colours among all.
    pub fn skin(&self) -> Vec<usize> {
        self.all.split_whitespace().enumerate().filter(|(_, c)| self.skin.split_whitespace().any(|s| s == *c)).map(|(i, _)| i).collect()
    }
}
fn parts(list: &str) -> Vec<[u8; 3]> {
    list.split_whitespace().map(|c| hex(&format!("#{c}"))).collect()
}

/// All ready palettes, in the mock-up's order.
pub const READY: &[Ready] = &[
    Ready {
        key: "town16",
        name: "Town, 16",
        about: "earth, plaster, leaves and cloth, few of each",
        all: "2f201d a96e44 f4c38a 17121c f1e4d2 708440 953d23 847471 3e3e4c 3b4326 c59862 583b2d c4ada6 7488bc 755786 4a6690",
        skin: "2f201d a96e44 f4c38a",
    },
    Ready {
        key: "town32",
        name: "Town, 32",
        about: "a medieval town in warm light",
        all: "5a3429 7d4d39 bf8664 d5a27e e6bf9d 0a0711 231e2c 433643 645352 3e1c09 633a20 895c3c ac815f cdaa89 b29794 d5c3aa \
              fbecd7 5e5655 96918b 163011 3f5a2d 738450 adaf81 3b4471 5e73ae 8aa9d8 75254f b4603b da9e3f bca9a7 d3bab9 e3cfce",
        skin: "5a3429 7d4d39 bf8664 d5a27e e6bf9d",
    },
    Ready {
        key: "town48",
        name: "Town, 48",
        about: "the town with more wood, stone and leaves",
        all: "5a3429 7d4d39 9f684c bf8664 d5a27e e6bf9d 0a0711 211c2b 40333f 5f4e4c 3b2025 54332e 6a4a38 80624e 937b67 643d22 \
              855732 a47548 c09567 dbb78e ac918e d3c1a8 fef0da 474043 6a615d 8b857d afaaa3 1a2f13 3b522d 61774b 909c6e c0c198 \
              283348 4a5f79 7390a8 a5c3d4 4f6096 8396d0 5f0e3d 9c2a2d bb6542 c4726c eabc73 ffe88c 2d3548 bca9a7 d3bab9 e3cfce",
        skin: "5a3429 7d4d39 9f684c bf8664 d5a27e e6bf9d",
    },
    Ready {
        key: "town64",
        name: "Town, 64",
        about: "the fullest set of the town",
        all: "381f1b 5a3429 7d4d39 9f684c bf8664 d5a27e e6bf9d f2dabf 06040d 191422 2d2837 4c3c44 645451 351b21 4f2f2c 674838 \
              7e604e 937b69 562632 7d4132 9b6340 b48865 5d381f 7a512e 966b42 b2885b cca57a e5c49d b29794 d8c6ad fff3e0 3c363a \
              635956 878179 afaaa3 152a0e 304723 4e653b 718356 98a274 c0c198 7c523e 919055 c6c090 232e42 41546d 637d97 8aa9c0 \
              b8d6e7 3e487d 5b70b5 829ed6 62123f a12f31 c26b48 b36865 d39747 efc281 feb19f ffe5a4 fefcf4 bca9a7 d3bab9 e3cfce",
        skin: "381f1b 5a3429 7d4d39 9f684c bf8664 d5a27e e6bf9d f2dabf",
    },
    Ready {
        key: "evening",
        name: "Evening",
        about: "violet shadows, orange lamps",
        all: "5d322a 814a39 a4654c c58363 db9e7d ecbc9b 1d0517 3a1521 552a28 6e4235 855c4b 9b7764 93664d b3815c d0a071 ecc090 \
              ffe3c2 181226 2f2740 473d5a 675470 8b6c7e a9888c 00211a 0a4225 415f30 707d49 9e9b6c 0e1036 24305f 3c5387 5b79ab \
              80a1cb 640c41 92183a b33c33 c66845 bd7037 e0882d faa746 ffcd92 f9a591 fad56d fff4d8 3a2442 6a476b 9c7092 cb9fb7 \
              bca9a7 d3bab9 e3cfce",
        skin: "5d322a 814a39 a4654c c58363 db9e7d ecbc9b",
    },
    Ready {
        key: "winter",
        name: "Winter",
        about: "cold whites, bare browns, one red",
        all: "56362d 78503e b9896c cfa486 e2c0a4 161b22 2c323b 444b55 5d6670 77818c 90a0a5 aebfbc d1ddd4 f6faef 313748 4e586d \
              6d7b91 8fa0b5 b6c6d8 3d527d 408e93 28131b 482b2a 644939 816756 9d8776 876d6c aa9080 cab69f ebdbc7 012b28 214c3e \
              4a6d56 768e76 5b0b3b 97242d b55f3e b36867 d8994c f7c888 040615 6c5f65 897a80 a7969d c4b4bb e1d3d9 bca9a7 d3bab9 \
              e3cfce",
        skin: "56362d 78503e b9896c cfa486 e2c0a4",
    },
    Ready {
        key: "paper",
        name: "Faded paper",
        about: "soft, pale, like an old drawing",
        all: "5b4038 7c5a4c bd957d d3af96 e7cbb4 342023 4e3633 674f44 80695a 9a8574 b3a191 98807b ac9587 bdac95 cfc2a8 e3d8bf \
              f8edd8 48403f 635a56 7c766e 98938b b5b0a9 344836 536448 767f5e 979c7b b9ba9d 404e61 5a7488 799da9 a4c6c3 724154 \
              9f5c52 b8856c 9d6b67 bc9865 dcc095 211d29",
        skin: "5b4038 7c5a4c bd957d d3af96 e7cbb4",
    },
    Ready {
        key: "greens",
        name: "Four greens",
        about: "a very old hand-held screen",
        all: "002e29 2e6745 829e67 d3d6a2",
        skin: "",
    },
    Ready {
        key: "strong16",
        name: "Strong 16",
        about: "loud colours of an early home computer",
        all: "7e4328 c87d52 ebc29b 060606 f8f8f8 636363 ababab c2181d ea7111 fbd530 359f2c 562a1a 58d1e5 276ed2 232378 152448",
        skin: "7e4328 c87d52 ebc29b",
    },
    Ready {
        key: "greys",
        name: "Greys",
        about: "no colour, sixteen steps",
        all: "060606 111111 1e1e1e 2c2c2c 3a3a3a 494949 595959 696969 7a7a7a 8b8b8b 9c9c9c aeaeae c0c0c0 d3d3d3 e5e5e5 f8f8f8",
        skin: "",
    },
];
