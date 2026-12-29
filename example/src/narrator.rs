//! The "UI": it learns everything from events and changes nothing.

use std::collections::HashMap;

use aleph_core::ids::{Caster, CombatantId};
use anyhow::Result;
use arena::event::{Canceled, EffectActivating, SpellCasting};
use effect::event::{EffectAdded, EffectRemoved};
use event::{
    domain::HistoryCursor,
    filter::{EventFilter, FilteredReader},
    interface::EventReader,
    model::{EventId, EventRecord},
};
use stat::event::{ModifierAdded, StacksAdded};
use turn::event::TurnAdvanced;
use vital::event::{VitalConsumed, VitalDepleted};

use crate::{
    effects,
    events::{BoostFailed, Effectiveness},
    game::Game,
    spells,
};

pub struct Narrator {
    events: FilteredReader<HistoryCursor>,
    /// Names of announced actions, to say what got canceled.
    actions: HashMap<EventId, &'static str>,
}

impl Narrator {
    /// Narrates what happens in `game` from this moment on.
    pub fn new(game: &Game) -> Self {
        let filter = EventFilter::new()
            .of::<SpellCasting>()
            .of::<EffectActivating>()
            .of::<Canceled>()
            .of::<EffectAdded>()
            .of::<EffectRemoved>()
            .of::<ModifierAdded>()
            .of::<StacksAdded>()
            .of::<VitalConsumed>()
            .of::<VitalDepleted>()
            .of::<TurnAdvanced>()
            .of::<Effectiveness>()
            .of::<BoostFailed>();

        Self {
            events: game.arena.listen(filter),
            actions: HashMap::new(),
        }
    }

    /// The lines for everything that happened since the last call.
    pub fn lines(&mut self, game: &Game) -> Result<Vec<String>> {
        let records = self.events.try_read()?;
        Ok(records
            .iter()
            .filter_map(|record| self.describe(game, record))
            .collect())
    }

    fn describe(&mut self, game: &Game, record: &EventRecord) -> Option<String> {
        let name = |id: CombatantId| game.fighter(id).name;
        let effect_name = |id| effects::find(id).map_or("?", |effect| effect.name());

        let line = if let Some(cast) = record.downcast_ref::<SpellCasting>() {
            let spell = spells::name_of(cast.context.spell_id());
            self.actions.insert(record.id(), spell);
            let caster = match cast.context.caster() {
                Caster::Combatant(id) => name(id),
                _ => "Something",
            };
            format!("{caster} used {spell}.")
        } else if let Some(activation) = record.downcast_ref::<EffectActivating>() {
            let effect = effect_name(activation.effect_id);
            self.actions.insert(record.id(), effect);
            format!("  [{}: {effect}]", name(activation.target_id))
        } else if let Some(canceled) = record.downcast_ref::<Canceled>() {
            let what = self.actions.get(&canceled.action).unwrap_or(&"Something");
            format!("  {what} was canceled!")
        } else if let Some(added) = record.downcast_ref::<EffectAdded>() {
            let effect = effect_name(added.effect_id);
            format!("  {} gained {effect}.", name(added.target_id))
        } else if let Some(removed) = record.downcast_ref::<EffectRemoved>() {
            let effect = effect_name(removed.effect_id);
            format!("  {}'s {effect} wore off.", name(removed.target_id))
        } else if let Some(change) = record.downcast_ref::<VitalConsumed>() {
            let lost = change.old_value - change.new_value;
            let who = name(change.combatant_id);
            format!("  {who}: -{lost:.0} HP ({:.0} left)", change.new_value)
        } else if let Some(&Effectiveness(multiplier)) = record.downcast_ref() {
            if multiplier > 1.0 {
                "  It's super effective!".into()
            } else {
                "  It's not very effective...".into()
            }
        } else if let Some(boost) = record.downcast_ref::<ModifierAdded>() {
            format!("  {}'s Attack rose!", name(boost.combatant_id))
        } else if let Some(boost) = record.downcast_ref::<StacksAdded>() {
            format!("  {}'s Attack rose!", name(boost.combatant_id))
        } else if let Some(failed) = record.downcast_ref::<BoostFailed>() {
            format!("  {}'s Attack won't go any higher.", name(failed.target))
        } else if let Some(fainted) = record.downcast_ref::<VitalDepleted>() {
            format!("{} fainted!", name(fainted.combatant_id))
        } else {
            let turn = record.downcast_ref::<TurnAdvanced>()?;
            if turn.combatant_id == game.player {
                "--- Your turn ---".into()
            } else {
                format!("--- {}'s turn ---", name(turn.combatant_id))
            }
        };

        Some(line)
    }
}
