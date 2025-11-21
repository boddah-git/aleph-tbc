use interfaces::{
    application::resource_application::ResourceApplication,
    domain::resource_domain::ResourceDomain, error::damage_error::ResourceError,
};
use model::{combatant::Combatant, damage::DamageData};

pub struct ResourceApplicationImpl<D: ResourceDomain> {
    resource_domain: D,
}

impl<D: ResourceDomain> ResourceApplicationImpl<D> {
    fn validate_combatants(target: &Combatant, caster: &Combatant) -> Result<(), ResourceError> {
        if !target.is_alive() {
            return Err(ResourceError::DeadTargetError);
        }

        if !caster.is_alive() {
            return Err(ResourceError::DeadCasterError);
        }

        Ok(())
    }

    fn validate_combatant(target: &Combatant) -> Result<(), ResourceError> {
        if !target.is_alive() {
            return Err(ResourceError::DeadTargetError);
        }

        Ok(())
    }
}

impl<D: ResourceDomain> ResourceApplication for ResourceApplicationImpl<D> {
    fn damage(
        &self,
        target: &mut Combatant,
        caster: &Combatant,
        damage_data: &DamageData,
    ) -> Result<(), ResourceError> {
        Self::validate_combatants(caster, target)?;

        self.resource_domain.damage(target, caster, damage_data);
        Ok(())
    }

    fn heal(
        &self,
        target: &mut model::combatant::Combatant,
        caster: &model::combatant::Combatant,
        heal_data: &model::damage::DamageData,
    ) -> Result<(), ResourceError> {
        Self::validate_combatants(target, caster)?;

        self.resource_domain.heal(target, caster, heal_data);
        Ok(())
    }

    fn consume_sp(
        &self,
        target: &mut model::combatant::Combatant,
        sp: model::combat_stats::SP,
    ) -> Result<(), ResourceError> {
        Self::validate_combatant(target)?;

        self.resource_domain.consume_sp(target, sp);
        Ok(())
    }

    fn consume_pose(
        &self,
        target: &mut Combatant,
        poise: model::combat_stats::Poise,
    ) -> Result<(), ResourceError> {
        Self::validate_combatant(target)?;

        self.resource_domain.consume_pose(target, poise);
        Ok(())
    }

    fn restore_sp(
        &self,
        target: &mut Combatant,
        sp: model::combat_stats::SP,
    ) -> Result<(), ResourceError> {
        Self::validate_combatant(target)?;

        self.resource_domain.restore_sp(target, sp);
        Ok(())
    }

    fn restore_poise(
        &self,
        target: &mut Combatant,
        poise: model::combat_stats::Poise,
    ) -> Result<(), ResourceError> {
        Self::validate_combatant(target)?;

        self.resource_domain.restore_poise(target, poise);
        Ok(())
    }

    fn revive(&self, target: &mut Combatant) -> Result<(), ResourceError> {
        if target.is_alive() {
            return Err(ResourceError::ReviveAliveCombatantError);
        };

        self.resource_domain.revive(target);
        Ok(())
    }

    fn reset_sp(&self, target: &mut Combatant) -> Result<(), ResourceError> {
        Self::validate_combatant(target)?;

        self.resource_domain.reset_sp(target);
        Ok(())
    }

    fn reset_poise(&self, target: &mut Combatant) -> Result<(), ResourceError> {
        Self::validate_combatant(target)?;

        self.resource_domain.reset_poise(target);
        Ok(())
    }
}
