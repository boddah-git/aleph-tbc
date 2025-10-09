use model::{combatant::Combatant, damage::DamageData};

pub trait DamageService {
    fn damage(target: Combatant, caster: &Combatant, damage_data: &DamageData);
}
