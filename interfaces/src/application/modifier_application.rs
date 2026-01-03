use model::{combatant::Combatant, stat::modifier::Modifier};

pub trait ModifierApplication {
    fn add_stat_modifier(&self, combatant: &mut Combatant, modifier: Modifier);
}
