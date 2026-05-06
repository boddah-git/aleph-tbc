use std::collections::{HashMap, HashSet, VecDeque};

use model::{combatant::{Combatant, CombatantId}, damage::DamageTypeId, effect::{Effect, EffectId}, spell::SpellId, turn::{Turn, TurnSlot}};

pub type Team = usize;

pub struct Arena {
    damage_types: Vec<DamageTypeId>,
    spells: HashSet<SpellId>,
    effects: HashMap<EffectId, Effect>,

    combatants: HashMap<CombatantId, (Combatant, Team)>,
    teams: HashMap<Team, HashSet<CombatantId>>,

    turn_order: VecDeque<TurnSlot>,
    current_slot: TurnSlot,
    turn_count: Turn,
}