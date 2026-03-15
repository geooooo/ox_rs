mod strings;
mod colors;
mod point;
mod bounds;

use std::io;
use std::error::Error;

use const_format::concatcp;
use crossterm::{
    terminal,
    cursor,
    event,
    style::{
        self,
        Stylize,
    },
};

use bounds::Bounds;
use super::keyboard;
pub use point::Point;
pub use strings::{
    EASY_TEXT,
    NORMAL_TEXT,
    HARD_TEXT,
};

pub struct UI {
    title: &'static str,
    stdout: io::Stdout,
    cols: u16,
    rows: u16,
    cursor: Point,
    cursor_bounds: Bounds,
}

impl UI {
    const MIN_COLS: u16 = 40;
    const MIN_ROWS: u16 = 10;

    pub fn new() -> Result<Self, Box<dyn Error>> {
        let (cols, rows) = terminal::size()?;
        if cols < Self::MIN_COLS || rows < Self::MIN_ROWS {
            return Err(Box::from(format!("Minimal terminal size is {}x{}", Self::MIN_COLS, Self::MIN_ROWS)));
        }

        Ok(UI {
            cols,
            rows,
            title: strings::OX_BY_RUST_TEXT,
            stdout: io::stdout(),
            cursor: Point::new(
            (cols / 2) - (strings::GAME_FIELD.len() as u16 / 2),
            (rows / 2) - (strings::GAME_FIELD.len() as u16 / 2),
            ),
            cursor_bounds: Bounds::new(
                Point::new(
                (cols / 2) - (strings::GAME_FIELD.len() as u16 / 2),
                (rows / 2) - (strings::GAME_FIELD.len() as u16 / 2),
                ),
                Point::new(
                (cols / 2) + (strings::GAME_FIELD.len() as u16 / 2),
                (rows / 2) + (strings::GAME_FIELD.len() as u16 / 2),
                ),
            ),
        })
    }

    pub fn init(&mut self) -> Result<(), Box<dyn Error>> {    
        keyboard::enable_silent_mod()?;

        crossterm::execute!(
            self.stdout,
            cursor::Hide,
            event::DisableBracketedPaste,
            terminal::SetSize(self.cols, self.rows),
            terminal::SetTitle(self.title),
            terminal::Clear(terminal::ClearType::All),
        )?;

        Ok(())
    }

    pub fn render_start_page(&mut self) -> Result<(), Box<dyn Error>> {
        self.render_top_bar()?;
        self.render_tutorial()?;

        Ok(())
    }

    pub fn render_game_page(
        &mut self, 
        hard_level: &str,
        is_first_player_step: bool, 
        is_game_with_ai: bool, 
    ) -> Result<(), Box<dyn Error>> {
        self.render_scores()?;
        self.render_next_player(is_first_player_step)?;
        self.render_game_field()?;

        if is_game_with_ai {
            self.render_hard_level(hard_level)?;
        }

        crossterm::execute!(
            self.stdout,
            cursor::Show,
            cursor::EnableBlinking,
            cursor::MoveTo(self.cursor.x, self.cursor.y),
        )?;

        Ok(())
    }

    pub fn show_cursor(&mut self) -> Result<(), Box<dyn Error>> {    
        crossterm::execute!(
            self.stdout, 
            cursor::EnableBlinking,
            cursor::Show,
        )?;

        Ok(())
    }

    pub fn hide_cursor(&mut self) -> Result<(), Box<dyn Error>> {    
        crossterm::execute!(
            self.stdout, 
            cursor::DisableBlinking,
            cursor::Hide,
        )?;

        Ok(())
    }

    pub fn move_cursor_up(&mut self) -> Result<u16, Box<dyn Error>> {
        self.cursor.y -= 2;
        if self.cursor.y < self.cursor_bounds.lt.y {
            self.cursor.y = self.cursor_bounds.rb.y;
        }

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(self.cursor.x, self.cursor.y),
        )?;

        Ok((self.cursor.y - self.cursor_bounds.lt.y) / 2)
    }

    pub fn move_cursor_down(&mut self) -> Result<u16, Box<dyn Error>> { 
        self.cursor.y += 2;
        if self.cursor.y > self.cursor_bounds.rb.y {
            self.cursor.y = self.cursor_bounds.lt.y;
        }

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(self.cursor.x, self.cursor.y),
        )?;

        Ok((self.cursor.y - self.cursor_bounds.lt.y) / 2)
    }

    pub fn move_cursor_left(&mut self) -> Result<u16, Box<dyn Error>> { 
        self.cursor.x -= 2;
        if self.cursor.x < self.cursor_bounds.lt.x {
            self.cursor.x = self.cursor_bounds.rb.x;
        }

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(self.cursor.x, self.cursor.y),
        )?;

        Ok((self.cursor.x - self.cursor_bounds.lt.x) / 2)
    }

    pub fn move_cursor_right(&mut self) -> Result<u16, Box<dyn Error>> { 
        self.cursor.x += 2;
        if self.cursor.x > self.cursor_bounds.rb.x {
            self.cursor.x = self.cursor_bounds.lt.x;
        }

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(self.cursor.x, self.cursor.y),
        )?;

        Ok((self.cursor.x - self.cursor_bounds.lt.x) / 2)
    }

    pub fn hide_hard_level(&mut self) -> Result<(), Box<dyn Error>> {
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(0, self.rows - 1),
            terminal::Clear(terminal::ClearType::CurrentLine),
        )?;

       Ok(())
    }

    pub fn show_hard_level(&mut self, hard_level: &str) -> Result<(), Box<dyn Error>> {
        self.render_hard_level(hard_level)
    }

    pub fn update_game_count(&mut self, count: u8) -> Result<(), Box<dyn Error>> {
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(
                strings::GAMES_COUNT_WITH_SEP_TEXT.len() as u16, 
                self.rows / 2 + 1,
            ),
            style::PrintStyledContent(
                count.to_string().with(colors::SCORES)
            ),
        )?;
        
        Ok(())
    }

    pub fn update_score(&mut self, score: u8, is_first_player: bool) -> Result<(), Box<dyn Error>> {
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(
                strings::PLAYER1_WITH_SEP_TEXT.len() as u16, 
                self.rows / 2 - if is_first_player { 1 } else { 0 },
            ),
            style::PrintStyledContent(
                score.to_string().with(colors::SCORES)
            ),
        )?;
        
        Ok(())
    }

    pub fn update_next_player(&mut self, is_first_player_step: bool) -> Result<(), Box<dyn Error>> {
        self.render_next_player(is_first_player_step)?;

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(self.cursor.x, self.cursor.y), 
        )?;

        Ok(())
    }

    pub fn clear_game_field(&mut self) -> Result<(), Box<dyn Error>> {
        self.render_game_field()
    }

    pub fn mark_human_step(
        &mut self, 
        is_first_player: bool,
    ) -> Result<(), Box<dyn Error>> {
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(self.cursor.x, self.cursor.y), 
            style::PrintStyledContent(
                if is_first_player { 
                    strings::PLAYER1_MARKER.with(colors::FIELD)
                } else {
                    strings::PLAYER2_MARKER.with(colors::FIELD)
                }
            ),
            cursor::MoveTo(self.cursor.x, self.cursor.y),
        )?;
        
        Ok(())
    }

    fn mark_ai_step(
        &mut self, 
        col: u16, 
        row: u16, 
    ) -> Result<(), Box<dyn Error>> {
        assert!(col <= 3);
        assert!(row <= 3);

        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(
                self.cursor_bounds.lt.x + col * 2,
                self.cursor_bounds.lt.y + row * 2,
            ), 
            style::PrintStyledContent(strings::PLAYER2_MARKER.with(colors::FIELD)),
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
            concatcp!(strings::F1_TEXT, strings::P_VS_C_TEXT).len() as u16 / 2;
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
            concatcp!(strings::F2_TEXT, strings::P_VS_P_TEXT).len() as u16;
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

    fn render_tutorial(&mut self) -> Result<(), Box<dyn Error>> {
        let text_len = concatcp!(
            strings::SWITCH_GAME_MODE_TEXT,
            strings::F1_TEXT,
            strings::OR_TEXT,
            strings::F2_TEXT,
            strings::DOT3_TEXT,
        ).len() as u16;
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
                strings::SPACE_TEXT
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
                strings::U_TEXT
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
                strings::D_TEXT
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

    fn render_scores(&mut self) -> Result<(), Box<dyn Error>>  {
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(0, self.rows / 2 - 1),
            terminal::Clear(terminal::ClearType::FromCursorDown),
            style::PrintStyledContent(
                strings::PLAYER1_WITH_SEP_TEXT.with(colors::PLAYER1)
            ),
            style::PrintStyledContent(
                "0".with(colors::SCORES)
            ),
            cursor::MoveTo(0, self.rows / 2),
            style::PrintStyledContent(
                strings::PLAYER2_WITH_SEP_TEXT.with(colors::PLAYER2)
            ),
            style::PrintStyledContent(
                "0".with(colors::SCORES)
            ),
            cursor::MoveTo(0, self.rows / 2 + 1),
            style::PrintStyledContent(
                strings::GAMES_COUNT_WITH_SEP_TEXT.with(colors::OTHER)
            ),
            style::PrintStyledContent(
                "0".with(colors::SCORES)
            ),
        )?;

        Ok(())
    }

    fn render_next_player(&mut self, is_first_player: bool) -> Result<(), Box<dyn Error>> {
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(
                self.cols - strings::PLAYER1_STEP_TEXT.len() as u16, 
                self.rows / 2,
            ),
            style::PrintStyledContent(
                if is_first_player { 
                    strings::PLAYER1_STEP_TEXT.with(colors::PLAYER1)
                } else {
                    strings::PLAYER2_STEP_TEXT.with(colors::PLAYER2)
                }
            ),
        )?;

        Ok(())
    }

    fn render_game_field(&mut self) -> Result<(), Box<dyn Error>> {
        for row in 0..strings::GAME_FIELD.len() {
            let field_line = strings::GAME_FIELD[row];

            crossterm::execute!(
                self.stdout,
                cursor::MoveTo(
                    self.cursor_bounds.lt.x, 
                    self.cursor_bounds.lt.y + row as u16,
                ),
                style::PrintStyledContent(
                    field_line.with(colors::FIELD)
                ),
            )?;
        }
        
        Ok(())
    }

    fn render_hard_level(&mut self, hard_level: &str) -> Result<(), Box<dyn Error>> {
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(
                self.cols / 2 - 
                    (strings::COMPUTER_LEVEL_TEXT.len() + hard_level.len()) as u16 / 2, 
                self.rows - 1,
            ),
            style::PrintStyledContent(
                strings::COMPUTER_LEVEL_TEXT.with(colors::SECONDARY)
            ),
            style::PrintStyledContent(
                hard_level.with(colors::PRIMARY)
            ),
        )?;

       Ok(())
    }
}

impl Drop for UI {
    fn drop(&mut self) {
        let _ = keyboard::disable_silent_mod();

        let _ = crossterm::execute!(
            self.stdout, 
            terminal::SetTitle(""),
            cursor::MoveTo(0, 0),
            terminal::Clear(terminal::ClearType::All),
            cursor::Show,
        );
    }
}