use aleph_core::ids::{DamageTypeId, VitalId};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub enum RpgStatId {
    VitalCapacity(VitalId),
    Proficiency(DamageTypeId),
    Vs(DamageTypeId),
    CritRate,
    CritMultiplier,
}
