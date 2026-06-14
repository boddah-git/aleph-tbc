use model::{
    combatant::Combatant,
    enums::stat_type::StatType,
    stat::modifier::{Modifier, ModifierId},
};

use crate::error::stat_error::StatResult;

pub trait StatApplication {
    fn add_stat_modifier(
        &self,
        combatant: &mut Combatant,
        modifier: Modifier,
    ) -> StatResult<ModifierId>;

    fn remove_stat_modifier(
        &self,
        combatant: &mut Combatant,
        stat_type: StatType,
    ) -> StatResult<()>;
}
