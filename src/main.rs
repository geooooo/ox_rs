mod ui;
mod keyboard;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let mut ui = ui::UI::new()?;

    ui.render_start_page()?;
    ui.render_game_page(true)?;

    ui.update_game_count(10)?;
    ui.update_score(true, 11)?;
    ui.update_score(false, 22)?;
    ui.update_next_player(false)?;
    ui.mark_player_step(true, 0, 0)?;
    ui.mark_player_step(false, 2, 2)?;
    ui.clear_game_field()?;

    // crossterm::terminal::enable_raw_mode()?;

    let _  = crossterm::event::read()?;
    // if let crossterm::event::Event::Key(e) = key {
    //     e.is_press()
    // }

    // match event::read().unwrap() {
    //     event::Event::Key(event) => println!("{:?}", event),
    //     _ => (),
    // }

    Ok(())
}
