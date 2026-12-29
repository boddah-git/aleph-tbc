use aleph_example::{
    effects::{BURN, DAMP, SAFEGUARD},
    game::Game,
    narrator::Narrator,
    spells::{EMBER, Safeguard, Spell, SwordsDance, TACKLE, WATER_GUN, WillOWisp},
};

fn game() -> Game {
    Game::new(7).unwrap()
}

/// The player casts `spell`, then the dummy takes its turn.
fn round(game: &mut Game, spell: &dyn Spell) {
    game.take_turn(spell).unwrap();
    if !game.is_over().unwrap() {
        game.take_dummy_turn().unwrap();
    }
}

fn player_hp(game: &Game) -> f64 {
    game.hp_of(game.player).unwrap()
}

fn dummy_hp(game: &Game) -> f64 {
    game.hp_of(game.dummy).unwrap()
}

#[test]
fn damp_cancels_only_the_first_fire_attack() {
    let mut game = game();
    let mut narrator = Narrator::new(&game);

    round(&mut game, &EMBER);
    let lines = narrator.lines(&game).unwrap();
    assert!(lines.iter().any(|line| line.contains("Ember was canceled")));
    assert_eq!(dummy_hp(&game), 220.0);
    assert_eq!(game.arena.effect_stacks(game.dummy, DAMP, None), 0);

    round(&mut game, &EMBER);
    assert!(dummy_hp(&game) < 220.0);
}

#[test]
fn rough_skin_hurts_the_attacker() {
    let mut game = game();

    round(&mut game, &TACKLE);

    assert_eq!(player_hp(&game), 150.0 - 18.0);
}

#[test]
fn safeguard_cancels_rough_skin_twice() {
    let mut game = game();
    round(&mut game, &Safeguard);

    round(&mut game, &TACKLE);
    round(&mut game, &TACKLE);
    assert_eq!(player_hp(&game), 150.0);
    assert_eq!(game.arena.effect_stacks(game.player, SAFEGUARD, None), 0);

    round(&mut game, &TACKLE);
    assert!(player_hp(&game) < 150.0);
}

#[test]
fn burn_hurts_for_three_dummy_turns() {
    let mut game = game();

    game.take_turn(&WillOWisp).unwrap();
    assert_eq!(dummy_hp(&game), 220.0 - 13.0);

    game.take_dummy_turn().unwrap();
    round(&mut game, &SwordsDance);
    round(&mut game, &SwordsDance);
    round(&mut game, &SwordsDance);

    assert_eq!(dummy_hp(&game), 220.0 - 3.0 * 13.0);
    assert_eq!(game.arena.effect_stacks(game.dummy, BURN, None), 0);
}

#[test]
fn swords_dance_stops_at_three_stacks() {
    let mut game = game();
    let mut narrator = Narrator::new(&game);

    for _ in 0..4 {
        round(&mut game, &SwordsDance);
    }

    let attack = game.arena.stat(game.player, game.stats.attack).unwrap();
    assert_eq!(attack, 84.0 * 1.5 * 1.5 * 1.5);
    let lines = narrator.lines(&game).unwrap();
    assert!(
        lines
            .iter()
            .any(|line| line.contains("won't go any higher"))
    );
}

#[test]
fn a_resisted_attack_is_narrated() {
    let mut game = game();
    let mut narrator = Narrator::new(&game);

    round(&mut game, &WATER_GUN);

    let lines = narrator.lines(&game).unwrap();
    assert!(lines.iter().any(|line| line.contains("not very effective")));
}

#[test]
fn the_battle_ends_when_the_dummy_faints() {
    let mut game = game();
    let mut narrator = Narrator::new(&game);
    round(&mut game, &Safeguard);

    for _ in 0..50 {
        if game.is_over().unwrap() {
            break;
        }
        round(&mut game, &EMBER);
    }

    assert_eq!(dummy_hp(&game), 0.0);
    let lines = narrator.lines(&game).unwrap();
    assert!(lines.iter().any(|line| line == "Dummy fainted!"));
}
