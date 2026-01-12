use std::cmp::{max, min};

use interfaces::domain::resource_domain::ResourceDomain;
use model::{
    combat_stats::{HP, Poise, SP},
    combatant::Combatant,
    enums::stat_type::StatType,
};

/// Domain for damage calculations
pub struct ResourceDomainImpl;

impl ResourceDomain for ResourceDomainImpl {
    fn consume_hp(&self, target: &mut Combatant, hp: HP) {
        let current_hp = target.get_current_hp();

        let val = max(current_hp - hp, 0);

        target.set_current_hp(val);
    }

    fn restore_hp(&self, target: &mut Combatant, hp: HP) {
        let current_hp = target.get_current_hp();
        let max_hp = target.get_stat(StatType::MaxHp) as HP;

        let val = min(max_hp, current_hp + hp);

        target.set_current_hp(val);
    }

    fn reset_hp(&self, target: &mut Combatant) {
        target.set_current_hp(target.get_stat(StatType::MaxHp) as HP);
    }

    fn consume_sp(&self, target: &mut Combatant, sp: SP) {
        let current_sp = target.get_current_sp();
        let val = (current_sp - sp).max(0);

        target.set_current_sp(val);
    }

    fn restore_sp(&self, target: &mut Combatant, sp: SP) {
        let current_sp = target.get_current_sp();
        let max_sp = target.get_stat(StatType::MaxSp) as HP;

        let val = min(max_sp, current_sp + sp);

        target.set_current_sp(val);
    }

    fn reset_sp(&self, target: &mut Combatant) {
        target.set_current_sp(target.get_stat(StatType::MaxSp) as SP);
    }

    fn consume_poise(&self, target: &mut Combatant, poise: Poise) {
        let current_poise = target.get_current_poise();

        let val = (current_poise - poise).max(0.0);

        target.set_current_poise(val);
    }

    fn restore_poise(&self, target: &mut Combatant, poise: Poise) {
        let current_poise = target.get_current_poise();
        let max_poise = target.get_stat(StatType::MaxPoise);

        let val = max_poise.min(current_poise + poise);

        target.set_current_poise(val);
    }

    fn reset_poise(&self, target: &mut Combatant) {
        target.set_current_poise(target.get_stat(StatType::MaxPoise));
    }
}
