use model::{
    combat_stats::{Poise, SP},
    combatant::Combatant,
    damage::DamageData,
};

pub trait ResourceDomain {
    fn damage(&self, target: &mut Combatant, caster: &Combatant, damage_data: &DamageData);
    fn heal(&self, target: &mut Combatant, caster: &Combatant, heal_data: &DamageData);

    fn consume_sp(&self, target: &mut Combatant, sp: SP);
    fn consume_pose(&self, target: &mut Combatant, poise: Poise);

    fn restore_sp(&self, target: &mut Combatant, sp: SP);
    fn restore_poise(&self, target: &mut Combatant, poise: Poise);

    fn revive(&self, target: &mut Combatant);
    fn reset_sp(&self, target: &mut Combatant);
    fn reset_poise(&self, target: &mut Combatant);
}
