use aleph_core::ids::{CombatantId, StatId};

use crate::model::modifier::{ModifierDefinition, ModifierId};

#[derive(Debug, Clone, Copy)]
pub struct ModifierAdded {
    pub combatant_id: CombatantId,
    pub stat_id: StatId,
    pub modifier_id: ModifierId,
    pub definition: ModifierDefinition,
}

#[derive(Debug, Clone, Copy)]
pub struct ModifierRemoved {
    pub combatant_id: CombatantId,
    pub stat_id: StatId,
    pub modifier_id: ModifierId,
}

#[derive(Debug, Clone, Copy)]
pub struct StacksAdded {
    pub combatant_id: CombatantId,
    pub stat_id: StatId,
    pub modifier_id: ModifierId,
    pub stacks: usize,
}

#[derive(Debug, Clone, Copy)]
pub struct StacksRemoved {
    pub combatant_id: CombatantId,
    pub stat_id: StatId,
    pub modifier_id: ModifierId,
    pub stacks: usize,
}
