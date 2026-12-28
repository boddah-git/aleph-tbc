use aleph_core::ids::{CombatantId, VitalId};

use crate::model::VitalValue;

#[derive(Debug, Clone, Copy)]
pub struct VitalConsumed {
    pub vital_id: VitalId,
    pub combatant_id: CombatantId,
    pub old_value: VitalValue,
    pub new_value: VitalValue,
}

#[derive(Debug, Clone, Copy)]
pub struct VitalRestored {
    pub vital_id: VitalId,
    pub combatant_id: CombatantId,
    pub old_value: VitalValue,
    pub new_value: VitalValue,
}

#[derive(Debug, Clone, Copy)]
pub struct VitalDepleted {
    pub vital_id: VitalId,
    pub combatant_id: CombatantId,
}
