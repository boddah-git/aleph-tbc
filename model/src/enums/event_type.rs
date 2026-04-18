use serde::{Deserialize, Serialize};
use strum_macros::EnumDiscriminants;

use crate::events::{
    on_battle_start::BattleStartData, on_damage::DamageDealtData, on_death::DeathData,
    on_effect::EffectData, on_heal::HealData, on_parry::ParryData,
    on_spell_casted::SpellCastedData, on_turn::TurnData,
};

#[derive(Debug, Clone, Serialize, Deserialize, EnumDiscriminants)]
#[strum_discriminants(name(EventType))]
#[strum_discriminants(derive(Serialize, Deserialize, Hash, PartialEq, Eq))]
pub enum Event {
    OnBattleStart(BattleStartData),

    OnTurnStart(TurnData),
    OnTurnEnd(TurnData),

    OnSpellCasted(SpellCastedData),

    OnDamageDealt(DamageDealtData),
    OnDamageReceived(DamageDealtData),

    OnParrySucceded(ParryData),
    OnParryFailed(ParryData),

    OnHeal(HealData),

    OnDeath(DeathData),

    OnEffectAdded(EffectData),
    OnEffectRemoved(EffectData),
    OnEffectTriggered(EffectData),
}

pub type EventList = Vec<Event>;

// Example of usage:
// let event_type: EventType = my_event.into();
