use serde::{Deserialize, Serialize};

use crate::{damage::DamageTypeId, stat::StatId, vitals::VitalId};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Copy)]
pub enum StatType {
    VitalCapacity(VitalId),
    Stat(StatId),
    Proficiency(DamageTypeId),
    Vs(DamageTypeId),
}
