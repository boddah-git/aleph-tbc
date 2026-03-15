use serde::{Deserialize, Serialize};

use crate::damage::DamageTypeId;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Copy)]
pub enum StatType {
    MaxHp,
    MaxSp,
    MaxPoise,
    Load,
    SkillSlots,
    Initiative,
    Proficiency(DamageTypeId),
    Vs(DamageTypeId),
}
