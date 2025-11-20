use std::cmp;

use interfaces::domain::modifier_domain::ModifierDomain;
use model::{combatant::Combatant, stat_modifier::StatModifier};

pub struct ModifierDomainImpl;

impl ModifierDomainImpl {
    fn modify_hp(combatant: &mut Combatant, modifier: &StatModifier) {
        combatant.stats.max_hp.add_linear(modifier.max_hp_linear);
        combatant
            .stats
            .max_hp
            .add_multiplier(modifier.max_hp_multiplicative);
        combatant.current_hp = cmp::min(combatant.stats.max_hp.calculate(), combatant.current_hp);
    }

    fn modify_sp(combatant: &mut Combatant, modifier: &StatModifier) {
        combatant.stats.max_sp.add_linear(modifier.max_sp_linear);
        combatant
            .stats
            .max_sp
            .add_multiplier(modifier.max_sp_multiplicative);
        combatant.current_sp = cmp::min(combatant.stats.max_sp.calculate(), combatant.current_sp);
    }

    fn modify_poise(combatant: &mut Combatant, modifier: &StatModifier) {
        combatant
            .stats
            .max_poise
            .add_linear(modifier.max_poise_linear);
        combatant
            .stats
            .max_poise
            .add_multiplier(modifier.max_poise_multiplicative);
        combatant.current_poise = combatant
            .current_poise
            .min(combatant.stats.max_poise.calculate());
    }

    fn modify_load(combatant: &mut Combatant, modifier: &StatModifier) {
        combatant.stats.load.add_linear(modifier.max_load_linear);
        combatant
            .stats
            .load
            .add_multiplier(modifier.max_load_multiplicative);
    }

    fn modify_skill_slots(combatant: &mut Combatant, modifier: &StatModifier) {
        combatant
            .stats
            .skill_slots
            .add_linear(modifier.skill_slots_linear);
        combatant
            .stats
            .skill_slots
            .add_multiplier(modifier.skill_slots_multiplicative);
    }

    fn modify_cast_speed(combatant: &mut Combatant, modifier: &StatModifier) {
        combatant
            .stats
            .cast_speed
            .add_linear(modifier.cast_speed_linear);
        combatant
            .stats
            .cast_speed
            .add_multiplier(modifier.cast_speed_multiplicative);
    }

    fn modify_proficiency(combatant: &mut Combatant, modifier: &StatModifier) {
        for ((stat, lin), mult) in combatant
            .stats
            .proficiency
            .iter_mut()
            .zip(modifier.proficiency_linear.iter())
            .zip(modifier.proficiency_multiplicative.iter())
        {
            stat.add_linear(*lin);
            stat.add_multiplier(*mult);
        }
    }

    fn modify_vs(combatant: &mut Combatant, modifier: &StatModifier) {
        for ((stat, lin), mult) in combatant
            .stats
            .vs
            .iter_mut()
            .zip(modifier.vs_linear.iter())
            .zip(modifier.vs_multiplicative.iter())
        {
            stat.add_linear(*lin);
            stat.add_multiplier(*mult);
        }
    }
}

impl ModifierDomain for ModifierDomainImpl {
    fn add_stat_modifier(
        &self,
        combatant: &mut model::combatant::Combatant,
        modifier: &model::stat_modifier::StatModifier,
    ) {
        Self::modify_hp(combatant, modifier);
        Self::modify_sp(combatant, modifier);
        Self::modify_poise(combatant, modifier);
        Self::modify_load(combatant, modifier);
        Self::modify_skill_slots(combatant, modifier);
        Self::modify_cast_speed(combatant, modifier);
        Self::modify_proficiency(combatant, modifier);
        Self::modify_vs(combatant, modifier);
    }
}
