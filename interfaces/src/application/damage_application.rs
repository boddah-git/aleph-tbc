use model::{combat_stats::SP, combatant::Combatant, damage::DamageData};

pub trait DamageApplication {
    fn damage(&self, target: &mut Combatant, caster: &Combatant, damage_data: &DamageData);
    fn heal(&self, target: &mut Combatant, caster: &Combatant, heal_data: &DamageData);
    fn consume_sp(&self, target: &mut Combatant, sp: SP);
}
