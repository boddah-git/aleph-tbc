use core::ids::{DamageTypeId, VitalId};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub enum DefaultStatId {
    VitalCapacity(VitalId),
    Proficiency(DamageTypeId),
    Vs(DamageTypeId),
    CritRate,
    CritMultiplier,
}
