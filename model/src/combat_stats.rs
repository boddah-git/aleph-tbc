use serde::{Deserialize, Serialize};

use crate::{damage::DAMAGE_TYPE_COUNT, enums::stat_type::StatType, stat::Stat};

// Type aliases for combat stats
pub type HP = u32;
pub type SP = u32;
pub type Poise = f64;
pub type Load = f64;
pub type SkillSlots = u8;
pub type CastSpeed = u32;

/// Core combat statistics for a combatant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatStats {
    max_hp: Stat,      // Max HP
    max_sp: Stat,      // Max SP
    max_poise: Stat,   // Max Poise/Parry Health
    load: Stat,        // Max Item Load
    skill_slots: Stat, // Max Skill Slots
    cast_speed: Stat,  // Turn Order Priority

    proficiency: DamageTypeArray, // Damage Dealt Multiplier
    vs: DamageTypeArray,          // Damage Received Divider
}

impl CombatStats {
    pub fn new(
        max_hp: HP,
        max_sp: SP,
        max_poise: Poise,
        load: Load,
        skill_slots: SkillSlots,
        cast_speed: CastSpeed,
        proficiency: [f64; DAMAGE_TYPE_COUNT],
        vs: [f64; DAMAGE_TYPE_COUNT],
    ) -> Self {
        CombatStats {
            max_hp: Stat::new(max_hp.into()),
            max_sp: Stat::new(max_sp.into()),
            max_poise: Stat::new(max_poise.into()),
            load: Stat::new(load.into()),
            skill_slots: Stat::new(skill_slots.into()),
            cast_speed: Stat::new(cast_speed.into()),
            proficiency: std::array::from_fn(|i| Stat::new(proficiency[i])),
            vs: std::array::from_fn(|i| Stat::new(vs[i])),
        }
    }

    pub fn get_value(&self, stat: StatType) -> f64 {
        let out = match stat {
            StatType::MaxHp => &self.max_hp,
            StatType::MaxSp => &self.max_sp,
            StatType::MaxPoise => &self.max_poise,
            StatType::Load => &self.load,
            StatType::SkillSlots => &self.skill_slots,
            StatType::CastSpeed => &self.cast_speed,
            StatType::Proficiency(damage_type) => &self.proficiency[damage_type as usize],
            StatType::Vs(damage_type) => &self.vs[damage_type as usize],
        };

        out.value()
    }

    #[cfg(feature = "mutable")]
    pub fn get_stat_mut(&mut self, stat: StatType) -> &mut Stat {
        match stat {
            StatType::MaxHp => &mut self.max_hp,
            StatType::MaxSp => &mut self.max_sp,
            StatType::MaxPoise => &mut self.max_poise,
            StatType::Load => &mut self.load,
            StatType::SkillSlots => &mut self.skill_slots,
            StatType::CastSpeed => &mut self.cast_speed,
            StatType::Proficiency(damage_type) => &mut self.proficiency[damage_type as usize],
            StatType::Vs(damage_type) => &mut self.vs[damage_type as usize],
        }
    }
}

pub type DamageTypeArray = [Stat; DAMAGE_TYPE_COUNT];
