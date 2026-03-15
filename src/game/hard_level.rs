use super::ui;

#[derive(Copy, Clone, Eq, PartialEq)]
pub enum HardLevel {
    Easy = 75,
    Normal = 50,
    Hard = 15,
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



