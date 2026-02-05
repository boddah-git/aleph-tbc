use serde::{Deserialize, Serialize};

use crate::damage::DamageType;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq, Hash, Copy)]
pub enum StatType {
    MaxHp,
    MaxSp,
    MaxPoise,
    Load,
    SkillSlots,
    Initiative,
    Proficiency(DamageType),
    Vs(DamageType),
}
