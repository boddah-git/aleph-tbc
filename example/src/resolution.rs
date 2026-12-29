//! The part every frontend has to write: running its spells and effects in the
//! right order around the arena's actions.

use aleph_core::ids::{Caster, CombatantId};
use anyhow::Result;
use arena::{event::EffectTriggered, model::Action};
use event::{interface::EventReader, model::EventRecord};
use spell::model::context::SpellContext;

use crate::{effects, game::Game, spells::Spell};

impl Game {
    pub fn cast(
        &mut self,
        spell: &dyn Spell,
        caster: CombatantId,
        target: CombatantId,
    ) -> Result<()> {
        let context = SpellContext::new(
            spell.id(),
            Caster::Combatant(caster),
            Caster::Combatant(target),
        );
        let action = self.arena.begin_spell(context)?;
        self.perform(action, |game| spell.cast(game, caster, target))?;
        self.resolve_pending()
    }

    /// Lets responses happen, runs `body` unless countered, and always ends the
    /// action, even on error.
    fn perform(
        &mut self,
        action: Action,
        body: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<()> {
        let result = self.respond_and_run(&action, body);
        self.arena.end(action);
        result
    }

    fn respond_and_run(
        &mut self,
        action: &Action,
        body: impl FnOnce(&mut Self) -> Result<()>,
    ) -> Result<()> {
        for response in action.responses() {
            self.resolve(response)?;
        }
        if !self.arena.is_countered(action) {
            body(self)?;
        }
        Ok(())
    }

    fn resolve(&mut self, record: &EventRecord) -> Result<()> {
        let Some(trigger) = record.downcast_ref::<EffectTriggered>() else {
            return Ok(());
        };
        let effect = effects::find(trigger.effect_id)?;
        // Effects hear every event of a type, so skip the irrelevant ones
        // before announcing an activation.
        if !effect.applies(self, trigger) {
            return Ok(());
        }
        let Some(action) = self.arena.begin_effect(record)? else {
            return Ok(());
        };
        self.perform(action, |game| effect.run(game, trigger))
    }

    /// Resolves triggers until the chain of reactions dies out.
    pub(crate) fn resolve_pending(&mut self) -> Result<()> {
        loop {
            let records = self.triggers.try_read()?;
            if records.is_empty() {
                return Ok(());
            }
            for record in &records {
                self.resolve(record)?;
            }
        }
    }
}
