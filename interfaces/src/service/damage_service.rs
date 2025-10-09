use model::{combatant::Combatant, damage::DamageData};

pub trait DamageService {
    fn damage(target: &mut Combatant, caster: &Combatant, damage_data: &DamageData);
    fn heal(target: &mut Combatant, caster: &Combatant, heal_data: &DamageData);
}
