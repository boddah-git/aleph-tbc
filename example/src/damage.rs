//! The damage formula. The engine knows nothing about any of this.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PokemonType {
    Normal,
    Fire,
    Water,
    Grass,
    Electric,
}

impl PokemonType {
    /// Damage multiplier of an attack of this type against `defender`.
    pub fn against(self, defender: Self) -> f64 {
        use PokemonType::*;

        match (self, defender) {
            (Fire, Grass) | (Water, Fire) | (Grass, Water) | (Electric, Water) => 2.0,
            (Fire, Fire | Water)
            | (Water, Water | Grass)
            | (Grass, Grass | Fire)
            | (Electric, Electric | Grass) => 0.5,
            _ => 1.0,
        }
    }
}

pub struct DamageInput {
    pub level: f64,
    pub power: f64,
    pub attack: f64,
    pub defense: f64,
    /// Whether the attacker shares the move's type.
    pub same_type: bool,
    pub effectiveness: f64,
    /// The random factor, from 0.85 to 1.
    pub roll: f64,
}

/// The main-series formula, without weather, items or critical hits.
pub fn damage(input: &DamageInput) -> f64 {
    let base = (2.0 * input.level / 5.0 + 2.0) * input.power * input.attack / input.defense / 50.0;
    let stab = if input.same_type { 1.5 } else { 1.0 };

    ((base + 2.0) * stab * input.effectiveness * input.roll).floor()
}
