use model::{damage::DamageTypeId, vitals::VitalId};

#[derive(Debug, Clone, PartialEq, Eq, Hash, Copy)]
pub enum StatId {
    VitalCapacity(VitalId),
    Proficiency(DamageTypeId),
    Vs(DamageTypeId),
}