use model::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::modifier::{Modifier, ModifierId},
};

pub enum RemovalAmount {
    All,
    Count(usize),
}

pub enum RemovalScope {
    All,
    Stat(StatType),
}

pub trait ModifierDomain {
    /// Add a stat modifier to a combatant. If said combatant already has said modifier, it will either add to the stack count or reset it.
    fn add_stat_modifier(
        &self,
        combatant: &mut Combatant,
        identifier: ModifierId,
        stat: StatType,
        modifier: Modifier,
    );

    fn remove_modifier(
        &self,
        combatant: &mut Combatant,
        id: &ModifierId,
        scope: RemovalScope,
        amount: RemovalAmount,
    );
}
