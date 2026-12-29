//! Spells that deal damage. They share one behavior and differ only in data.

mod ember;
mod tackle;
mod water_gun;

pub use ember::EMBER;
pub use tackle::TACKLE;
pub use water_gun::WATER_GUN;

use aleph_core::ids::{CombatantId, SpellId};
use anyhow::Result;

use crate::{
    damage::{DamageInput, PokemonType, damage},
    events::{DamageDealt, Effectiveness},
    game::Game,
    spells::Spell,
};

/// Every attack, for lookup by id.
const ALL: [&Attack; 3] = [&TACKLE, &EMBER, &WATER_GUN];

/// The attack with this id, if the spell is one.
pub fn attack(id: SpellId) -> Option<&'static Attack> {
    ALL.into_iter().find(|attack| attack.id == id)
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Category {
    Physical,
    Special,
}

pub struct Attack {
    pub id: SpellId,
    pub name: &'static str,
    pub kind: PokemonType,
    pub category: Category,
    pub power: f64,
}

impl Spell for Attack {
    fn id(&self) -> SpellId {
        self.id
    }

    fn name(&self) -> &'static str {
        self.name
    }

    fn cast(&self, game: &mut Game, caster: CombatantId, target: CombatantId) -> Result<()> {
        let stats = game.stats;
        let (attack, defense) = match self.category {
            Category::Physical => (stats.attack, stats.defense),
            Category::Special => (stats.special_attack, stats.special_defense),
        };
        let effectiveness = self.kind.against(game.fighter(target).kind);

        let amount = damage(&DamageInput {
            level: game.fighter(caster).level,
            power: self.power,
            attack: game.arena.stat(caster, attack)?,
            defense: game.arena.stat(target, defense)?,
            same_type: game.fighter(caster).kind == self.kind,
            effectiveness,
            roll: game.damage_roll(),
        });

        if effectiveness != 1.0 {
            game.arena.emit(Effectiveness(effectiveness))?;
        }
        game.arena.consume_vital(target, game.hp, amount)?;
        game.arena.emit(DamageDealt {
            source: caster,
            target,
        })?;
        Ok(())
    }
}
