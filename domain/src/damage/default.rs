use interfaces::domain::damage::{DamageDomain, result::DamageResult};
use model::{combatant::Combatant, damage::data::DamageData, enums::stat_type::StatType};
use rand::prelude::*;

pub struct DefaultDamageDomain {
    
}

impl DefaultDamageDomain {
    fn apply_formula(proficiency: f64, vs: f64, data: DamageData) -> DamageResult {
        let mut rng = rand::rng();

        let mut is_crit = false;
        let mut multiplier = 1.0;
        let variance = rng.random_range(-data.variance..=data.variance);
        
        if let Some (crit) = data.crit {
            is_crit = data.crit.map_or_else(|| false, |crit| rng.random_bool(crit.chance()));
            if is_crit { multiplier = crit.multiplier() };
        }

        let damage = (data.base_value*proficiency/vs) * multiplier * (1.0 + variance);

        DamageResult::new(damage, is_crit, variance)
    }
}

impl DamageDomain for DefaultDamageDomain {
    fn calculate(target: &mut Combatant, source: Option<&Combatant>, data: DamageData) -> DamageResult {
        let proficiency = match source {
            Some(s) => data.damage_type.map_or_else(|| 1.0, |dt| s.stat_value(StatType::Proficiency(dt))),
            None => 1.0,
        };

        let vs = if let Some(dt) = data.damage_type && !data.is_piercing {
            target.stat_value(StatType::Vs(dt))
        } else { 1.0 };

        Self::apply_formula(proficiency, vs, data)
        
    }
}