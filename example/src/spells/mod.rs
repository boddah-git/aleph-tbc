//! Spells are plain types of the game. They only need the arena's API.

pub mod attacks;

pub use attacks::{Attack, Category, EMBER, TACKLE, WATER_GUN, attack};

use aleph_core::ids::{CombatantId, SpellId};
use anyhow::Result;
use arena::error::ArenaError;
use stat::{
    error::StatError,
    model::modifier::{ModifierDefinition, ModifierId, ModifierType},
};

use crate::{effects, events::BoostFailed, game::Game};

pub trait Spell {
    fn id(&self) -> SpellId;
    fn name(&self) -> &'static str;

    fn target(&self, game: &Game, caster: CombatantId) -> CombatantId {
        game.opponent_of(caster)
    }

    fn cast(&self, game: &mut Game, caster: CombatantId, target: CombatantId) -> Result<()>;
}

/// Raises the caster's Attack by half, up to three times.
pub struct SwordsDance;

const SWORDS_DANCE_BOOST: ModifierId = 1;

impl Spell for SwordsDance {
    fn id(&self) -> SpellId {
        4
    }

    fn name(&self) -> &'static str {
        "Swords Dance"
    }

    fn target(&self, _: &Game, caster: CombatantId) -> CombatantId {
        caster
    }

    fn cast(&self, game: &mut Game, caster: CombatantId, _: CombatantId) -> Result<()> {
        let attack = game.stats.attack;
        let boost = ModifierDefinition::builder(ModifierType::Multiplicative(1.5))
            .max_stacks(3)
            .build();

        let result = match game
            .arena
            .add_modifier(caster, attack, SWORDS_DANCE_BOOST, boost)
        {
            Err(ArenaError::Stat(StatError::ModifierAlreadyPresent(id))) => game
                .arena
                .add_modifier_stacks(caster, attack, id, 1)
                .map(drop),
            other => other,
        };

        match result {
            Err(ArenaError::Stat(StatError::MaxStacksReached(_))) => {
                game.arena.emit(BoostFailed { target: caster })?;
            }
            other => other?,
        }
        Ok(())
    }
}

pub struct WillOWisp;

impl Spell for WillOWisp {
    fn id(&self) -> SpellId {
        5
    }

    fn name(&self) -> &'static str {
        "Will-O-Wisp"
    }

    fn cast(&self, game: &mut Game, caster: CombatantId, target: CombatantId) -> Result<()> {
        effects::apply_timed(game, caster, target, effects::BURN, effects::BURN_TURNS)
    }
}

/// Cancels the next activations of an opponent's Rough Skin.
pub struct Safeguard;

impl Spell for Safeguard {
    fn id(&self) -> SpellId {
        6
    }

    fn name(&self) -> &'static str {
        "Safeguard"
    }

    fn target(&self, _: &Game, caster: CombatantId) -> CombatantId {
        caster
    }

    fn cast(&self, game: &mut Game, caster: CombatantId, _: CombatantId) -> Result<()> {
        effects::apply_timed(
            game,
            caster,
            caster,
            effects::SAFEGUARD,
            effects::SAFEGUARD_CHARGES,
        )
    }
}

pub struct DoNothing;

impl Spell for DoNothing {
    fn id(&self) -> SpellId {
        0
    }

    fn name(&self) -> &'static str {
        "Do Nothing"
    }

    fn cast(&self, _: &mut Game, _: CombatantId, _: CombatantId) -> Result<()> {
        Ok(())
    }
}

/// The spells the player can pick from.
pub fn player_spells() -> [&'static dyn Spell; 6] {
    [
        &TACKLE,
        &EMBER,
        &WATER_GUN,
        &SwordsDance,
        &WillOWisp,
        &Safeguard,
    ]
}

/// The name of any spell, for display.
pub fn name_of(id: SpellId) -> &'static str {
    player_spells()
        .iter()
        .find(|spell| spell.id() == id)
        .map_or(DoNothing.name(), |spell| spell.name())
}
