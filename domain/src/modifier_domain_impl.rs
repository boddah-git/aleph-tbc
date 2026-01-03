use interfaces::domain::modifier_domain::ModifierDomain;
use model::{combatant::Combatant, stat::modifier::Modifier};

pub struct ModifierDomainImpl;

impl ModifierDomain for ModifierDomainImpl {
    fn add_stat_modifier(
        &self,
        combatant: &mut Combatant,
        stat: model::enums::stat_type::StatType,
        modifier: Modifier,
    ) {
        todo!()
    }
}
