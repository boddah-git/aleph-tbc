use interfaces::service::spell_service::SpellService;
use model::{combatant::Combatant, spell::Spell};

pub struct SpellServiceImpl;

impl SpellService for SpellServiceImpl {
    fn cast_spell(combatant: &mut Combatant, spell: &Spell) {
        if let Some(hp_cost) = spell.hp_cost {
            combatant.current_hp = combatant.current_hp.saturating_sub(hp_cost);
        }

        if let Some(sp_cost) = spell.sp_cost {
            combatant.current_sp = combatant.current_sp.saturating_sub(sp_cost);
        }

        if let Some(poise_cost) = spell.poise_cost {
            combatant.current_poise -= poise_cost;
        }
    }
}
