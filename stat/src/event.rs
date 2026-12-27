use aleph_core::ids::CombatantId;

use crate::model::modifier::{ModifierDefinition, ModifierId};

pub struct ModifierAdded {
    pub combatant_id: CombatantId,
    pub modifier_id: ModifierId,
    pub definition: ModifierDefinition,
}

pub struct ModifierRemoved {
    pub combatant_id: CombatantId,
    pub modifier_id: ModifierId,
}

pub struct StacksAdded {
    pub combatant_id: CombatantId,
    pub modifier_id: ModifierId,
    pub stacks: usize,
}

pub struct StacksRemoved {
    pub combatant_id: CombatantId,
    pub modifier_id: ModifierId,
    pub stacks: usize,
}
