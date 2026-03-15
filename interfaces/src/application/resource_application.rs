use model::{
    combat_stats::{Poise, SP},
    combatant::Combatant,
    damage::DamageData,
};

use crate::error::damage_error::ResourceError;

pub enum ResourceAction<T> {
    Consume(T),
    Restore(T),
    Reset,
}

pub trait ResourceApplication {
    type Value;
}
