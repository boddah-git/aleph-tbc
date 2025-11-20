use serde::{Deserialize, Serialize};

use crate::events::{
    on_battle_start::BattleStartData, on_damage::DamageDealtData, on_death::DeathData,
    on_effect::EffectData, on_heal::HealData, on_parry::ParryData,
    on_spell_casted::SpellCastedData, on_turn::TurnData,
};

/// All possible events that can trigger effects in the combat system
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EventType {
    // Battle flow events
    OnBattleStart,
    OnTurnStart,
    OnTurnEnd,

    // Combat action events
    OnSpellCasted,
    OnDamageDealt,
    OnParrySucceded,
    OnParryFailed,
    OnHeal,

    // State change events
    OnDeath,

    // Effect system events
    OnEffectAdded,
    OnEffectRemoved,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Event {
    OnBattleStart(BattleStartData),
    OnTurnStart(TurnData),
    OnTurnEnd(TurnData),

    OnSpellCasted(SpellCastedData),
    OnDamageDealt(DamageDealtData),
    OnParrySucceded(ParryData),
    OnParryFailed(ParryData),
    OnHeal(HealData),

    OnDeath(DeathData),

    OnEffectAdded(EffectData),
    OnEffectRemoved(EffectData),
}

impl Event {
    pub fn event_type(&self) -> EventType {
        match self {
            Event::OnBattleStart(_) => EventType::OnBattleStart,
            Event::OnTurnStart(_) => EventType::OnTurnStart,
            Event::OnTurnEnd(_) => EventType::OnTurnStart,

            Event::OnSpellCasted(_) => EventType::OnSpellCasted,
            Event::OnDamageDealt(_) => EventType::OnDamageDealt,
            Event::OnParrySucceded(_) => EventType::OnParrySucceded,
            Event::OnParryFailed(_) => EventType::OnParryFailed,
            Event::OnHeal(_) => EventType::OnHeal,

            Event::OnDeath(_) => EventType::OnDeath,

            Event::OnEffectAdded(_) => EventType::OnEffectAdded,
            Event::OnEffectRemoved(_) => EventType::OnEffectRemoved,
        }
    }
}

pub type EventList = Vec<Event>;
