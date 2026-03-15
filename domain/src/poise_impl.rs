use interfaces::domain::resource_domain::ResourceDomain;
use model::{combat_stats::Poise, combatant::Combatant, enums::stat_type::StatType};

pub struct BalanceDomain;

impl ResourceDomain for BalanceDomain {
    type Value = Poise;

    fn consume(&self, target: &mut Combatant, value: Self::Value) -> Self::Value {
        let old = target.get_current_poise();
        let new = (old - value).max(0.0);
        target.set_current_poise(new);

        old - new
    }

    fn restore(&self, target: &mut Combatant, value: Self::Value) -> Self::Value {
        let old = target.get_current_poise();
        let max = target.get_stat(StatType::MaxPoise) as Poise;

        let new = old + value.min(max);
        target.set_current_poise(new);

        new - old
    }

    fn reset(&self, target: &mut Combatant) -> Self::Value {
        let old = target.get_current_poise();
        let max = target.get_stat(StatType::MaxPoise) as Poise;
        target.set_current_poise(max);

        max - old
    }
}
