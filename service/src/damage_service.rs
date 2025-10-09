use interfaces::service::damage_service::DamageService;
use model::{
    combat_stats::HP,
    combatant::Combatant,
    damage::DamageData,
    event_data::{EventTriggerData, OnDealDamageData},
};

/// Domain service for damage calculations
pub struct DamageServiceImpl;

impl DamageService for DamageServiceImpl {
    fn damage(target: &mut Combatant, caster: &Combatant, damage_data: &DamageData) {
        let proficiency = match damage_data.damage_type {
            None => 1.0,
            Some(dt) => caster.stats.proficiency[dt as usize].calculate(),
        };

        let vs = match damage_data.damage_type {
            None => 0.0,
            Some(dt) => target.stats.vs[dt as usize].calculate(),
        };

        let total_damage =
            (damage_data.base_value * proficiency / (proficiency + vs)).round() as HP;

        target.current_hp = target.current_hp.saturating_sub(total_damage);

        let _etd = EventTriggerData::OnDealDamage(OnDealDamageData {
            caster_id: (caster.id),
            target_id: (target.id),
            value: (total_damage),
        });
    }
}
