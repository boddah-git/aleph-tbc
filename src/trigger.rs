use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub enum TriggerType {
    OnBattleStart,
    OnTurnStart,
    OnTurnEnd,
    OnAttack,
    OnDealDamage,
    OnReceiveDamage,
    OnParrySucceeded,
    OnParryFailed,
    OnKill,
    OnDeath,
    OnHeal,
    OnEffectAdded,
    OnEffectRemoved,
}
