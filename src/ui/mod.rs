mod strings;
mod colors;

use std::{io, string};
use std::error::Error;

use crossterm::{
    terminal,
    cursor,
    style::{
        self,
        Stylize,
    },
};

pub struct UI {
    title: &'static str,
    stdout: io::Stdout,
    cols: u16,
    rows: u16,
}

impl UI {
    const COLS: u16 = 80;
    const ROWS: u16 = 25;

    pub fn new() -> Result<Self, Box<dyn Error>> {
        // TODO: bug with rows in VSCode intregrated terminal 
        let (mut cols, mut rows) = terminal::size()?;

        if cols < Self::COLS {
            cols = Self::COLS;
        }
        if rows < Self::ROWS {
            rows = Self::ROWS;
        }

        let mut instance = UI {
            cols,
            rows,
            title: strings::OX_BY_RUST_TEXT,
            stdout: io::stdout(),
        };

        instance.init()?;

        Ok(instance)
    }

    pub fn render_start_page(&mut self) -> Result<(), Box<dyn Error>> {
        self.render_top_bar()?;
        self.render_start_page_content()?;

        Ok(())
    }

    fn init(&mut self) -> Result<(), Box<dyn Error>> {
        crossterm::execute!(
            self.stdout,
            cursor::Hide,
            terminal::SetTitle(self.title),
            terminal::SetSize(self.cols, self.rows),
            terminal::Clear(terminal::ClearType::All),
        )?;

        Ok(())
    }

    fn render_top_bar(&mut self) -> Result<(), Box<dyn Error>> {
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(0, 0),
            style::PrintStyledContent(
                strings::ESC_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
            style::PrintStyledContent(
                strings::EXIT_TEXT.with(colors::SECONDARY)
            ),
        )?;

        let col = self.cols / 2 - 
            (strings::F1_TEXT.len() + strings::P_VS_C_TEXT.len()) as u16 / 2;
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(col, 0,),
            style::PrintStyledContent(
                strings::F1_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
            style::PrintStyledContent(
                strings::P_VS_C_TEXT.with(colors::SECONDARY)
            ),
        )?;

        let col = self.cols - 
            (strings::F2_TEXT.len() + strings::P_VS_P_TEXT.len()) as u16;
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(col, 0),
            style::PrintStyledContent(
                strings::F2_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
            style::PrintStyledContent(
                strings::P_VS_P_TEXT.with(colors::SECONDARY)
            ),
        )?;

        Ok(())
    }

    fn render_start_page_content(&mut self) -> Result<(), Box<dyn Error>> {
        let text_len = (
            strings::SWITCH_GAME_MODE_TEXT.len() + 
            strings::F1_TEXT.len() + 
            strings::OR_TEXT.len() + 
            strings::F2_TEXT.len() + 
            strings::DOT3_TEXT.len()
        ) as u16;
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(
                self.cols / 2 - text_len / 2,
                self.rows / 2,
            ),
            style::PrintStyledContent(
                strings::SWITCH_GAME_MODE_TEXT.with(colors::SECONDARY)
            ),
            style::PrintStyledContent(
                strings::F1_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
            style::PrintStyledContent(
                strings::OR_TEXT.with(colors::SECONDARY)
            ),
            style::PrintStyledContent(
                strings::F2_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
            style::PrintStyledContent(
                strings::DOT3_TEXT.with(colors::SECONDARY)
            ),
        )?;

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(0, self.rows - 3),
            style::PrintStyledContent(
                strings::ENTER_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
            style::PrintStyledContent(
                strings::SET_POINT_TEXT.with(colors::SECONDARY)
            ),
        )?;

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(0, self.rows - 2),
            style::PrintStyledContent(
                strings::PAGEUP_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
            style::PrintStyledContent(
                strings::UP_LEVEL_TEXT.with(colors::SECONDARY)
            ),
        )?;

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(0, self.rows - 1),
            style::PrintStyledContent(
                strings::PAGEDOWN_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
            style::PrintStyledContent(
                strings::DOWN_LEVEL_TEXT.with(colors::SECONDARY)
            ),
        )?;

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(
                self.cols - strings::MOVE_CURSOR_TEXT.len() as u16, 
                self.rows - 3,
            ),
            style::PrintStyledContent(
                strings::MOVE_CURSOR_TEXT.with(colors::SECONDARY)
            ),
        )?;

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(
                self.cols - strings::MOVE_CURSOR_TEXT.len() as u16 / 2 - 1, 
                self.rows - 2,
            ),
            style::PrintStyledContent(
                strings::ARROW_UP_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
        )?;

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(
                self.cols - 
                    (strings::MOVE_CURSOR_TEXT.len() as u16 / 2) - 
                    (strings::ARROWS_LEFT_RIGHT_TEXT.len() as u16 / 2) - 1,
                self.rows - 1,
            ),
            style::PrintStyledContent(
                strings::ARROWS_LEFT_RIGHT_TEXT
                    .with(colors::PRIMARY)
                    .attribute(style::Attribute::Bold)
            ),
        )?;

        Ok(())
    }
}

impl Drop for UI {
    fn drop(&mut self) {
        let _ = crossterm::execute!(
            self.stdout, 
            terminal::Clear(terminal::ClearType::All),
        );
    }
}