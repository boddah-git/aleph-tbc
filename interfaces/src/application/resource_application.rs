use model::{
    combat_stats::{Poise, SP},
    combatant::Combatant,
    damage::DamageData,
};

use crate::error::damage_error::ResourceError;

pub trait ResourceApplication {
    fn damage(
        &self,
        target: &mut Combatant,
        caster: &Combatant,
        damage_data: &DamageData,
    ) -> Result<(), ResourceError>;

    fn heal(
        &self,
        target: &mut Combatant,
        caster: &Combatant,
        heal_data: &DamageData,
    ) -> Result<(), ResourceError>;

    fn consume_sp(&self, target: &mut Combatant, sp: SP) -> Result<(), ResourceError>;
    fn consume_pose(&self, target: &mut Combatant, poise: Poise) -> Result<(), ResourceError>;

    fn restore_sp(&self, target: &mut Combatant, sp: SP) -> Result<(), ResourceError>;
    fn restore_poise(&self, target: &mut Combatant, poise: Poise) -> Result<(), ResourceError>;

    fn revive(&self, target: &mut Combatant) -> Result<(), ResourceError>;
    fn reset_sp(&self, target: &mut Combatant) -> Result<(), ResourceError>;
    fn reset_poise(&self, target: &mut Combatant) -> Result<(), ResourceError>;
}
