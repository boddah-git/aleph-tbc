use aleph_core::ids::{CombatantId, VitalId};

use crate::model::VitalValue;

pub struct VitalConsumed {
    pub vital_id: VitalId,
    pub combatant_id: CombatantId,
    pub old_value: VitalValue,
    pub new_value: VitalValue,
}

pub struct VitalRestored {
    pub vital_id: VitalId,
    pub combatant_id: CombatantId,
    pub old_value: VitalValue,
    pub new_value: VitalValue,
}

pub struct VitalDepleted {
    pub vital_id: VitalId,
    pub combatant_id: CombatantId,
}
