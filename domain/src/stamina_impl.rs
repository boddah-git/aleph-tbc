use std::cmp::min;

use interfaces::domain::resource_domain::ResourceDomain;
use model::{combat_stats::SP, combatant::Combatant, enums::stat_type::StatType};

pub struct StaminaDomain;

impl ResourceDomain for StaminaDomain {
    type Value = SP;

    fn consume(&self, target: &mut Combatant, value: Self::Value) -> Self::Value {
        let old = target.get_current_sp();
        let new = old.saturating_sub(value);
        target.set_current_sp(new);

        old.saturating_sub(new)
    }

    fn restore(&self, target: &mut Combatant, value: Self::Value) -> Self::Value {
        let old = target.get_current_sp();
        let max = target.get_stat(StatType::MaxSp) as SP;

        let new = min(old.saturating_add(value), max);
        target.set_current_sp(new);

        new.saturating_sub(old)
    }

    fn reset(&self, target: &mut Combatant) -> Self::Value {
        let old = target.get_current_sp();
        let max = target.get_stat(StatType::MaxSp) as SP;
        target.set_current_sp(max);

        max.saturating_sub(old)
    }
}
