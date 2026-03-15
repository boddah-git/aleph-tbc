use std::cmp::min;

use interfaces::domain::resource_domain::ResourceDomain;
use model::{combat_stats::HP, combatant::Combatant, enums::stat_type::StatType};

/// Domain for damage calculations
pub struct HealthDomain;

impl ResourceDomain for HealthDomain {
    type Value = HP;

    fn consume(&self, target: &mut Combatant, value: Self::Value) -> Self::Value {
        let old = target.get_current_hp();
        let new = old.saturating_sub(value);
        target.set_current_hp(new);

        old.saturating_sub(new)
    }

    fn restore(&self, target: &mut Combatant, value: Self::Value) -> Self::Value {
        let old = target.get_current_hp();
        let max = target.get_stat(StatType::MaxHp) as HP;

        let new = min(old.saturating_add(value), max);
        target.set_current_hp(new);

        new.saturating_sub(old)
    }

    fn reset(&self, target: &mut Combatant) -> Self::Value {
        let old = target.get_current_hp();
        let max = target.get_stat(StatType::MaxHp) as HP;
        target.set_current_hp(max);

        max.saturating_sub(old)
    }
}
