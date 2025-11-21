use std::cmp::{self, min};

use interfaces::domain::resource_domain::ResourceDomain;
use model::{
    combat_stats::{HP, Poise, SP},
    combatant::Combatant,
    damage::DamageData,
};

/// Domain for damage calculations
pub struct ResourceDomainImpl;

impl ResourceDomain for ResourceDomainImpl {
    fn damage(&self, target: &mut Combatant, caster: &Combatant, damage_data: &DamageData) {
        let proficiency = match damage_data.damage_type {
            None => 1.0,
            Some(dt) => caster.stats.proficiency[dt as usize].calculate(),
        };

        let vs = match damage_data.damage_type {
            None => 1.0,
            Some(dt) => target.stats.vs[dt as usize].calculate(),
        };

        let absolute_damage =
            (damage_data.base_value * proficiency / (proficiency + vs)).round() as HP;

        let damage = target.current_hp.saturating_sub(absolute_damage);
        target.current_hp = damage;
    }

    fn heal(&self, target: &mut Combatant, caster: &Combatant, heal_data: &DamageData) {
        let proficiency = match heal_data.damage_type {
            None => 1.0,
            Some(dt) => caster.stats.proficiency[dt as usize].calculate(),
        };

        let vs = match heal_data.damage_type {
            None => 0.0,
            Some(dt) => target.stats.vs[dt as usize].calculate(),
        };

        let absolute_heal = (heal_data.base_value * proficiency / (proficiency + vs)).round() as HP;

        let heal = cmp::min(
            target.max_hp(),
            target.current_hp.saturating_add(absolute_heal),
        );
        target.current_hp = heal;
    }

    fn consume_sp(&self, target: &mut Combatant, sp: SP) {
        target.current_sp = target.current_sp.saturating_sub(sp);
    }

    fn consume_pose(&self, target: &mut Combatant, poise: Poise) {
        target.current_poise -= poise;
    }

    fn restore_sp(&self, target: &mut Combatant, sp: SP) {
        target.current_sp = min(target.current_sp + sp, target.max_sp());
    }

    fn restore_poise(&self, target: &mut Combatant, poise: Poise) {
        target.current_poise = target.max_poise().min(target.current_poise + poise);
    }

    fn revive(&self, target: &mut Combatant) {
        target.current_hp = 1;
    }

    fn reset_sp(&self, target: &mut Combatant) {
        target.current_sp = target.max_sp();
    }

    fn reset_poise(&self, target: &mut Combatant) {
        target.current_poise = target.max_poise();
    }
}
