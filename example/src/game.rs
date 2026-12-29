use std::collections::HashMap;

use aleph_core::ids::{CombatantId, StatId, VitalId};
use anyhow::Result;
use arena::{event::filters, model::Arena};
use event::{domain::HistoryCursor, filter::FilteredReader};
use rand::{RngExt, SeedableRng, rngs::StdRng};
use stat::{domain::modifier::ModifierStatDomain, model::Stat};
use turn::domain::sorted::SortOrder;
use vital::domain::capped::{CappedVitalDomain, vital::CappedVital};

use crate::{
    damage::PokemonType,
    effects,
    spells::{self, Spell},
};

/// What the game knows about a combatant and the engine doesn't.
pub struct Fighter {
    pub name: &'static str,
    pub kind: PokemonType,
    pub level: f64,
    pub max_hp: f64,
}

#[derive(Clone, Copy)]
pub struct Stats {
    pub attack: StatId,
    pub defense: StatId,
    pub special_attack: StatId,
    pub special_defense: StatId,
    pub speed: StatId,
}

pub struct Game {
    pub arena: Arena,
    pub player: CombatantId,
    pub dummy: CombatantId,
    pub hp: VitalId,
    pub stats: Stats,
    fighters: HashMap<CombatantId, Fighter>,
    pub(crate) triggers: FilteredReader<HistoryCursor>,
    rng: StdRng,
}

impl Game {
    /// The same seed and choices always give the same battle.
    pub fn new(seed: u64) -> Result<Self> {
        let mut builder = Arena::builder();
        let player = builder.combatant();
        let dummy = builder.combatant();

        let fighters = HashMap::from([
            (
                player,
                Fighter {
                    name: "You",
                    kind: PokemonType::Fire,
                    level: 50.0,
                    max_hp: 150.0,
                },
            ),
            (
                dummy,
                Fighter {
                    name: "Dummy",
                    kind: PokemonType::Grass,
                    level: 50.0,
                    max_hp: 220.0,
                },
            ),
        ]);

        let hp = builder.vital(CappedVitalDomain::new(
            fighters
                .iter()
                .map(|(&id, fighter)| (id, CappedVital::new(fighter.max_hp))),
        ));
        let mut stat = |of_player: f64, of_dummy: f64| {
            builder.stat(ModifierStatDomain::new([
                (player, Stat::new(of_player)),
                (dummy, Stat::new(of_dummy)),
            ]))
        };
        let stats = Stats {
            attack: stat(84.0, 50.0),
            defense: stat(78.0, 70.0),
            special_attack: stat(109.0, 50.0),
            special_defense: stat(85.0, 70.0),
            speed: stat(100.0, 30.0),
        };

        for effect in effects::all() {
            builder.effect(effect.definition());
        }
        builder.turn_order(stats.speed, SortOrder::Descending);

        let mut arena = builder.build()?;
        let triggers = arena.listen(filters::triggers());

        // The dummy's passive abilities.
        arena.add_effect(dummy, None, effects::ROUGH_SKIN)?;
        arena.add_effect(dummy, None, effects::DAMP)?;

        Ok(Self {
            arena,
            player,
            dummy,
            hp,
            stats,
            fighters,
            triggers,
            rng: StdRng::seed_from_u64(seed),
        })
    }

    pub fn fighter(&self, combatant: CombatantId) -> &Fighter {
        &self.fighters[&combatant]
    }

    pub fn hp_of(&self, combatant: CombatantId) -> Result<f64> {
        Ok(self.arena.vital(combatant, self.hp)?)
    }

    pub fn opponent_of(&self, combatant: CombatantId) -> CombatantId {
        if combatant == self.player {
            self.dummy
        } else {
            self.player
        }
    }

    /// The random factor of the damage formula.
    pub(crate) fn damage_roll(&mut self) -> f64 {
        f64::from(self.rng.random_range(85..=100_u8)) / 100.0
    }

    pub fn is_over(&self) -> Result<bool> {
        Ok(self.hp_of(self.player)? == 0.0 || self.hp_of(self.dummy)? == 0.0)
    }

    /// Casts a spell for whoever's turn it is, then passes the turn.
    pub fn take_turn(&mut self, spell: &dyn Spell) -> Result<()> {
        let caster = self.arena.current_turn()?;
        let target = spell.target(self, caster);
        self.cast(spell, caster, target)?;

        if !self.is_over()? {
            self.arena.next_turn()?;
            self.resolve_pending()?;
        }
        Ok(())
    }

    /// What the dummy does every turn.
    pub fn take_dummy_turn(&mut self) -> Result<()> {
        self.take_turn(&spells::DoNothing)
    }
}
