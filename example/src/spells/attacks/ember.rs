use crate::{
    damage::PokemonType,
    spells::attacks::{Attack, Category},
};

pub const EMBER: Attack = Attack {
    id: 2,
    name: "Ember",
    kind: PokemonType::Fire,
    category: Category::Special,
    power: 40.0,
};
