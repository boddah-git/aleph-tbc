use std::cmp;

use interfaces::service::damage_service::DamageService;
use model::{
    combat_stats::HP,
    combatant::Combatant,
    damage::{DamageData, DamageType},
    event_data::{EventTriggerData, OnDealDamageData, OnHealData},
};

/// Domain service for damage calculations
pub struct DamageServiceImpl;

impl DamageService for DamageServiceImpl {
    fn damage(target: &mut Combatant, caster: &Combatant, damage_data: &DamageData) {
        let proficiency = match damage_data.damage_type {
            None => 1.0,
            Some(dt) => caster.stats.proficiency[dt as usize].calculate(),
        };

        let vs = target.stats.vs[DamageType::Support as usize].calculate();

        let absolute_damage =
            (damage_data.base_value * proficiency / (proficiency + vs)).round() as HP;

        let damage = target.current_hp.saturating_sub(absolute_damage);
        target.current_hp = damage;

        let _etd = EventTriggerData::OnDealDamage(OnDealDamageData {
            caster_id: (caster.id),
            target_id: (target.id),
            value: (damage),
        });
    }

    fn heal(target: &mut Combatant, caster: &Combatant, heal_data: &DamageData) {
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

        let _etd = EventTriggerData::OnHeal(OnHealData {
            healer_id: (caster.id),
            target_id: (target.id),
            value: (heal),
        });
    }

    fn consume_sp(target: &mut Combatant, sp: model::combat_stats::SP) {
        target.current_sp = target.current_sp.saturating_sub(sp);
    }
}
