use interfaces::{
    application::modifier_application::ModifierApplication, domain::modifier_domain::ModifierDomain,
};
use model::{combatant::Combatant, stat_modifier::StatModifier};

pub struct ModifierApplicationImpl<M: ModifierDomain> {
    modifier_domain: M,
}

impl<M: ModifierDomain> ModifierApplication for ModifierApplicationImpl<M> {
    fn add_stat_modifier(&self, combatant: &mut Combatant, modifier: &StatModifier) {
        self.modifier_domain.add_stat_modifier(combatant, modifier);
    }
}
