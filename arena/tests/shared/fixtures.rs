#![allow(dead_code)]

use std::any::TypeId;

use aleph_core::ids::{Caster, CombatantId, EffectId, StatId, VitalId};
use arena::{
    event::{EffectActivating, EffectTriggered, SpellCasting},
    model::Arena,
};
use effect::model::{Effect, EffectIdentity, RecastPolicy};
use event::model::EventRecord;
use spell::model::context::SpellContext;
use stat::{
    domain::modifier::ModifierStatDomain,
    model::{
        Stat,
        modifier::{ModifierDefinition, ModifierType},
    },
};
use turn::domain::sorted::SortOrder;
use vital::{
    domain::capped::{CappedVitalDomain, vital::CappedVital},
    event::VitalConsumed,
};

pub const COUNTER: EffectId = 1;
pub const COUNTERSPELL: EffectId = 2;
pub const COUNTEREFFECT: EffectId = 3;
pub const ATTACK_DAMAGE: f64 = 30.0;
pub const MAX_TRIGGERS: u32 = 8;

pub struct Battle {
    pub arena: Arena,
    pub alice: CombatantId,
    pub bob: CombatantId,
    pub health: VitalId,
    pub speed: StatId,
}

/// Alice is faster than Bob. Both have 100 health. `COUNTER` listens to damage,
/// `COUNTERSPELL` to spells and `COUNTEREFFECT` to effects.
pub fn battle() -> Battle {
    let mut builder = Arena::builder();
    let alice = builder.combatant();
    let bob = builder.combatant();

    let health = builder.vital(CappedVitalDomain::new(
        [alice, bob].map(|id| (id, CappedVital::new(100.0))),
    ));
    let speed = builder.stat(ModifierStatDomain::new([
        (alice, Stat::new(20.0)),
        (bob, Stat::new(10.0)),
    ]));
    for (id, event) in [
        (COUNTER, TypeId::of::<VitalConsumed>()),
        (COUNTERSPELL, TypeId::of::<SpellCasting>()),
        (COUNTEREFFECT, TypeId::of::<EffectActivating>()),
    ] {
        builder.effect(Effect::new(
            id,
            [event],
            RecastPolicy::Ignore,
            EffectIdentity::Global,
            None,
        ));
    }
    builder
        .turn_order(speed, SortOrder::Descending)
        .max_triggers(MAX_TRIGGERS);

    Battle {
        arena: builder.build().unwrap(),
        alice,
        bob,
        health,
        speed,
    }
}

pub fn caster(combatant: CombatantId) -> Option<Caster> {
    Some(Caster::Combatant(combatant))
}

pub fn additive(value: f64) -> ModifierDefinition {
    ModifierDefinition::builder(ModifierType::Additive(value)).build()
}

pub fn spell(caster: CombatantId, target: CombatantId) -> SpellContext {
    SpellContext::new(1, Caster::Combatant(caster), Caster::Combatant(target))
}

/// What a frontend does with a trigger: resolve the responses, then run its own
/// code unless countered. `COUNTER` hurts its owner's opponent, the other two
/// cancel what they respond to. Returns whether the effect ran.
pub fn resolve(battle: &mut Battle, record: &EventRecord) -> bool {
    let Some(action) = battle.arena.begin_effect(record).unwrap() else {
        return false;
    };
    for response in action.responses() {
        resolve(battle, response);
    }

    let run = !battle.arena.is_countered(&action);
    if run {
        let trigger = record.downcast_ref::<EffectTriggered>().unwrap();
        if trigger.effect_id == COUNTER {
            let opponent = if trigger.target_id == battle.alice {
                battle.bob
            } else {
                battle.alice
            };
            battle
                .arena
                .consume_vital(opponent, battle.health, 1.0)
                .unwrap();
        } else {
            battle.arena.counter(trigger.cause.id()).unwrap();
        }
    }
    battle.arena.end(action);
    run
}

/// A client-made spell, with whatever data the game wants it to have.
pub struct Attack {
    pub damage: f64,
}

impl Attack {
    /// Returns `false` if it was countered.
    pub fn cast(&self, battle: &mut Battle, caster: CombatantId, target: CombatantId) -> bool {
        let action = battle.arena.begin_spell(spell(caster, target)).unwrap();
        for response in action.responses() {
            resolve(battle, response);
        }

        let run = !battle.arena.is_countered(&action);
        if run {
            battle
                .arena
                .consume_vital(target, battle.health, self.damage)
                .unwrap();
        }
        battle.arena.end(action);
        run
    }
}
