use model::{combatant::Combatant, vitals::Vital};

use crate::error::vital_error::VitalResult;

pub trait VitalApplication {
    fn get(
        &self,
        combatant: &Combatant,
    ) -> VitalResult<Vital>;

    fn set(
        &self,
        combatant: &mut Combatant,
        value: Vital,
    ) -> VitalResult<()>;

    fn consume(
        &self,
        combatant: &mut Combatant,
        value: Vital,
    ) -> VitalResult<Vital>;

    fn restore(
        &self,
        combatant: &mut Combatant,
        value: Vital,
    ) -> VitalResult<Vital>;

    fn is_depleted(
        &self,
        combatant: &Combatant
    ) -> VitalResult<bool>;
}