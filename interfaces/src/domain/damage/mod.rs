use model::{combatant::Combatant, damage::data::DamageData};

use crate::domain::damage::result::DamageResult;
pub mod result;

pub trait DamageDomain {
    fn calculate(
        target: &mut Combatant,
        source: Option<&Combatant>,
        data: DamageData,
    ) -> DamageResult;
}
