use std::collections::HashMap;

use serde::{Deserialize, Serialize};

use crate::{combatant::CombatantID, spell::SpellID, state::Turn, stats::HP};

/// An effect is an Event Listener
pub struct Effect {
    pub id: EffectID,
    pub turns: Option<Turn>, // Can have infinite turns (mainly caused by passives or items)
    pub stackable: bool,

    pub events:
        HashMap<EventTriggerType, Box<dyn Fn(&EffectData) -> anyhow::Result<()> + Send + Sync>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct EffectData {
    pub elapsed_turns: Turn,
    pub caster: CombatantID,
    pub target: CombatantID,
    pub event_data: EventTriggerData,

    pub stacks: Option<u8>,

    pub extra_data: Option<serde_json::Value>,
}

pub type EffectID = String; // ? Maybe use int

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EventTriggerType {
    OnBattleStart,
    OnTurnStart,
    OnTurnEnd,
    OnSpellCasted,
    OnDealDamage,
    OnReceiveDamage,
    OnParrySucceeded,
    OnParryFailed,
    OnKill,
    OnDeath,
    OnHeal,
    OnEffectAdded,
    OnEffectRemoved,
    OnEffectTriggered,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum EventTriggerData {
    OnBattleStart(OnBattleStartData),
    OnTurnStart(OnTurnStartData),
    OnTurnEnd(OnTurnEndData),
    OnSpellCasted(OnSpellCastedData),
    OnDealDamage(OnDealDamageData),
    OnReceiveDamage(OnReceiveDamageData),
    OnParrySucceeded(OnParrySucceededData),
    OnParryFailed(OnParryFailedData),
    OnKill(OnKillData),
    OnDeath(OnDeathData),
    OnHeal(OnHealData),
    OnEffectAdded(OnEffectAddedData),
    OnEffectRemoved(OnEffectRemovedData),
    OnEffectTriggered(OnEffectTriggeredData),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnBattleStartData {
    pub combatants: Vec<CombatantID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnTurnStartData {
    pub turn_number: Turn,
    pub combatant_id: CombatantID,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnTurnEndData {
    pub turn_number: Turn,
    pub combatant_id: CombatantID,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnSpellCastedData {
    pub caster_id: CombatantID,
    pub spell_id: SpellID,
    pub target_id: CombatantID,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnDealDamageData {
    pub caster_id: CombatantID,
    pub target_id: CombatantID,
    pub value: HP,
    pub spell_id: Option<SpellID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnReceiveDamageData {
    pub target_id: CombatantID,
    pub caster_id: CombatantID,
    pub value: HP,
    pub spell_id: Option<SpellID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnParrySucceededData {
    pub defender_id: CombatantID,
    pub attacker_id: CombatantID,
    pub spell_id: Option<SpellID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnParryFailedData {
    pub defender_id: CombatantID,
    pub attacker_id: CombatantID,
    pub spell_id: Option<SpellID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnKillData {
    pub killer_id: CombatantID,
    pub victim_id: CombatantID,
    pub spell_id: Option<SpellID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnDeathData {
    pub victim_id: CombatantID,
    pub killer_id: Option<CombatantID>,
    pub spell_id: Option<SpellID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnHealData {
    pub healer_id: CombatantID,
    pub target_id: CombatantID,
    pub value: HP,
    pub spell_id: Option<SpellID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnEffectAddedData {
    pub effect_id: EffectID,
    pub target_id: CombatantID,
    pub source_id: Option<CombatantID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnEffectRemovedData {
    pub effect_id: EffectID,
    pub target_id: CombatantID,
    pub source_id: Option<CombatantID>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnEffectTriggeredData {
    pub effect_id: EffectID,
    pub target_id: CombatantID,
    pub source_id: Option<CombatantID>,
}
