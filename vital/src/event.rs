use core::ids::CombatantId;

use crate::model::{VitalId, VitalValue};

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
