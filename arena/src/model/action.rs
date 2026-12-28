use std::any::Any;

use effect::interface::effect::EffectDomain;
use event::model::{EventId, EventRecord};
use spell::model::context::SpellContext;

use crate::{
    error::{ArenaError, ArenaResult},
    event::{Countered, EffectActivating, EffectTriggered, SpellCasting},
    model::{Arena, OpenAction},
};

/// Something that has been announced but not done yet, and can still be
/// countered. Resolve its [`responses`](Action::responses), check
/// [`Arena::is_countered`], act, then pass it to [`Arena::end`].
#[derive(Debug)]
#[must_use = "an action stays open until it is passed to `Arena::end`"]
pub struct Action {
    id: EventId,
    responses: Vec<EventRecord>,
}

impl Action {
    pub fn id(&self) -> EventId {
        self.id
    }

    /// The [`EffectTriggered`] records answering this action.
    pub fn responses(&self) -> &[EventRecord] {
        &self.responses
    }
}

impl Arena {
    /// Announces an action. Until it ends, every event is recorded as caused
    /// by it. `intent` can be any event type, including a game's own.
    pub fn begin<T: Any + Send + Sync>(&mut self, intent: T) -> ArenaResult<Action> {
        let (record, responses) = self.publish(intent)?;
        Ok(self.open(record, responses))
    }

    pub fn begin_spell(&mut self, context: SpellContext) -> ArenaResult<Action> {
        self.begin(SpellCasting { context })
    }

    /// Announces that a triggered effect is about to run. `None` means it must
    /// not: the effect is gone, or this trigger was already used.
    pub fn begin_effect(&mut self, record: &EventRecord) -> ArenaResult<Option<Action>> {
        let trigger = record
            .downcast_ref::<EffectTriggered>()
            .ok_or(ArenaError::NotATrigger)?;
        let EffectTriggered {
            effect_id,
            target_id,
            source_id,
            ..
        } = *trigger;

        let gone = self
            .effects
            .get_instance(target_id, effect_id, source_id)
            .is_err();
        if gone || !self.used_triggers.insert(record.id()) {
            return Ok(None);
        }

        let intent = EffectActivating {
            effect_id,
            target_id,
            source_id,
        };
        // Its events descend from the trigger, not from whatever is open now.
        let id = self.commit(Some(record), intent)?;
        // An effect can't respond to its own activation.
        let responses = self.trigger_listeners(&id, Some((target_id, effect_id, source_id)))?;
        Ok(Some(self.open(id, responses)))
    }

    /// Cancels an open action. A response passes `trigger.cause.id()`.
    pub fn counter(&mut self, action: EventId) -> ArenaResult<()> {
        let open = self
            .open_actions
            .iter_mut()
            .find(|open| open.record.id() == action)
            .ok_or(ArenaError::NotOpen(action))?;
        if !open.countered {
            open.countered = true;
            self.publish(Countered { action })?;
        }
        Ok(())
    }

    pub fn is_countered(&self, action: &Action) -> bool {
        self.open_actions
            .iter()
            .any(|open| open.record.id() == action.id && open.countered)
    }

    /// Closes an action, along with any left open inside it.
    pub fn end(&mut self, action: Action) {
        if let Some(position) = self
            .open_actions
            .iter()
            .position(|open| open.record.id() == action.id)
        {
            self.open_actions.truncate(position);
        }
    }

    fn open(&mut self, record: EventRecord, responses: Vec<EventRecord>) -> Action {
        let id = record.id();
        self.open_actions.push(OpenAction {
            record,
            countered: false,
        });
        Action { id, responses }
    }
}
