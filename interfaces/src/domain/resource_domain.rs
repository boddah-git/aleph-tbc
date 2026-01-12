use model::{
    combat_stats::{HP, Poise, SP},
    combatant::Combatant,
};

pub trait ResourceDomain {
    fn consume_hp(&self, target: &mut Combatant, hp: HP);
    fn restore_hp(&self, target: &mut Combatant, hp: HP);
    fn reset_hp(&self, target: &mut Combatant);

    fn consume_sp(&self, target: &mut Combatant, sp: SP);
    fn consume_poise(&self, target: &mut Combatant, poise: Poise);
    fn reset_sp(&self, target: &mut Combatant);

    fn restore_sp(&self, target: &mut Combatant, sp: SP);
    fn restore_poise(&self, target: &mut Combatant, poise: Poise);
    fn reset_poise(&self, target: &mut Combatant);
}
