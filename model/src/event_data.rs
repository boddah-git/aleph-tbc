use serde::{Deserialize, Serialize};

use crate::{
    combat_stats::HP,
    identifiers::{CombatantId, EffectId, SpellId, Turn},
};

/// Union type containing data for all possible events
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

// Battle flow event data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnBattleStartData {
    pub combatants: Vec<CombatantId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnTurnStartData {
    pub turn_number: Turn,
    pub combatant_id: CombatantId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnTurnEndData {
    pub turn_number: Turn,
    pub combatant_id: CombatantId,
}

// Combat action event data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnSpellCastedData {
    pub caster_id: CombatantId,
    pub spell_id: SpellId,
    pub target_id: CombatantId,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnDealDamageData {
    pub caster_id: CombatantId,
    pub target_id: CombatantId,
    pub value: HP,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnReceiveDamageData {
    pub target_id: CombatantId,
    pub caster_id: CombatantId,
    pub value: HP,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnParrySucceededData {
    pub defender_id: CombatantId,
    pub attacker_id: CombatantId,
    pub spell_id: Option<SpellId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnParryFailedData {
    pub defender_id: CombatantId,
    pub attacker_id: CombatantId,
    pub spell_id: Option<SpellId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnHealData {
    pub healer_id: CombatantId,
    pub target_id: CombatantId,
    pub value: HP,
    pub spell_id: Option<SpellId>,
}

// State change event data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnKillData {
    pub killer_id: CombatantId,
    pub victim_id: CombatantId,
    pub spell_id: Option<SpellId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnDeathData {
    pub victim_id: CombatantId,
    pub killer_id: Option<CombatantId>,
    pub spell_id: Option<SpellId>,
}

// Effect system event data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnEffectAddedData {
    pub effect_id: EffectId,
    pub target_id: CombatantId,
    pub source_id: Option<CombatantId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnEffectRemovedData {
    pub effect_id: EffectId,
    pub target_id: CombatantId,
    pub source_id: Option<CombatantId>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OnEffectTriggeredData {
    pub effect_id: EffectId,
    pub target_id: CombatantId,
    pub source_id: Option<CombatantId>,
}
