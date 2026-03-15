mod ui;
mod keyboard;

mod hard_level;
mod game_mode;
mod game_field_state;
mod winner;

use std::error::Error;
use std::thread::sleep;
use std::time::Duration;

use rand::{
    self, 
    RngExt,
};

use ui::{
    UI,
    Point,
};

use hard_level::HardLevel;
use game_mode::GameMode;
use game_field_state::GameFieldState;
use winner::Winner;
use keyboard::key::Key;

pub struct Game {
    player1_score: u8,
    player2_score: u8,
    game_count: u8,
    is_first_player_step: bool,
    hard_level: HardLevel,
    game_mode: GameMode,
    game_field: [GameFieldState; 3*3],
    cursor: Point,
    ui: UI,
}

impl Game {
    pub fn new() -> Result<Self, Box<dyn Error>> {
        let ui = ui::UI::new()?;

        Ok(Self {
            player1_score: 0,
            player2_score: 0,
            game_count: 0,
            is_first_player_step: rand::rng().random_bool(0.5),
            hard_level: HardLevel::Normal,
            game_mode: GameMode::PvsC,
            game_field: [GameFieldState::Empty; 3*3],
            cursor: Point::new(0, 0),
            ui,
        })
    }

    fn delay() {
        sleep(Duration::from_millis(500));
    }

    pub fn start(&mut self) -> Result<(), Box<dyn Error>> {
        self.ui.init()?;
        self.ui.render_start_page()?;

        loop {
            match keyboard::read()? {
                Key::F1 => {
                    self.game_mode = GameMode::PvsC;
                    break;
                },
                Key::F2 => {
                    self.game_mode = GameMode::PvsP;
                    break;
                },
                Key::Space => break,
                Key::Esc => return Ok(()),
                _ => (),
            }
        }

        self.ui.render_game_page(
            self.hard_level.into(),
            self.is_first_player_step,
            if let GameMode::PvsC = self.game_mode { true } else { false },
        )?;

        self.start_gameplay()?;

        Ok(())
    }

    fn start_gameplay(&mut self) -> Result<(), Box<dyn Error>> {
        loop {
            if let GameMode::PvsC = self.game_mode {
                if self.is_first_player_step && !self.step_human()?  {
                    break;
                } else {
                    self.step_ai()?;
                }
            } else if !self.step_human()? {
                break;
            }
            
            match self.find_winner() {
                Winner::Player1 => {
                    self.game_count += 1;
                    self.ui.update_game_count(self.game_count)?;

                    self.player1_score += 1;
                    self.ui.update_score(self.player1_score, true)?;

                    Self::delay();
                    self.reset()?;
                },
                Winner::Player2 => {
                    self.game_count += 1;
                    self.ui.update_game_count(self.game_count)?;

                    self.player2_score += 1;
                    self.ui.update_score(self.player2_score, false)?;

                    Self::delay();
                    self.reset()?;
                },
                Winner::Draw => {
                    self.game_count += 1;
                    self.ui.update_game_count(self.game_count)?;

                    Self::delay();
                    self.reset()?;
                }
                Winner::Undefined => (),
            }    

            self.is_first_player_step = !self.is_first_player_step;
            self.ui.update_next_player(self.is_first_player_step)?;
        }

        Ok(())
    }

    fn step_ai(&self) -> Result<(), Box<dyn Error>> {
        Ok(())
    }

    fn step_human(&mut self) -> Result<bool, Box<dyn Error>> {
        loop {
            match keyboard::read()? {
                Key::Up => {
                    self.cursor.y = self.ui.move_cursor_up()?;
                }
                Key::Left => {
                    self.cursor.x = self.ui.move_cursor_left()?;
                }
                Key::Right => {
                    self.cursor.x = self.ui.move_cursor_right()?;
                }
                Key::Down => {
                    self.cursor.y = self.ui.move_cursor_down()?;
                }
                Key::U => {
                    if let GameMode::PvsP = self.game_mode {
                        continue;
                    };

                    if self.inc_hard_level() {
                        self.reset()?;

                        return Ok(true);
                    }
                },
                Key::D => {
                    if let GameMode::PvsP = self.game_mode {
                        continue;
                    };

                    if self.dec_hard_level() {
                        self.reset()?;

                        return Ok(true);
                    }
                },
                Key::F1 => {
                    self.game_mode = GameMode::PvsC;
                    self.reset()?;

                    return Ok(true);
                },
                Key::F2 => {
                    self.game_mode = GameMode::PvsP;
                    self.reset()?;

                    return Ok(true);
                },
                Key::Space => {
                    if self.is_marked_cell() {
                        continue;
                    }

                    self.mark_human_step()?;

                    return Ok(true);
                },
                Key::Esc => return Ok(false),
                _ => (),
            }
        }
    }

    fn mark_human_step(&mut self) -> Result<(), Box<dyn Error>> {
        let cell = (self.cursor.y * 3 + self.cursor.x) as usize;
        self.game_field[cell] = if self.is_first_player_step { 
            GameFieldState::Player1
        } else {
            GameFieldState::Player2
        };

        self.ui.mark_human_step(self.is_first_player_step)?;

        Ok(())
    }

    fn inc_hard_level(&mut self) -> bool {
        let is_need_reset = if let HardLevel::Hard = self.hard_level { false } else { true };

        self.hard_level = match self.hard_level {
            HardLevel::Easy => HardLevel::Normal,
            HardLevel::Normal => HardLevel::Hard,
            HardLevel::Hard => HardLevel::Hard,
        };

        is_need_reset
    }

    fn dec_hard_level(&mut self) -> bool {
        let is_need_reset = if let HardLevel::Easy = self.hard_level { false } else { true };

        self.hard_level = match self.hard_level {
            HardLevel::Easy => HardLevel::Easy,
            HardLevel::Normal => HardLevel::Easy,
            HardLevel::Hard => HardLevel::Normal,
        };

        is_need_reset
    }

    fn reset(&mut self) -> Result<(), Box<dyn Error>> {
        self.ui.hide_cursor()?;

        self.game_field = [GameFieldState::Empty; 3*3];
        self.ui.clear_game_field()?;

        if let GameMode::PvsC = self.game_mode {
            self.ui.show_hard_level(self.hard_level.into())?;
        } else {
            self.ui.hide_hard_level()?;
        }

        self.ui.show_cursor()?;

        Ok(())
    }

    fn is_marked_cell(&self) -> bool {
        let cell = (self.cursor.y * 3 + self.cursor.x) as usize;
        
        if let GameFieldState::Empty = self.game_field[cell] { false } else { true }
    }

    fn find_winner(&self) -> Winner {
        // horizontal
        for row in 0..3 {
            let line = &self.game_field[(row * 3)..(row * 3 + 3)];
            if line[0] == line[1] && line[1] == line[2] {
                match line[0] {
                    GameFieldState::Player1 => return Winner::Player1,
                    GameFieldState::Player2 => return Winner::Player2,
                    _ => (),
                }
            }
        }

        // vertical
        for col in 0..3 {
            let mut line = [GameFieldState::Empty; 3];
            for row in 0..3 {
                line[row] = self.game_field[row * 3 + col];
            }
            if line[0] == line[1] && line[1] == line[2] {
                match line[0] {
                    GameFieldState::Player1 => return Winner::Player1,
                    GameFieldState::Player2 => return Winner::Player2,
                    _ => (),
                }
            }
        }

        // main diagonal
        let (x, y, z) = (&self.game_field[0], &self.game_field[4], &self.game_field[8]);
        if x == y && y == z {
            match *x {
                GameFieldState::Player1 => return Winner::Player1,
                GameFieldState::Player2 => return Winner::Player2,
                _ => (),
            }
        }

        // secodary diagonal
        let (x, y, z) = (&self.game_field[2], &self.game_field[4], &self.game_field[6]);
        if x == y && y == z {
            match *x {
                GameFieldState::Player1 => return Winner::Player1,
                GameFieldState::Player2 => return Winner::Player2,
                _ => (),
            }
        }

        // fullfill
        if self.game_field.iter().all(|state| *state != GameFieldState::Empty) {
            return Winner::Draw;
        }

        Winner::Undefined
    }
}