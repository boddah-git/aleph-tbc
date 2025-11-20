use model::{combat_stats::SP, combatant::Combatant, damage::DamageData};

pub trait DamageApplication {
    fn damage(target: &mut Combatant, caster: &Combatant, damage_data: &DamageData);
    fn heal(target: &mut Combatant, caster: &Combatant, heal_data: &DamageData);
    fn consume_sp(target: &mut Combatant, sp: SP);
}
