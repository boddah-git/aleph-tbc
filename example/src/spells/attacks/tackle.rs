use crate::{
    damage::PokemonType,
    spells::attacks::{Attack, Category},
};

pub const TACKLE: Attack = Attack {
    id: 1,
    name: "Tackle",
    kind: PokemonType::Normal,
    category: Category::Physical,
    power: 40.0,
};
