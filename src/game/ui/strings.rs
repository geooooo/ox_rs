use const_format::concatcp;

pub const OX_BY_RUST_TEXT: &str = "OX by Rust";

pub const ESC_TEXT: &str = "ESC";
pub const EXIT_TEXT: &str = " - exit";

pub const F1_TEXT: &str = "F1";
pub const P_VS_C_TEXT: &str = " - PvsC";

pub const F2_TEXT: &str = "F2";
pub const P_VS_P_TEXT: &str = " - PvsP";

pub const SWITCH_GAME_MODE_TEXT: &str = "Switch game mode ";
pub const OR_TEXT: &str = " or ";
pub const DOT3_TEXT: &str = "...";

pub const SPACE_TEXT: &str = "Space";
pub const SET_POINT_TEXT: &str = " - set point";

pub const U_TEXT: &str = "U";
pub const UP_LEVEL_TEXT: &str = " - up level";

pub const D_TEXT: &str = "D";
pub const DOWN_LEVEL_TEXT: &str = " - down level";

pub const MOVE_CURSOR_TEXT: &str = "Move cursor";
pub const ARROW_UP_TEXT: &str = "^";
pub const ARROWS_LEFT_RIGHT_TEXT: &str = "<- | ->";

pub const PLAYER1_TEXT: &str = "Player 1";
pub const PLAYER2_TEXT: &str = "Player 2";
pub const GAMES_COUNT_WITH_SEP_TEXT: &str = "Games count: ";
pub const PLAYER1_WITH_SEP_TEXT: &str = concatcp!(PLAYER1_TEXT, ": ");
pub const PLAYER2_WITH_SEP_TEXT: &str = concatcp!(PLAYER2_TEXT, ": ");
pub const PLAYER1_STEP_TEXT: &str = concatcp!(PLAYER1_MARKER, " -> ", PLAYER1_TEXT);
pub const PLAYER2_STEP_TEXT: &str = concatcp!(PLAYER2_MARKER, " -> ", PLAYER2_TEXT);

pub const COMPUTER_LEVEL_TEXT: &str = "Computer level - ";
pub const EASY_TEXT: &str = "EASY  ";
pub const NORMAL_TEXT: &str = "NORMAL";
pub const HARD_TEXT: &str = "HARD  ";

pub const PLAYER1_MARKER: &str = "O";
pub const PLAYER2_MARKER: &str = "X";
pub const HR_LINE: &str = "═";
pub const VR_LINE: &str = "║";
pub const CR_LINE: &str = "╬";

pub const GAME_FIELD: [&str; 5] = [
    concatcp!(" ", VR_LINE, " ", VR_LINE, " "),
    concatcp!(HR_LINE, CR_LINE, HR_LINE, CR_LINE, HR_LINE),
    concatcp!(" ", VR_LINE, " ", VR_LINE, " "),
    concatcp!(HR_LINE, CR_LINE, HR_LINE, CR_LINE, HR_LINE),
    concatcp!(" ", VR_LINE, " ", VR_LINE, " "),
];