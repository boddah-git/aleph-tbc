use model::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::modifier::{Modifier, ModifierId},
};

pub trait ModifierDomain {
    fn add_stat_modifier(
        &self,
        combatant: &mut Combatant,
        identifier: ModifierId,
        stat: StatType,
        modifier: Modifier,
    );

    fn remove_modifier(&self, combatant: &mut Combatant, id: &ModifierId);
    fn remove_modifier_stacks(&self, combatant: &mut Combatant, id: &ModifierId, stacks: usize);

    fn remove_stat_modifier(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        stat_type: &StatType,
    );
    fn remove_stat_modifier_stacks(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        stat_type: &StatType,
        stacks: usize,
    );
}
