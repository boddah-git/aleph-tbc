use std::collections::{HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{
    damage::DAMAGE_TYPE_COUNT,
    enums::stat_type::StatType,
    stat::{Stat, modifier::ModifierId},
};

// Type aliases for combat stats
pub type HP = u32;
pub type SP = u32;
pub type Poise = f64;
pub type Load = f64;
pub type SkillSlots = u8;
pub type Initiative = u32;

pub type ModifierTracker = HashMap<ModifierId, HashSet<StatType>>;

/// Core combat statistics for a combatant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CombatStats {
    max_hp: Stat,      // Max HP
    max_sp: Stat,      // Max SP
    max_poise: Stat,   // Max Poise/Parry Health
    load: Stat,        // Max Item Load
    skill_slots: Stat, // Max Skill Slots
    initiative: Stat,  // Turn Order Priority

    proficiency: DamageTypeArray, // Damage Dealt Multiplier
    vs: DamageTypeArray,          // Damage Received Divider

    modifier_tracker: ModifierTracker,
}

impl CombatStats {
    pub fn new(
        max_hp: HP,
        max_sp: SP,
        max_poise: Poise,
        load: Load,
        skill_slots: SkillSlots,
        cast_speed: Initiative,
        proficiency: [f64; DAMAGE_TYPE_COUNT],
        vs: [f64; DAMAGE_TYPE_COUNT],
    ) -> Self {
        CombatStats {
            max_hp: Stat::new(max_hp.into()),
            max_sp: Stat::new(max_sp.into()),
            max_poise: Stat::new(max_poise.into()),
            load: Stat::new(load.into()),
            skill_slots: Stat::new(skill_slots.into()),
            initiative: Stat::new(cast_speed.into()),
            proficiency: std::array::from_fn(|i| Stat::new(proficiency[i])),
            vs: std::array::from_fn(|i| Stat::new(vs[i])),
            modifier_tracker: HashMap::new(),
        }
    }

    pub fn get_stat_value(&self, stat: StatType) -> f64 {
        let out = match stat {
            StatType::MaxHp => &self.max_hp,
            StatType::MaxSp => &self.max_sp,
            StatType::MaxPoise => &self.max_poise,
            StatType::Load => &self.load,
            StatType::SkillSlots => &self.skill_slots,
            StatType::Initiative => &self.initiative,
            StatType::Proficiency(damage_type) => &self.proficiency[damage_type as usize],
            StatType::Vs(damage_type) => &self.vs[damage_type as usize],
        };

        out.value()
    }

    #[cfg(feature = "mutable")]
    pub fn get_stat_mut(&mut self, stat: &StatType) -> &mut Stat {
        match stat {
            StatType::MaxHp => &mut self.max_hp,
            StatType::MaxSp => &mut self.max_sp,
            StatType::MaxPoise => &mut self.max_poise,
            StatType::Load => &mut self.load,
            StatType::SkillSlots => &mut self.skill_slots,
            StatType::Initiative => &mut self.initiative,
            StatType::Proficiency(damage_type) => &mut self.proficiency[*damage_type as usize],
            StatType::Vs(damage_type) => &mut self.vs[*damage_type as usize],
        }
    }

    pub fn get_tracked_modifier_stats(&self, id: &ModifierId) -> Option<&HashSet<StatType>> {
        self.modifier_tracker.get(&id)
    }

    pub(crate) fn track_modifier(&mut self, modifier_id: ModifierId, stat_type: StatType) {
        self.modifier_tracker
            .entry(modifier_id)
            .or_insert_with(HashSet::new)
            .insert(stat_type);
    }

    pub(crate) fn untrack_modifier(
        &mut self,
        modifier_id: &ModifierId,
    ) -> Option<HashSet<StatType>> {
        self.modifier_tracker.remove(modifier_id)
    }

    pub(crate) fn untrack_modifier_stat(&mut self, modifier_id: &ModifierId, stat_type: &StatType) {
        if let Some(set) = self.modifier_tracker.get_mut(modifier_id) {
            set.remove(stat_type);
        }
    }
}

pub type DamageTypeArray = [Stat; DAMAGE_TYPE_COUNT];
