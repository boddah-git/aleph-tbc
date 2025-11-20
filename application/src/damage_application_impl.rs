use interfaces::application::damage_application::DamageApplication;

pub struct DamageApplicationImpl;

impl DamageApplication for DamageApplicationImpl {
    fn damage(
        target: &mut model::combatant::Combatant,
        caster: &model::combatant::Combatant,
        damage_data: &model::damage::DamageData,
    ) {
        todo!()
    }

    fn heal(
        target: &mut model::combatant::Combatant,
        caster: &model::combatant::Combatant,
        heal_data: &model::damage::DamageData,
    ) {
        todo!()
    }

    fn consume_sp(target: &mut model::combatant::Combatant, sp: model::combat_stats::SP) {
        todo!()
    }
}
