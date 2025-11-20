use interfaces::{
    application::modifier_application::ModifierApplication, domain::modifier_domain::ModifierDomain,
};

pub struct ModifierApplicationImpl<M: ModifierDomain> {
    modifier_domain: M,
}

impl<M: ModifierDomain> ModifierApplication for ModifierApplicationImpl<M> {
    fn add_stat_modifier(
        &self,
        combatant: &mut model::combatant::Combatant,
        modifier: &model::stat_modifier::StatModifier,
    ) {
        self.modifier_domain.add_stat_modifier(combatant, modifier);
    }
}
