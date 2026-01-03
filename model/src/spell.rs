use crate::combat_stats::{HP, Poise, SP};

pub type SpellId = String;

pub struct Spell {
    pub id: SpellId,
    pub hp_cost: Option<HP>,
    pub sp_cost: Option<SP>,
    pub poise_cost: Option<Poise>,
}
