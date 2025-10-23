use serde::{Deserialize, Serialize};

/// All possible events that can trigger effects in the combat system
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum EventTriggerType {
    // Battle flow events
    OnBattleStart,
    OnTurnStart,
    OnTurnEnd,

    // Combat action events
    OnSpellCasted,
    OnDealDamage,
    OnReceiveDamage,
    OnParrySucceeded,
    OnParryFailed,
    OnHeal,

    // State change events
    OnKill,
    OnDeath,

    // Effect system events
    OnEffectAdded,
    OnEffectRemoved,
}
