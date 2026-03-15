pub mod key;

use std::error::Error;

use crossterm::{
    terminal,
    event::Event,
};

use key::Key;

pub fn enable_silent_mod() -> Result<(), Box<dyn Error>> {
    terminal::enable_raw_mode()?;

    Ok(())
}

pub fn disable_silent_mod() -> Result<(), Box<dyn Error>> {
    terminal::disable_raw_mode()?;

    Ok(())
}

pub fn read() -> Result<Key, Box<dyn Error>> {
    match crossterm::event::read()? {
        Event::Key(key) if key.code.is_char(' ') => Ok(Key::Space),
        Event::Key(key) if key.code.is_function_key(1) => Ok(Key::F1),
        Event::Key(key) if key.code.is_function_key(2) => Ok(Key::F2),
        Event::Key(key) if key.code.is_esc() => Ok(Key::Esc),
        Event::Key(key) if key.code.is_up() => Ok(Key::Up),
        Event::Key(key) if key.code.is_left() => Ok(Key::Left),
        Event::Key(key) if key.code.is_right() => Ok(Key::Right),
        Event::Key(key) if key.code.is_down() => Ok(Key::Down),
        Event::Key(key) if key.code.is_char('u') || key.code.is_char('U') => Ok(Key::U),
        Event::Key(key) if key.code.is_char('d') || key.code.is_char('D') => Ok(Key::D),
        _ => Ok(Key::Undefined),
    }
}