use std::any::Any;

use aleph_core::ids::{Caster, CombatantId, EffectId};
use effect::interface::effect::EffectDomain;
use event::{interface::EventBus, model::EventRecord};

use crate::{error::ArenaResult, event::EffectTriggered, model::Arena};

pub(super) type InstanceKey = (CombatantId, EffectId, Option<Caster>);

impl Arena {
    /// Publishes an event, including a game's own types, and triggers the
    /// effects listening to it.
    pub fn emit<T: Any + Send + Sync>(&mut self, event: T) -> ArenaResult<()> {
        self.publish(event)?;
        Ok(())
    }

    /// Returns the published record and the triggers it caused.
    pub(super) fn publish<T: Any + Send + Sync>(
        &mut self,
        event: T,
    ) -> ArenaResult<(EventRecord, Vec<EventRecord>)> {
        let cause = self.open_actions.last().map(|open| open.record.clone());
        let record = self.commit(cause.as_ref(), event)?;
        let triggers = self.trigger_listeners(&record, None)?;
        Ok((record, triggers))
    }

    /// Commits one event straight to the history.
    pub(super) fn commit<T: Any + Send + Sync>(
        &mut self,
        cause: Option<&EventRecord>,
        event: T,
    ) -> ArenaResult<EventRecord> {
        let id = match cause {
            Some(cause) => self.events.emit_caused_by(cause, event),
            None => self.events.emit(event),
        };
        let record = self.events.peek().cloned();
        self.events.acknowledge(id)?;
        Ok(record.expect("the event was just queued"))
    }

    pub(super) fn trigger_listeners(
        &mut self,
        record: &EventRecord,
        excluded: Option<InstanceKey>,
    ) -> ArenaResult<Vec<EventRecord>> {
        let mut listeners: Vec<InstanceKey> = self
            .effects
            .listeners(record.event_type())
            .map(|instance| (instance.target(), instance.effect(), instance.caster()))
            .filter(|&key| Some(key) != excluded)
            .collect();
        listeners.sort_by_key(|&(target, effect, _)| (target, effect));

        let mut triggers = Vec::new();
        for (target_id, effect_id, source_id) in listeners {
            let count = self.triggered.entry(record.root()).or_default();
            if *count >= self.max_triggers {
                break;
            }
            *count += 1;

            let trigger = EffectTriggered {
                effect_id,
                target_id,
                source_id,
                cause: record.clone(),
            };
            triggers.push(self.commit(Some(record), trigger)?);
        }

        Ok(triggers)
    }
}
