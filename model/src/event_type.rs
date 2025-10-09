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
    OnEffectTriggered,
}

impl EventTriggerType {
    /// Returns all available event trigger types
    pub fn all_types() -> Vec<Self> {
        vec![
            Self::OnBattleStart,
            Self::OnTurnStart,
            Self::OnTurnEnd,
            Self::OnSpellCasted,
            Self::OnDealDamage,
            Self::OnReceiveDamage,
            Self::OnParrySucceeded,
            Self::OnParryFailed,
            Self::OnHeal,
            Self::OnKill,
            Self::OnDeath,
            Self::OnEffectAdded,
            Self::OnEffectRemoved,
            Self::OnEffectTriggered,
        ]
    }

    /// Checks if this is a combat-related event
    pub fn is_combat_event(&self) -> bool {
        matches!(
            self,
            Self::OnSpellCasted
                | Self::OnDealDamage
                | Self::OnReceiveDamage
                | Self::OnParrySucceeded
                | Self::OnParryFailed
                | Self::OnHeal
                | Self::OnKill
                | Self::OnDeath
        )
    }

    /// Checks if this is a turn-flow event
    pub fn is_turn_flow_event(&self) -> bool {
        matches!(self, Self::OnTurnStart | Self::OnTurnEnd)
    }
}
