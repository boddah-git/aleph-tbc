use interfaces::{
    application::resource_application::ResourceApplication,
    domain::resource_domain::ResourceDomain, error::damage_error::ResourceError,
};
use log::{debug, info, trace, warn};
use model::{combatant::Combatant, damage::DamageData};

pub struct ResourceApplicationImpl<D: ResourceDomain> {
    resource_domain: D,
}

impl<D: ResourceDomain> ResourceApplicationImpl<D> {
    pub fn new(resource_domain: D) -> Self {
        Self { resource_domain }
    }

    fn validate_combatants(target: &Combatant, caster: &Combatant) -> Result<(), ResourceError> {
        trace!(
            "validate_combatants: target.get_id()={} target_alive={} caster.get_id()={} caster_alive={}",
            target.get_id(),
            target.is_alive(),
            caster.get_id(),
            caster.is_alive()
        );

        if !target.is_alive() {
            warn!(
                "validate_combatants: target {} is not alive",
                target.get_id()
            );
            return Err(ResourceError::DeadTargetError);
        }

        if !caster.is_alive() {
            warn!(
                "validate_combatants: caster {} is not alive",
                caster.get_id()
            );
            return Err(ResourceError::DeadCasterError);
        }

        trace!(
            "validate_combatants: ok for target {} and caster {}",
            target.get_id(),
            caster.get_id()
        );

        Ok(())
    }

    fn validate_combatant(target: &Combatant) -> Result<(), ResourceError> {
        trace!(
            "validate_combatant: target.get_id()={} alive={}",
            target.get_id(),
            target.is_alive()
        );

        if !target.is_alive() {
            warn!(
                "validate_combatant: target {} is not alive",
                target.get_id()
            );
            return Err(ResourceError::DeadTargetError);
        }

        trace!("validate_combatant: ok for target {}", target.get_id());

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
        trace!(
            "damage: entry target.get_id()={} caster.get_id()={} damage={:?}",
            target.get_id(),
            caster.get_id(),
            damage_data
        );

        Self::validate_combatants(target, caster)?;

        self.resource_domain.damage(target, caster, damage_data);

        debug!(
            "damage: applied to target.get_id()={} new_hp={}",
            target.get_id(),
            target.get_current_hp()
        );

        Ok(())
    }

    fn heal(
        &self,
        target: &mut model::combatant::Combatant,
        caster: &model::combatant::Combatant,
        heal_data: &model::damage::DamageData,
    ) -> Result<(), ResourceError> {
        trace!(
            "heal: entry target.get_id()={} caster.get_id()={} heal={:?}",
            target.get_id(),
            caster.get_id(),
            heal_data
        );

        Self::validate_combatants(target, caster)?;

        self.resource_domain.heal(target, caster, heal_data);

        debug!(
            "heal: applied to target.get_id()={} new_hp={}",
            target.get_id(),
            target.get_current_hp()
        );

        Ok(())
    }

    fn consume_sp(
        &self,
        target: &mut model::combatant::Combatant,
        sp: model::combat_stats::SP,
    ) -> Result<(), ResourceError> {
        trace!(
            "consume_sp: entry target.get_id()={} sp={}",
            target.get_id(),
            sp
        );

        Self::validate_combatant(target)?;

        self.resource_domain.consume_sp(target, sp);

        debug!(
            "consume_sp: target.get_id()={} new_sp={}",
            target.get_id(),
            target.get_current_sp()
        );

        Ok(())
    }

    fn consume_pose(
        &self,
        target: &mut Combatant,
        poise: model::combat_stats::Poise,
    ) -> Result<(), ResourceError> {
        trace!(
            "consume_pose: entry target.get_id()={} poise={}",
            target.get_id(),
            poise
        );

        Self::validate_combatant(target)?;

        self.resource_domain.consume_pose(target, poise);

        debug!(
            "consume_pose: target.get_id()={} new_poise={}",
            target.get_id(),
            target.get_current_poise()
        );

        Ok(())
    }

    fn restore_sp(
        &self,
        target: &mut Combatant,
        sp: model::combat_stats::SP,
    ) -> Result<(), ResourceError> {
        trace!(
            "restore_sp: entry target.get_id()={} sp={}",
            target.get_id(),
            sp
        );

        Self::validate_combatant(target)?;

        self.resource_domain.restore_sp(target, sp);

        debug!(
            "restore_sp: target.get_id()={} new_sp={}",
            target.get_id(),
            target.get_current_sp()
        );

        Ok(())
    }

    fn restore_poise(
        &self,
        target: &mut Combatant,
        poise: model::combat_stats::Poise,
    ) -> Result<(), ResourceError> {
        trace!(
            "restore_poise: entry target.get_id()={} poise={}",
            target.get_id(),
            poise
        );

        Self::validate_combatant(target)?;

        self.resource_domain.restore_poise(target, poise);

        debug!(
            "restore_poise: target.get_id()={} new_poise={}",
            target.get_id(),
            target.get_current_poise()
        );

        Ok(())
    }

    fn revive(&self, target: &mut Combatant) -> Result<(), ResourceError> {
        trace!(
            "revive: entry target.get_id()={} alive={}",
            target.get_id(),
            target.is_alive()
        );

        if target.is_alive() {
            warn!(
                "revive: attempted to revive alive combatant {}",
                target.get_id()
            );
            return Err(ResourceError::ReviveAliveCombatantError);
        };

        self.resource_domain.revive(target);

        info!(
            "revive: revived target.get_id()={} new_hp={}",
            target.get_id(),
            target.get_current_hp()
        );

        Ok(())
    }

    fn reset_sp(&self, target: &mut Combatant) -> Result<(), ResourceError> {
        trace!("reset_sp: entry target.get_id()={}", target.get_id());

        Self::validate_combatant(target)?;

        self.resource_domain.reset_sp(target);

        debug!(
            "reset_sp: target.get_id()={} new_sp={}",
            target.get_id(),
            target.get_current_sp()
        );

        Ok(())
    }

    fn reset_poise(&self, target: &mut Combatant) -> Result<(), ResourceError> {
        trace!("reset_poise: entry target.get_id()={}", target.get_id());

        Self::validate_combatant(target)?;

        self.resource_domain.reset_poise(target);

        debug!(
            "reset_poise: target.get_id()={} new_poise={}",
            target.get_id(),
            target.get_current_poise()
        );

        Ok(())
    }
}
