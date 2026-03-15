mod game;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut game = game::Game::new()?;
    game.start()?;

    Ok(())
}
