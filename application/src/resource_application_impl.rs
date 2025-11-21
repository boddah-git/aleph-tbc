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
            "validate_combatants: target.id={} target_alive={} caster.id={} caster_alive={}",
            target.id,
            target.is_alive(),
            caster.id,
            caster.is_alive()
        );

        if !target.is_alive() {
            warn!("validate_combatants: target {} is not alive", target.id);
            return Err(ResourceError::DeadTargetError);
        }

        if !caster.is_alive() {
            warn!("validate_combatants: caster {} is not alive", caster.id);
            return Err(ResourceError::DeadCasterError);
        }

        trace!(
            "validate_combatants: ok for target {} and caster {}",
            target.id, caster.id
        );

        Ok(())
    }

    fn validate_combatant(target: &Combatant) -> Result<(), ResourceError> {
        trace!(
            "validate_combatant: target.id={} alive={}",
            target.id,
            target.is_alive()
        );

        if !target.is_alive() {
            warn!("validate_combatant: target {} is not alive", target.id);
            return Err(ResourceError::DeadTargetError);
        }

        trace!("validate_combatant: ok for target {}", target.id);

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
            "damage: entry target.id={} caster.id={} damage={:?}",
            target.id, caster.id, damage_data
        );

        Self::validate_combatants(target, caster)?;

        self.resource_domain.damage(target, caster, damage_data);

        debug!(
            "damage: applied to target.id={} new_hp={}",
            target.id, target.current_hp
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
            "heal: entry target.id={} caster.id={} heal={:?}",
            target.id, caster.id, heal_data
        );

        Self::validate_combatants(target, caster)?;

        self.resource_domain.heal(target, caster, heal_data);

        debug!(
            "heal: applied to target.id={} new_hp={}",
            target.id, target.current_hp
        );

        Ok(())
    }

    fn consume_sp(
        &self,
        target: &mut model::combatant::Combatant,
        sp: model::combat_stats::SP,
    ) -> Result<(), ResourceError> {
        trace!("consume_sp: entry target.id={} sp={}", target.id, sp);

        Self::validate_combatant(target)?;

        self.resource_domain.consume_sp(target, sp);

        debug!(
            "consume_sp: target.id={} new_sp={}",
            target.id, target.current_sp
        );

        Ok(())
    }

    fn consume_pose(
        &self,
        target: &mut Combatant,
        poise: model::combat_stats::Poise,
    ) -> Result<(), ResourceError> {
        trace!(
            "consume_pose: entry target.id={} poise={}",
            target.id, poise
        );

        Self::validate_combatant(target)?;

        self.resource_domain.consume_pose(target, poise);

        debug!(
            "consume_pose: target.id={} new_poise={}",
            target.id, target.current_poise
        );

        Ok(())
    }

    fn restore_sp(
        &self,
        target: &mut Combatant,
        sp: model::combat_stats::SP,
    ) -> Result<(), ResourceError> {
        trace!("restore_sp: entry target.id={} sp={}", target.id, sp);

        Self::validate_combatant(target)?;

        self.resource_domain.restore_sp(target, sp);

        debug!(
            "restore_sp: target.id={} new_sp={}",
            target.id, target.current_sp
        );

        Ok(())
    }

    fn restore_poise(
        &self,
        target: &mut Combatant,
        poise: model::combat_stats::Poise,
    ) -> Result<(), ResourceError> {
        trace!(
            "restore_poise: entry target.id={} poise={}",
            target.id, poise
        );

        Self::validate_combatant(target)?;

        self.resource_domain.restore_poise(target, poise);

        debug!(
            "restore_poise: target.id={} new_poise={}",
            target.id, target.current_poise
        );

        Ok(())
    }

    fn revive(&self, target: &mut Combatant) -> Result<(), ResourceError> {
        trace!(
            "revive: entry target.id={} alive={}",
            target.id,
            target.is_alive()
        );

        if target.is_alive() {
            warn!("revive: attempted to revive alive combatant {}", target.id);
            return Err(ResourceError::ReviveAliveCombatantError);
        };

        self.resource_domain.revive(target);

        info!(
            "revive: revived target.id={} new_hp={}",
            target.id, target.current_hp
        );

        Ok(())
    }

    fn reset_sp(&self, target: &mut Combatant) -> Result<(), ResourceError> {
        trace!("reset_sp: entry target.id={}", target.id);

        Self::validate_combatant(target)?;

        self.resource_domain.reset_sp(target);

        debug!(
            "reset_sp: target.id={} new_sp={}",
            target.id, target.current_sp
        );

        Ok(())
    }

    fn reset_poise(&self, target: &mut Combatant) -> Result<(), ResourceError> {
        trace!("reset_poise: entry target.id={}", target.id);

        Self::validate_combatant(target)?;

        self.resource_domain.reset_poise(target);

        debug!(
            "reset_poise: target.id={} new_poise={}",
            target.id, target.current_poise
        );

        Ok(())
    }
}
