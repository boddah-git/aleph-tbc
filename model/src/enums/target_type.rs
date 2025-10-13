use serde::{Deserialize, Serialize};

/// Defines who can be targeted by a spell
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TargetType {
    SelfOnly,
    Ally,
    Enemy,
    Combatant,
    MultipleAllies,
    MultipleEnemies,
    MultipleCombatants,
    All,
}
