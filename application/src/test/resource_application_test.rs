use std::cell::RefCell;
use std::rc::Rc;

use interfaces::application::resource_application::ResourceApplication;
use interfaces::domain::resource_domain::ResourceDomain;
use interfaces::error::damage_error::ResourceError;
use model::{
    combat_stats::{CombatStats, HP, SP},
    combatant::Combatant,
    damage::{DAMAGE_TYPE_COUNT, DamageData},
};

use crate::resource_application_impl::ResourceApplicationImpl;

const TEST_PROFICIENCY: [f32; DAMAGE_TYPE_COUNT] = [0.0; DAMAGE_TYPE_COUNT];
const TEST_VS: [f32; DAMAGE_TYPE_COUNT] = [0.0; DAMAGE_TYPE_COUNT];

fn make_stats(max_hp: HP) -> CombatStats {
    CombatStats::new(max_hp, 100, 10.0, 0.0, 0, 1, TEST_PROFICIENCY, TEST_VS)
}

/// Simple mock domain that records calls and performs deterministic mutations
struct MockDomain {
    calls: Rc<RefCell<Vec<String>>>,
}

impl MockDomain {
    fn new() -> Self {
        Self {
            calls: Rc::new(RefCell::new(Vec::new())),
        }
    }

    fn calls(&self) -> Rc<RefCell<Vec<String>>> {
        Rc::clone(&self.calls)
    }
}

impl ResourceDomain for MockDomain {
    fn damage(&self, target: &mut Combatant, _caster: &Combatant, damage_data: &DamageData) {
        self.calls.borrow_mut().push("damage".to_string());
        let amount = damage_data.base_value.round() as HP;
        target.current_hp = target.current_hp.saturating_sub(amount);
    }

    fn heal(&self, target: &mut Combatant, _caster: &Combatant, heal_data: &DamageData) {
        self.calls.borrow_mut().push("heal".to_string());
        let amount = heal_data.base_value.round() as HP;
        target.current_hp = (target.current_hp + amount).min(target.max_hp());
    }

    fn consume_sp(&self, target: &mut Combatant, sp: SP) {
        self.calls.borrow_mut().push("consume_sp".to_string());
        target.current_sp = target.current_sp.saturating_sub(sp);
    }

    fn consume_pose(&self, target: &mut Combatant, poise: f32) {
        self.calls.borrow_mut().push("consume_pose".to_string());
        target.current_poise = (target.current_poise - poise).max(0.0);
    }

    fn restore_sp(&self, target: &mut Combatant, sp: SP) {
        self.calls.borrow_mut().push("restore_sp".to_string());
        target.current_sp = (target.current_sp + sp).min(target.max_sp());
    }

    fn restore_poise(&self, target: &mut Combatant, poise: f32) {
        self.calls.borrow_mut().push("restore_poise".to_string());
        target.current_poise = (target.current_poise + poise).min(target.max_poise());
    }

    fn revive(&self, target: &mut Combatant) {
        self.calls.borrow_mut().push("revive".to_string());
        target.current_hp = target.max_hp();
    }

    fn reset_sp(&self, target: &mut Combatant) {
        self.calls.borrow_mut().push("reset_sp".to_string());
        target.current_sp = target.max_sp();
    }

    fn reset_poise(&self, target: &mut Combatant) {
        self.calls.borrow_mut().push("reset_poise".to_string());
        target.current_poise = target.max_poise();
    }
}

#[test]
fn damage_and_heal_and_validation_paths() {
    let stats = make_stats(100);
    let caster = Combatant::new(1u32, stats.clone(), Vec::new(), None);
    let mut target = Combatant::new(2u32, stats, Vec::new(), None);

    let mock = MockDomain::new();
    let calls = mock.calls();
    let app = ResourceApplicationImpl::new(mock);

    // damage success
    let dd = DamageData::pure(20.0);
    assert!(app.damage(&mut target, &caster, &dd).is_ok());
    assert_eq!(calls.borrow().last().unwrap(), "damage");

    // heal success
    let hd = DamageData::pure(10.0);
    assert!(app.heal(&mut target, &caster, &hd).is_ok());
    assert_eq!(calls.borrow().last().unwrap(), "heal");

    // damage with dead target -> error and domain not called
    target.current_hp = 0;
    let res = app.damage(&mut target, &caster, &dd);
    assert!(matches!(res, Err(ResourceError::DeadTargetError)));

    // damage with dead caster -> error
    let mut alive_target = Combatant::new(3u32, make_stats(100), Vec::new(), None);
    let dead_caster_stats = make_stats(100);
    let mut dead_caster = Combatant::new(4u32, dead_caster_stats, Vec::new(), None);
    dead_caster.current_hp = 0;
    let res2 = app.damage(&mut alive_target, &dead_caster, &dd);
    assert!(matches!(res2, Err(ResourceError::DeadCasterError)));
}

#[test]
fn sp_and_poise_and_revive_and_resets() {
    let stats = make_stats(50);

    let mut target = Combatant::new(10u32, stats.clone(), Vec::new(), None);
    target.current_sp = 30;
    target.current_poise = 5.0;

    let mock = MockDomain::new();
    let calls = mock.calls();
    let app = ResourceApplicationImpl::new(mock);

    // consume_sp
    assert!(app.consume_sp(&mut target, 10).is_ok());
    assert_eq!(calls.borrow().last().unwrap(), "consume_sp");

    // consume_pose
    assert!(app.consume_pose(&mut target, 2.0).is_ok());
    assert_eq!(calls.borrow().last().unwrap(), "consume_pose");

    // restore_sp
    assert!(app.restore_sp(&mut target, 50).is_ok());
    assert_eq!(calls.borrow().last().unwrap(), "restore_sp");

    // restore_poise
    assert!(app.restore_poise(&mut target, 3.0).is_ok());
    assert_eq!(calls.borrow().last().unwrap(), "restore_poise");

    // reset_sp
    assert!(app.reset_sp(&mut target).is_ok());
    assert_eq!(calls.borrow().last().unwrap(), "reset_sp");

    // reset_poise
    assert!(app.reset_poise(&mut target).is_ok());
    assert_eq!(calls.borrow().last().unwrap(), "reset_poise");

    // revive when dead
    target.current_hp = 0;
    assert!(app.revive(&mut target).is_ok());
    assert_eq!(calls.borrow().last().unwrap(), "revive");

    // revive when alive -> error
    let mut another = Combatant::new(11u32, stats, Vec::new(), None);
    let r = app.revive(&mut another);
    assert!(matches!(r, Err(ResourceError::ReviveAliveCombatantError)));
}
