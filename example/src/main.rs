use aleph_example::{game::Game, narrator::Narrator, spells::player_spells};
use anyhow::Result;
use dialoguer::{Select, theme::ColorfulTheme};

fn main() -> Result<()> {
    let mut game = Game::new(rand::random())?;
    let mut narrator = Narrator::new(&game);
    let spells = player_spells();
    let names = spells.map(|spell| spell.name());

    println!("A training dummy appears!");

    while !game.is_over()? {
        if game.arena.current_turn()? == game.player {
            println!(
                "\nYou: {:.0} HP | Dummy: {:.0} HP",
                game.hp_of(game.player)?,
                game.hp_of(game.dummy)?
            );
            let choice = Select::with_theme(&ColorfulTheme::default())
                .with_prompt("Choose a spell")
                .items(names)
                .default(0)
                .interact()?;
            game.take_turn(spells[choice])?;
        } else {
            game.take_dummy_turn()?;
        }

        for line in narrator.lines(&game)? {
            println!("{line}");
        }
    }

    Ok(())
}
