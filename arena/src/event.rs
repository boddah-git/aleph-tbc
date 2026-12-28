use aleph_core::ids::{Caster, CombatantId, EffectId};
use event::{
    filter::EventFilter,
    model::{EventId, EventRecord},
};
use spell::model::context::SpellContext;

use effect::event::{EffectAdded, EffectRemoved, EffectStacksChanged, EffectsTicked};
use stat::event::{ModifierAdded, ModifierRemoved, StacksAdded, StacksRemoved};
use vital::event::{VitalConsumed, VitalDepleted, VitalRestored};

/// An effect instance is listening to `cause` and wants to run.
/// Pass the record holding this to [`crate::model::Arena::begin_effect`].
#[derive(Debug, Clone)]
pub struct EffectTriggered {
    pub effect_id: EffectId,
    pub target_id: CombatantId,
    pub source_id: Option<Caster>,
    pub cause: EventRecord,
}

/// A spell is about to happen. Counter-spells listen to this.
#[derive(Debug, Clone, Copy)]
pub struct SpellCasting {
    pub context: SpellContext,
}

/// A triggered effect is about to run. Counter-effects listen to this.
#[derive(Debug, Clone, Copy)]
pub struct EffectActivating {
    pub effect_id: EffectId,
    pub target_id: CombatantId,
    pub source_id: Option<Caster>,
}

#[derive(Debug, Clone, Copy)]
pub struct Countered {
    pub action: EventId,
}

/// Ready-made filters. Build others with [`EventFilter::of`].
pub mod filters {
    use super::*;

    pub fn triggers() -> EventFilter {
        EventFilter::new().of::<EffectTriggered>()
    }

    pub fn effects() -> EventFilter {
        triggers()
            .of::<EffectActivating>()
            .of::<EffectAdded>()
            .of::<EffectRemoved>()
            .of::<EffectStacksChanged>()
            .of::<EffectsTicked>()
    }

    pub fn vitals() -> EventFilter {
        EventFilter::new()
            .of::<VitalConsumed>()
            .of::<VitalRestored>()
            .of::<VitalDepleted>()
    }

    pub fn stats() -> EventFilter {
        EventFilter::new()
            .of::<ModifierAdded>()
            .of::<ModifierRemoved>()
            .of::<StacksAdded>()
            .of::<StacksRemoved>()
    }
}
