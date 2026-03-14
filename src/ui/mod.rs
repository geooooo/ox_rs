mod strings;
mod colors;

use std::io;
use std::error::Error;

use const_format::concatcp;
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
        self.render_tutorial()?;

        Ok(())
    }

    pub fn render_game_page(&mut self, is_first_player: bool) -> Result<(), Box<dyn Error>> {
        self.render_scores()?;
        self.render_next_player(is_first_player)?;
        self.render_game_field()?;

        Ok(())
    }

    // TODO: Potentintial ui problem with line overflow of games count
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

    // TODO: Potentintial ui problem with line overflow of players score
    pub fn update_score(&mut self, is_first_player: bool, score: u8) -> Result<(), Box<dyn Error>> {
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

    pub fn update_next_player(&mut self, is_first_player: bool) -> Result<(), Box<dyn Error>> {
        self.render_next_player(is_first_player)
    }

    pub fn clear_game_field(&mut self) -> Result<(), Box<dyn Error>> {
        self.render_game_field()
    }

    pub fn mark_player_step(&mut self, is_first_player: bool, col: u16, row: u16) -> Result<(), Box<dyn Error>> {
        assert!(col <= 3);
        assert!(row <= 3);

        let col_start = (self.cols / 2) - (strings::GAME_FIELD.len() as u16 / 2);
        let row_start = (self.rows / 2) - (strings::GAME_FIELD.len() as u16 / 2);
        let col = col_start + col * 2;
        let row = row_start + row * 2;
        
        crossterm::execute!(
            self.stdout,
            cursor::MoveTo(col, row), 
            style::PrintStyledContent(
                if is_first_player { 
                    strings::PLAYER1_MARKER.with(colors::FIELD)
                } else {
                    strings::PLAYER2_MARKER.with(colors::FIELD)
                }
            ),
        )?;
        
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
        let col = (self.cols / 2) - (strings::GAME_FIELD.len() as u16 / 2);

        for row in 0..strings::GAME_FIELD.len() {
            let field_line = strings::GAME_FIELD[row];

            crossterm::execute!(
                self.stdout,
                cursor::MoveTo(
                    col, 
                    (self.rows / 2) - (strings::GAME_FIELD.len() as u16 / 2) + row as u16,
                ),
                style::PrintStyledContent(
                    field_line.with(colors::FIELD)
                ),
            )?;
        }
        
        Ok(())
    }
}

impl Drop for UI {
    fn drop(&mut self) {
        let _ = crossterm::execute!(
            self.stdout, 
            cursor::MoveTo(0, 0),
            terminal::Clear(terminal::ClearType::All),
            cursor::Show,
        );
    }
}