use crate::{
    damage::PokemonType,
    spells::attacks::{Attack, Category},
};

pub const WATER_GUN: Attack = Attack {
    id: 3,
    name: "Water Gun",
    kind: PokemonType::Water,
    category: Category::Special,
    power: 40.0,
};
