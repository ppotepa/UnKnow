//! What each kind of thing is: its size, weight, material and uses.

use super::*;

impl Kind {
    pub fn info(self) -> KindInfo {
        use Kind::*;
        let mut i = KindInfo {
            container: false,
            surface: false,
            capacity: 0,
            stacks: false,
            openable: false,
            tool: false,
            food: false,
            material: Material::Wood,
        };
        match self {
            Table | Counter => {
                i.surface = true;
                i.capacity = 8;
            }
            Shelf => {
                i.surface = true;
                i.capacity = 12;
            }
            Barrel => {
                i.container = true;
                i.openable = true;
                i.capacity = 8;
            }
            Chest => {
                i.container = true;
                i.openable = true;
                i.capacity = 12;
            }
            Basket => {
                i.container = true;
                i.capacity = 6;
                i.material = Material::Cloth;
            }
            Bowl => {
                i.container = true;
                i.capacity = 4;
                i.material = Material::Clay;
            }
            Cup => {
                i.container = true;
                i.capacity = 2;
                i.material = Material::Clay;
            }
            Loaf => {
                i.stacks = true;
                i.food = true;
                i.material = Material::Food;
            }
            Stew => {
                i.stacks = true;
                i.food = true;
                i.material = Material::Food;
            }
            Grain | Flour => {
                i.stacks = true;
                i.food = true;
                i.material = Material::Grain;
            }
            Seed => {
                i.stacks = true;
                i.material = Material::Grain;
            }
            Wood | Plank => i.stacks = true,
            Axe | Saw | Hammer | Spade => {
                i.tool = true;
                i.material = Material::Iron;
            }
            Notebook => i.material = Material::Paper,
            Key => i.material = Material::Iron,
            Lamp => i.material = Material::Clay,
        }
        // What a thing holds, whether things go on it and whether it can be shut are lines of its entry
        // in the files of the world; the rest of the properties stay with the code.
        if let Some(&(room, surface, opens)) = file_lines().get(self as usize) {
            if let Some(room) = room {
                i.capacity = room;
                i.surface = surface;
                i.openable = opens;
            }
        }
        i
    }

    /// The name the code gives the kind in `world/packs/core/game.txt` (list `thing`).
    pub const fn graph_name(self) -> &'static str {
        use Kind::*;
        match self {
            Table => "Table", Shelf => "Shelf", Counter => "Counter", Barrel => "Barrel", Chest => "Chest",
            Basket => "Basket", Bowl => "Bowl", Cup => "Cup", Loaf => "Loaf", Stew => "Stew", Grain => "Grain",
            Flour => "Flour", Seed => "Seed", Wood => "Wood", Plank => "Plank", Axe => "Axe", Saw => "Saw",
            Hammer => "Hammer", Spade => "Spade", Notebook => "Notebook", Key => "Key", Lamp => "Lamp",
        }
    }
}
