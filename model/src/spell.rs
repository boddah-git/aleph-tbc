use crate::{
    combat_stats::{HP, Poise, SP},
    identifiers::SpellId,
};

pub struct Spell {
    pub id: SpellId,
    pub hp_cost: Option<HP>,
    pub sp_cost: Option<SP>,
    pub poise_cost: Option<Poise>,
}
