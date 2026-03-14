mod ui;

use std::error::Error;

use crossterm::{
    self, 
    event,
};

fn main() -> Result<(), Box<dyn Error>> {
    let mut ui = ui::UI::new()?;

    ui.render_start_page()?;
    event::read()?;

    Ok(())
}
