use serde::{Deserialize, Serialize};

use crate::{damage::DAMAGE_TYPE_COUNT, effective_value::EffectiveValue};

// Type aliases for combat stats
pub type HP = u32;
pub type SP = u32;
pub type Poise = f32;
pub type Load = f32;
pub type SkillSlots = u8;
pub type CastSpeed = u32;

/// Core combat statistics for a combatant
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct CombatStats {
    pub max_hp: EffectiveValue<HP>,              // Max HP
    pub max_sp: EffectiveValue<SP>,              // Max SP
    pub max_poise: EffectiveValue<Poise>,        // Max Poise/Parry Health
    pub load: EffectiveValue<Load>,              // Max Item Load
    pub skill_slots: EffectiveValue<SkillSlots>, // Max Skill Slots
    pub cast_speed: EffectiveValue<CastSpeed>,   // Turn Order Priority

    pub proficiency: TypeModifierArray, // Damage Dealt Multiplier
    pub vs: TypeModifierArray,          // Damage Received Divider
}

impl CombatStats {
    pub fn new(
        max_hp: HP,
        max_sp: SP,
        max_poise: Poise,
        load: Load,
        skill_slots: SkillSlots,
        cast_speed: CastSpeed,
        proficiency: [f32; DAMAGE_TYPE_COUNT],
        vs: [f32; DAMAGE_TYPE_COUNT],
    ) -> Self {
        CombatStats {
            max_hp: EffectiveValue::new(max_hp),
            max_sp: EffectiveValue::new(max_sp),
            max_poise: EffectiveValue::new(max_poise),
            load: EffectiveValue::new(load),
            skill_slots: EffectiveValue::new(skill_slots),
            cast_speed: EffectiveValue::new(cast_speed),
            proficiency: std::array::from_fn(|i| EffectiveValue::new(proficiency[i])),
            vs: std::array::from_fn(|i| EffectiveValue::new(vs[i])),
        }
    }
}

pub type TypeModifierArray = [EffectiveValue<f32>; DAMAGE_TYPE_COUNT];
