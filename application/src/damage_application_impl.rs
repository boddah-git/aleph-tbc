use interfaces::{
    application::damage_application::DamageApplication, domain::damage_domain::DamageDomain,
};

pub struct DamageApplicationImpl<D: DamageDomain> {
    damage_domain: D,
}

impl<D: DamageDomain> DamageApplication for DamageApplicationImpl<D> {
    fn damage(
        &self,
        target: &mut model::combatant::Combatant,
        caster: &model::combatant::Combatant,
        damage_data: &model::damage::DamageData,
    ) {
        self.damage_domain.damage(target, caster, damage_data);
    }

    fn heal(
        &self,
        target: &mut model::combatant::Combatant,
        caster: &model::combatant::Combatant,
        heal_data: &model::damage::DamageData,
    ) {
        self.damage_domain.heal(target, caster, heal_data);
    }

    fn consume_sp(&self, target: &mut model::combatant::Combatant, sp: model::combat_stats::SP) {
        self.damage_domain.consume_sp(target, sp);
    }
}
