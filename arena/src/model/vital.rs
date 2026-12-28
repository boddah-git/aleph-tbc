use aleph_core::ids::{CombatantId, VitalId};
use vital::{
    event::{VitalConsumed, VitalDepleted, VitalRestored},
    interface::VitalDomain,
    model::VitalValue,
};

use crate::{
    error::{ArenaError, ArenaResult},
    model::Arena,
};

impl Arena {
    pub fn vital(&self, target: CombatantId, vital: VitalId) -> ArenaResult<VitalValue> {
        let domain = self
            .vitals
            .get(usize::from(vital))
            .ok_or(ArenaError::UnknownVital(vital))?;
        Ok(domain.get(target)?)
    }

    pub fn consume_vital(
        &mut self,
        target: CombatantId,
        vital: VitalId,
        amount: VitalValue,
    ) -> ArenaResult<VitalValue> {
        self.change_vital(target, vital, |domain| {
            domain.consume(target, amount).map(drop)
        })
    }

    pub fn restore_vital(
        &mut self,
        target: CombatantId,
        vital: VitalId,
        amount: VitalValue,
    ) -> ArenaResult<VitalValue> {
        self.change_vital(target, vital, |domain| {
            domain.restore(target, amount).map(drop)
        })
    }

    pub fn set_vital(
        &mut self,
        target: CombatantId,
        vital: VitalId,
        value: VitalValue,
    ) -> ArenaResult<VitalValue> {
        self.change_vital(target, vital, |domain| domain.set(target, value))
    }

    fn change_vital(
        &mut self,
        target: CombatantId,
        vital_id: VitalId,
        change: impl FnOnce(&mut dyn VitalDomain) -> Result<(), vital::error::VitalError>,
    ) -> ArenaResult<VitalValue> {
        let domain = self
            .vitals
            .get_mut(usize::from(vital_id))
            .ok_or(ArenaError::UnknownVital(vital_id))?;
        let old_value = domain.get(target)?;
        change(domain.as_mut())?;
        let new_value = domain.get(target)?;
        let depleted = old_value > 0.0 && domain.is_depleted(target)?;

        if new_value < old_value {
            self.emit(VitalConsumed {
                vital_id,
                combatant_id: target,
                old_value,
                new_value,
            })?;
        } else if new_value > old_value {
            self.emit(VitalRestored {
                vital_id,
                combatant_id: target,
                old_value,
                new_value,
            })?;
        }
        if depleted {
            self.emit(VitalDepleted {
                vital_id,
                combatant_id: target,
            })?;
        }

        Ok(new_value)
    }
}
