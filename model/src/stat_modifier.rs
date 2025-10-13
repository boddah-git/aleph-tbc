use crate::{
    combat_stats::{CastSpeed, HP, Load, Poise, SP, SkillSlots, TypeModifierArray},
    damage::{DAMAGE_TYPE_COUNT, DamageType},
};

pub struct StatModifier {
    max_hp_linear: HP,
    max_hp_multiplicative: f32,

    max_sp_linear: SP,
    max_sp_multiplicative: f32,

    max_poise_linear: Poise,
    max_poise_multiplicative: f32,

    max_load_linear: Load,
    max_load_multiplicative: f32,

    max_skill_slots_linear: SkillSlots,
    max_skill_slots_multiplicative: f32,

    max_cast_speed_linear: CastSpeed,
    max_cast_speed_multiplicative: f32,

    max_proficiency_linear: [f32; DAMAGE_TYPE_COUNT],
    max_proficiency_multiplicative: [f32; DAMAGE_TYPE_COUNT],

    max_vs_linear: [f32; DAMAGE_TYPE_COUNT],
    max_vs_multiplicative: [f32; DAMAGE_TYPE_COUNT],
}

impl StatModifier {
    pub fn new() -> Self {
        Self {
            max_hp_linear: 0,
            max_hp_multiplicative: 1.0,
            max_sp_linear: 0,
            max_sp_multiplicative: 1.0,
            max_poise_linear: 0.0,
            max_poise_multiplicative: 1.0,
            max_load_linear: 0.0,
            max_load_multiplicative: 1.0,
            max_skill_slots_linear: 0,
            max_skill_slots_multiplicative: 1.0,
            max_cast_speed_linear: 0,
            max_cast_speed_multiplicative: 1.0,
            max_proficiency_linear: [0.0; DAMAGE_TYPE_COUNT],
            max_proficiency_multiplicative: [1.0; DAMAGE_TYPE_COUNT],
            max_vs_linear: [0.0; DAMAGE_TYPE_COUNT],
            max_vs_multiplicative: [1.0; DAMAGE_TYPE_COUNT],
        }
    }

    // --- LINEAR SETTERS ---
    pub fn linear_hp(mut self, val: HP) -> Self {
        self.max_hp_linear = val;
        self
    }

    pub fn linear_sp(mut self, val: SP) -> Self {
        self.max_sp_linear = val;
        self
    }

    pub fn linear_poise(mut self, val: Poise) -> Self {
        self.max_poise_linear = val;
        self
    }

    pub fn linear_load(mut self, val: Load) -> Self {
        self.max_load_linear = val;
        self
    }

    pub fn linear_skill_slots(mut self, val: SkillSlots) -> Self {
        self.max_skill_slots_linear = val;
        self
    }

    pub fn linear_cast_speed(mut self, val: CastSpeed) -> Self {
        self.max_cast_speed_linear = val;
        self
    }

    pub fn linear_proficiency(mut self, damage_type: DamageType, val: f32) -> Self {
        self.max_proficiency_linear[damage_type as usize] = val;
        self
    }

    pub fn linear_vs(mut self, damage_type: DamageType, val: f32) -> Self {
        self.max_vs_linear[damage_type as usize] = val;
        self
    }

    // --- MULTIPLICATIVE SETTERS ---
    pub fn multiplicative_hp(mut self, val: f32) -> Self {
        self.max_hp_multiplicative = val;
        self
    }

    pub fn multiplicative_sp(mut self, val: f32) -> Self {
        self.max_sp_multiplicative = val;
        self
    }

    pub fn multiplicative_poise(mut self, val: f32) -> Self {
        self.max_poise_multiplicative = val;
        self
    }

    pub fn multiplicative_load(mut self, val: f32) -> Self {
        self.max_load_multiplicative = val;
        self
    }

    pub fn multiplicative_skill_slots(mut self, val: f32) -> Self {
        self.max_skill_slots_multiplicative = val;
        self
    }

    pub fn multiplicative_cast_speed(mut self, val: f32) -> Self {
        self.max_cast_speed_multiplicative = val;
        self
    }

    pub fn multiplicative_proficiency(mut self, damage_type: DamageType, val: f32) -> Self {
        self.max_proficiency_multiplicative[damage_type as usize] = val;
        self
    }

    pub fn multiplicative_vs(mut self, damage_type: DamageType, val: f32) -> Self {
        self.max_vs_multiplicative[damage_type as usize] = val;
        self
    }
}
