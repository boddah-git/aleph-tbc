use model::{combatant::Combatant, stat_modifier::StatModifier};

pub trait ModifierApplication {
    fn add_stat_modifier(&self, combatant: &mut Combatant, modifier: &StatModifier);
}
