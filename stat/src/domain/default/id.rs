use core::ids::DamageTypeId;

use vital::model::VitalId;

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub enum DefaultStatId {
    VitalCapacity(VitalId),
    Proficiency(DamageTypeId),
    Vs(DamageTypeId),
    CritRate,
    CritMultiplier,
}
