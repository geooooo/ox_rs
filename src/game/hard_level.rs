use super::ui;

#[derive(Copy, Clone)]
pub enum HardLevel {
    Easy,
    Normal,
    Hard,
}

impl Into<&str> for HardLevel {
    fn into(self) -> &'static str {
         match self {
            HardLevel::Easy => ui::EASY_TEXT,
            HardLevel::Normal => ui::NORMAL_TEXT,
            HardLevel::Hard => ui::HARD_TEXT,   
        }
    }
}



