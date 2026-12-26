use core::ids::{CombatantId, VitalId};

use crate::model::VitalType;

pub struct VitalConsumed {
    pub vital_id: VitalId,
    pub combatant_id: CombatantId,
    pub old_value: VitalType,
    pub new_value: VitalType,
}

pub struct VitalRestored {
    pub vital_id: VitalId,
    pub combatant_id: CombatantId,
    pub old_value: VitalType,
    pub new_value: VitalType,
}

pub struct VitalDepleted {
    pub vital_id: VitalId,
    pub combatant_id: CombatantId,
}
