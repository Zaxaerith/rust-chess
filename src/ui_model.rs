//! Frontend-neutral application commands, settings, and read-only snapshots.
use crate::{
    assets::PieceSet,
    game::GameResult,
    i18n::{Language, ReliabilityText},
    preferences::BoardPreferences,
    theme::{BoardStyle, Theme},
};
use shakmaty::{Chess, Color, Position, Role, Square};
use std::time::Duration;

pub struct ViewState {
    pub board_override: Option<shakmaty::Board>,
    pub analysis: crate::analysis_board::Visual,
    pub pos: Chess,
    pub selected: Option<Square>,
    pub last_move: Option<(Square, Square)>,
    pub legal_targets: Vec<Square>,
    pub history_sans: Vec<String>,
    pub ai_thinking: bool,
    pub hint_thinking: bool,
    pub suggestion: Option<(Square, Square, String)>,
    pub promotion: Option<(Square, Square)>,
    pub move_confirmation_pending: bool,
    pub screen: Screen,
    pub settings: Settings,
    pub animations: Vec<PieceAnimView>,
    #[cfg(test)]
    pub resolutions: Vec<(u32, u32)>,
    #[cfg(test)]
    pub refreshes: Vec<u32>,
    #[cfg(test)]
    pub open_dropdown: Option<DropdownKind>,
    #[cfg(test)]
    pub dropdown_scroll: usize,
    #[cfg(test)]
    pub settings_page: SettingsPage,
    #[cfg(test)]
    pub settings_scroll: usize,
    pub game_over_progress: f32,
    #[cfg(test)]
    pub mouse: Option<(f32, f32)>,
    #[cfg(test)]
    pub mouse_pressed: bool,
    #[cfg(test)]
    pub mouse_down: bool,
    #[cfg(test)]
    pub mouse_released: bool,
    pub dragging_from: Option<Square>,
    #[cfg(test)]
    pub menu_time: f32,
    pub white_clock: Duration,
    pub black_clock: Duration,
    pub result: Option<GameResult>,
    pub search_failed: bool,
}

#[derive(Clone, Copy)]
pub struct PieceAnimView {
    pub color: Color,
    pub role: Role,
    pub from: Square,
    pub to: Square,
    pub progress: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Screen {
    Menu,
    Settings,
    Game,
    Replay,
    Library,
    Opening,
    Puzzle,
    Repertoire,
    PositionWorkspace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Shared action vocabulary retained for historical regression adapters"
    )
)]
pub enum SettingsPage {
    Root,
    Board,
    Display,
    Behavior,
    Clock,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreferenceItem {
    BoardStyle,
    PieceSet,
    ZenMode,
    PieceNotation,
    Coordinates,
    MagnifyDraggedPiece,
    DragTarget,
    PieceAnimation,
    ImmersiveMode,
    PieceDestinations,
    BoardHighlights,
    ShowMoveList,
    ClockPosition,
    Premoves,
    Takebacks,
    AutoPromotion,
    AutoThreefold,
    MoveConfirmation,
    ConfirmResignDraw,
    CastlingMethod,
    ChessClockEnabled,
    GiveMoreTime,
    ClockWarning,
    ClockTenths,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    pub mode: Option<Color>,
    pub ai_depth: u32,
    pub resolution: (u32, u32),
    pub fps: u32,
    pub theme: Theme,
    pub board_style: BoardStyle,
    pub piece_set: PieceSet,
    pub language: Language,
    pub flip_for_black: bool,
    pub board: BoardPreferences,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            mode: None,
            ai_depth: 2,
            resolution: (1280, 720),
            fps: 60,
            theme: Theme::DarkPlus,
            board_style: BoardStyle::Classic,
            piece_set: PieceSet::Cburnett,
            language: Language::Chinese,
            flip_for_black: true,
            board: BoardPreferences::default(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "Shared action vocabulary retained for historical regression adapters"
    )
)]
pub enum DropdownKind {
    Mode,
    Difficulty,
    Resolution,
    Fps,
    Theme,
    Language,
    BoardView,
    Preference(PreferenceItem),
}

#[derive(Clone, Copy, Debug)]
#[expect(
    dead_code,
    reason = "Historical wrappers remain tested alongside direct native actions"
)]
pub enum UiAction {
    Record(crate::records_ui::Action),
    StartGame,
    OpenSettings,
    BackToMenu,
    ExitGame,
    SetDifficulty(u32),
    SetResolution((u32, u32)),
    SetFps(u32),
    SetTheme(Theme),
    SetLanguage(Language),
    SetFlipForBlack(bool),
    ToggleDropdown(DropdownKind),
    OpenSettingsPage(SettingsPage),
    SettingsBack,
    SetPreference(PreferenceItem, usize),
    NewGame,
    Undo,
    Hint,
    Mode(Option<Color>),
    PointerDown(Square),
    PointerUp(Option<Square>),
    ConfirmMove,
    CancelMove,
    AddClockTime(Color),
    Promote(Role),
}

/// Logical keys consumed by shared commands, independent of window backends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg(test)]
pub(crate) enum Key {
    Escape,
    Enter,
    Left,
    Right,
    Home,
    End,
    Backspace,
    Delete,
    A,
    V,
}

pub(crate) fn status_text(view: &ViewState) -> String {
    let tr = view.settings.language.text();
    if let Some(result) = view.result {
        let winner_name = |color| {
            if color == Color::White {
                tr.white
            } else {
                tr.black
            }
        };
        let reason = |text| view.settings.language.reliability(text);
        return match result {
            GameResult::Checkmate { winner } => {
                format!("{} {} {}", tr.checkmate, winner_name(winner), tr.wins)
            }
            GameResult::Stalemate => {
                format!("{} · {}", tr.draw, reason(ReliabilityText::Stalemate))
            }
            GameResult::InsufficientMaterial => format!(
                "{} · {}",
                tr.draw,
                reason(ReliabilityText::InsufficientMaterial)
            ),
            GameResult::ThreefoldRepetition => {
                format!("{} · {}", tr.draw, reason(ReliabilityText::Threefold))
            }
            GameResult::FivefoldRepetition => {
                format!("{} · {}", tr.draw, reason(ReliabilityText::Fivefold))
            }
            GameResult::SeventyFiveMoves => format!(
                "{} · {}",
                tr.draw,
                reason(ReliabilityText::SeventyFiveMoves)
            ),
            GameResult::Timeout { loser, draw: false } => format!(
                "{} {} · {}",
                winner_name(!loser),
                tr.wins,
                reason(ReliabilityText::Timeout)
            ),
            GameResult::Timeout { draw: true, .. } => {
                format!("{} · {}", tr.draw, reason(ReliabilityText::TimeoutDraw))
            }
            GameResult::TimeoutUnresolved { .. } => {
                reason(ReliabilityText::TimeoutUnresolved).to_string()
            }
        };
    }
    if view.search_failed {
        return view
            .settings
            .language
            .reliability(ReliabilityText::SearchFailed)
            .to_string();
    }
    if view.ai_thinking {
        return tr.ai_thinking.to_string();
    }
    let turn = if view.pos.turn() == Color::White {
        tr.white
    } else {
        tr.black
    };
    let check = if view.pos.is_check() { tr.check } else { "" };
    format!("{turn}{}{check}", tr.to_move)
}
