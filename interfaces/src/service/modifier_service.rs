use model::{
    combat_stats::{CastSpeed, HP, Load, Poise, SP, SkillSlots},
    combatant::Combatant,
    damage::DamageType,
};

pub trait ModifierService {
    fn modify_max_hp_linear(combatant: &mut Combatant, value: &HP);
    fn modify_max_hp_multiplicative(combatant: &mut Combatant, value: f32);

    fn modify_max_sp_linear(combatant: &mut Combatant, value: &SP);
    fn modify_max_sp_multiplicative(combatant: &mut Combatant, value: f32);

    fn modify_poise_linear(combatant: &mut Combatant, value: &Poise);
    fn modify_poise_multiplicative(combatant: &mut Combatant, value: f32);

    fn modify_load_linear(combatant: &mut Combatant, value: &Load);
    fn modify_load_multiplicative(combatant: &mut Combatant, value: f32);

    fn modify_skill_slots_linear(combatant: &mut Combatant, value: &SkillSlots);
    fn modify_skill_slots_multiplicative(combatant: &mut Combatant, value: f32);

    fn modify_cast_speed_linear(combatant: &mut Combatant, value: &CastSpeed);
    fn modify_cast_speed_multiplicative(combatant: &mut Combatant, value: f32);

    fn modify_proficiency_linear(
        combatant: &mut Combatant,
        damage_type: &DamageType,
        value: &SkillSlots,
    );
    fn modify_proficiency_multiplicative(
        combatant: &mut Combatant,
        damage_type: &DamageType,
        value: f32,
    );

    fn modify_vs_linear(combatant: &mut Combatant, damage_type: &DamageType, value: &SkillSlots);
    fn modify_vs_multiplicative(combatant: &mut Combatant, damage_type: &DamageType, value: f32);
}
