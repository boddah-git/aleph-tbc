use crate::damage::DamageType;

pub enum StatType {
    MaxHp,
    MaxSp,
    MaxPoise,
    Load,
    SkillSlots,
    CastSpeed,
    Proficiency(DamageType),
    Vs(DamageType),
}
