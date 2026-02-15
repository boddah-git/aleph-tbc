use model::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::modifier::{Modifier, ModifierId},
};

pub trait ModifierDomain {
    /// Add a stat modifier to a combatant. If said combatant already has said modifier, it will either add to the stack count or reset its stat count.
    fn add_stat_modifier(
        &self,
        combatant: &mut Combatant,
        identifier: ModifierId,
        stat: StatType,
        modifier: Modifier,
    );

    /// Completely remove a modifier based on its ID across all stats. Useful for effects with many buffs/nerfs.
    fn remove_modifier_group(&self, combatant: &mut Combatant, id: &ModifierId);

    /// Partially remove a modifier based on its ID across all stats. Useful for effects with many buffs/nerfs.
    fn remove_modifier_group_stacks(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        stacks: usize,
    );

    /// Completely remove a modifier based on its ID and StatType.
    fn remove_modifier(&self, combatant: &mut Combatant, id: &ModifierId, stat_type: &StatType);

    /// Partially remove a modifier based on its ID and StatType.
    fn remove_modifier_stacks(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        stat_type: &StatType,
        stacks: usize,
    );
}
