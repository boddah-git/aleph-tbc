use model::{combatant::Combatant, vitals::{Vital, VitalId}};

pub trait ResourceBehaviour {
    fn consume(&self, target: &mut Combatant, vital_id: VitalId, value: Vital) -> Vital;
    fn restore(&self, target: &mut Combatant, vital_id: VitalId, value: Vital) -> Vital;
    fn reset(&self, target: &mut Combatant, vital_id: VitalId) -> Vital;
}
