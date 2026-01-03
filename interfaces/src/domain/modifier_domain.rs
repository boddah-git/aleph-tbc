use model::{combatant::Combatant, enums::stat_type::StatType, stat::modifier::Modifier};

pub trait ModifierDomain {
    fn add_stat_modifier(&self, combatant: &mut Combatant, stat: StatType, modifier: Modifier);
}
