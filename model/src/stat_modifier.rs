use crate::{
    combat_stats::{CastSpeed, HP, Load, Poise, SP, SkillSlots},
    damage::{DAMAGE_TYPE_COUNT, DamageType},
};

pub struct StatModifier {
    pub max_hp_linear: HP,
    pub max_hp_multiplicative: f32,

    pub max_sp_linear: SP,
    pub max_sp_multiplicative: f32,

    pub max_poise_linear: Poise,
    pub max_poise_multiplicative: f32,

    pub max_load_linear: Load,
    pub max_load_multiplicative: f32,

    pub skill_slots_linear: SkillSlots,
    pub skill_slots_multiplicative: f32,

    pub cast_speed_linear: CastSpeed,
    pub cast_speed_multiplicative: f32,

    pub proficiency_linear: [f32; DAMAGE_TYPE_COUNT],
    pub proficiency_multiplicative: [f32; DAMAGE_TYPE_COUNT],

    pub vs_linear: [f32; DAMAGE_TYPE_COUNT],
    pub vs_multiplicative: [f32; DAMAGE_TYPE_COUNT],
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
            skill_slots_linear: 0,
            skill_slots_multiplicative: 1.0,
            cast_speed_linear: 0,
            cast_speed_multiplicative: 1.0,
            proficiency_linear: [0.0; DAMAGE_TYPE_COUNT],
            proficiency_multiplicative: [1.0; DAMAGE_TYPE_COUNT],
            vs_linear: [0.0; DAMAGE_TYPE_COUNT],
            vs_multiplicative: [1.0; DAMAGE_TYPE_COUNT],
        }
    }

    // --- LINEAR SETTERS ---
    pub fn with_linear_hp(mut self, val: HP) -> Self {
        self.max_hp_linear = val;
        self
    }

    pub fn with_linear_sp(mut self, val: SP) -> Self {
        self.max_sp_linear = val;
        self
    }

    pub fn with_linear_poise(mut self, val: Poise) -> Self {
        self.max_poise_linear = val;
        self
    }

    pub fn with_linear_load(mut self, val: Load) -> Self {
        self.max_load_linear = val;
        self
    }

    pub fn with_linear_skill_slots(mut self, val: SkillSlots) -> Self {
        self.skill_slots_linear = val;
        self
    }

    pub fn with_linear_cast_speed(mut self, val: CastSpeed) -> Self {
        self.cast_speed_linear = val;
        self
    }

    pub fn with_linear_proficiency(mut self, damage_type: DamageType, val: f32) -> Self {
        self.proficiency_linear[damage_type as usize] = val;
        self
    }

    pub fn with_linear_vs(mut self, damage_type: DamageType, val: f32) -> Self {
        self.vs_linear[damage_type as usize] = val;
        self
    }

    // --- MULTIPLICATIVE SETTERS ---
    pub fn with_multiplicative_hp(mut self, val: f32) -> Self {
        self.max_hp_multiplicative = val;
        self
    }

    pub fn with_multiplicative_sp(mut self, val: f32) -> Self {
        self.max_sp_multiplicative = val;
        self
    }

    pub fn with_multiplicative_poise(mut self, val: f32) -> Self {
        self.max_poise_multiplicative = val;
        self
    }

    pub fn with_multiplicative_load(mut self, val: f32) -> Self {
        self.max_load_multiplicative = val;
        self
    }

    pub fn with_multiplicative_skill_slots(mut self, val: f32) -> Self {
        self.skill_slots_multiplicative = val;
        self
    }

    pub fn with_multiplicative_cast_speed(mut self, val: f32) -> Self {
        self.cast_speed_multiplicative = val;
        self
    }

    pub fn with_multiplicative_proficiency(mut self, damage_type: DamageType, val: f32) -> Self {
        self.proficiency_multiplicative[damage_type as usize] = val;
        self
    }

    pub fn with_multiplicative_vs(mut self, damage_type: DamageType, val: f32) -> Self {
        self.vs_multiplicative[damage_type as usize] = val;
        self
    }
}
