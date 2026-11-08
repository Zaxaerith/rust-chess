//! Native presentation. Rules, clocks, workers and archives belong to shared App.
use std::{sync::Arc, time::Duration};

use crate::{
    analysis_ui::Action as AnalysisAction,
    assets::{self, PieceSet},
    gpui_layout::{
        BoardGeometry, FOOTER, HEADER, MARGIN, PANEL_BREAKPOINT, PANEL_WIDTH, PLAYER_HEIGHT,
        TOOLBAR_GAP, TOOLBAR_HEIGHT, WorkspaceGeometry,
    },
    i18n::Language,
    native_adapter::{Decision, Intent, Modal, NativeAdapter},
    position_workspace::{
        Action as WorkspaceAction, Field as WorkspaceField, Mode as WorkspaceMode,
    },
    theme::{BoardStyle, Theme},
    ui_model::{PreferenceItem, Screen, UiAction, ViewState},
};
use gpui_kit::base::FocusTrapElement;
use gpui_kit::component::input::{Input as KitInput, InputState as KitInputState};
use gpui_kit::component::{Disableable, IconName};
use gpui_kit::{
    component::button::{Button, ButtonVariants},
    prelude::*,
    *,
};
use shakmaty::{Color, Piece, Position, Role, Square};

#[path = "gpui/board.rs"]
mod board;
#[path = "gpui/components.rs"]
mod components;
#[path = "gpui/game.rs"]
mod game;
#[path = "gpui/home.rs"]
mod home;
#[path = "gpui/modal.rs"]
mod modal;
#[path = "gpui/position.rs"]
mod position;
#[path = "gpui/settings.rs"]
mod settings;

#[path = "gpui/analysis.rs"]
mod analysis;
#[path = "gpui/library.rs"]
mod library;
#[path = "gpui/opening.rs"]
mod opening;
#[path = "gpui/puzzle.rs"]
mod puzzle;
#[path = "gpui/records.rs"]
mod records;
#[path = "gpui/repertoire.rs"]
mod repertoire;
#[path = "gpui/replay.rs"]
mod replay;
#[path = "gpui/review.rs"]
mod review;
#[path = "gpui/training.rs"]
mod training;

#[path = "gpui/theme.rs"]
mod theme;
use theme::{Tokens, apply_theme};

#[path = "gpui/shell.rs"]
mod shell;

const RADIUS: f32 = 4.;
const BUTTON_HEIGHT: f32 = 30.;
const TEXT_SIZE: f32 = 13.;

#[derive(Clone, Copy)]
enum Command {
    Intent(Intent),
    Action(UiAction),
    Continue,
    Resume,
    Later,
    Decide(Decision),
    Flip,
    Panel,
    Workspace(WorkspaceAction),
    WorkspacePromote(Role),
    Analysis(AnalysisAction),
    Advanced(crate::advanced_app::Action),
    Record(crate::records_ui::Action),
    Library(crate::library_app::Action),
    SearchLibrary,
    ReplayTab(ReplayTab),
    ReplayPane,
    CancelImport,
    GameAnalysis,
    Opening(crate::opening_app::Action),
    SearchOpening,
    Puzzle(crate::puzzle_app::Action),
    Repertoire(crate::repertoire_app::Action),
    TrainingPane,
    DismissDetails,
    GameFiles,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ReplayTab {
    Tree,
    Notes,
    Analysis,
    Review,
}

fn command_allowed(adapter: &NativeAdapter, command: Command) -> bool {
    if adapter.close_ready {
        return false;
    }
    if adapter.modal.is_some() {
        return matches!(
            command,
            Command::Resume | Command::Later | Command::Decide(_)
        );
    }
    if adapter.app.records.fen_input.is_some() {
        return matches!(
            command,
            Command::Record(
                crate::records_ui::Action::ApplyFen
                    | crate::records_ui::Action::PasteFen
                    | crate::records_ui::Action::Cancel
            )
        );
    }
    if adapter.app.screen == Screen::Repertoire {
        use crate::repertoire_app::{Action as R, Confirm};
        if let Some(confirm) = adapter.app.repertoire.confirm {
            return matches!(
                (confirm, command),
                (
                    Confirm::Progress,
                    Command::Repertoire(R::SaveProgress | R::DiscardProgress | R::KeepEdit)
                ) | (
                    Confirm::Leave,
                    Command::Repertoire(R::SaveRoute | R::DiscardEdit | R::KeepEdit)
                ) | (
                    Confirm::Book | Confirm::Route,
                    Command::Repertoire(R::ConfirmRemove | R::CancelRemove)
                )
            );
        }
        if adapter.app.repertoire.input.is_some() {
            return matches!(command, Command::Repertoire(R::ApplyText | R::CancelText));
        }
        if adapter.app.repertoire.pending_backup.is_some() {
            return matches!(
                command,
                Command::Repertoire(R::ImportNew | R::ImportMerge | R::CancelImport)
            );
        }
    }
    if matches!(adapter.app.screen, Screen::Puzzle | Screen::Repertoire)
        && adapter.view().promotion.is_some()
    {
        return matches!(command, Command::Action(UiAction::Promote(_)));
    }
    if adapter.app.library.busy() {
        return matches!(command, Command::CancelImport);
    }
    if adapter.app.screen == Screen::PositionWorkspace {
        if adapter.app.workspace.promotion.is_some() {
            return matches!(
                command,
                Command::WorkspacePromote(_) | Command::Workspace(WorkspaceAction::CancelPromotion)
            );
        }
        if adapter.app.workspace.pending.is_some() {
            return matches!(
                command,
                Command::Workspace(
                    WorkspaceAction::Save
                        | WorkspaceAction::Discard
                        | WorkspaceAction::Keep
                        | WorkspaceAction::CancelInput
                )
            );
        }
        if adapter.app.workspace.input.is_some() {
            return matches!(
                command,
                Command::Workspace(
                    WorkspaceAction::Apply
                        | WorkspaceAction::Paste
                        | WorkspaceAction::CancelInput
                        | WorkspaceAction::Back
                )
            );
        }
    }
    if adapter.app.advanced.pending.is_some() {
        return matches!(
            command,
            Command::Advanced(
                crate::advanced_app::Action::CancelExit
                    | crate::advanced_app::Action::Discard
                    | crate::advanced_app::Action::ExportExit
            )
        );
    }
    if adapter.app.screen == Screen::PositionWorkspace && adapter.app.workspace.promotion.is_some()
    {
        return matches!(
            command,
            Command::WorkspacePromote(_) | Command::Workspace(WorkspaceAction::CancelPromotion)
        );
    }
    if adapter.app.advanced.editor.is_some() {
        return matches!(
            command,
            Command::Advanced(
                crate::advanced_app::Action::Apply
                    | crate::advanced_app::Action::CancelEdit
                    | crate::advanced_app::Action::ToggleBefore
                    | crate::advanced_app::Action::Clear
            )
        );
    }
    if adapter.app.library.remove.is_some() {
        return matches!(
            command,
            Command::Library(
                crate::library_app::Action::ConfirmRemove
                    | crate::library_app::Action::CancelRemove
            )
        );
    }
    if adapter.modal.is_some() {
        return matches!(
            command,
            Command::Resume | Command::Later | Command::Decide(_)
        );
    }
    if adapter.app.promotion.is_some() || adapter.app.pending_move.is_some() {
        return matches!(
            command,
            Command::Action(UiAction::Promote(_) | UiAction::ConfirmMove | UiAction::CancelMove)
        );
    }
    true
}

struct Images {
    pieces: Vec<Arc<Image>>,
    brand: [Arc<Image>; 2],
}
impl Images {
    fn new() -> Self {
        let mut pieces = Vec::with_capacity(60);
        for set in PieceSet::ALL {
            for color in [Color::White, Color::Black] {
                for role in [
                    Role::Pawn,
                    Role::Knight,
                    Role::Bishop,
                    Role::Rook,
                    Role::Queen,
                    Role::King,
                ] {
                    pieces.push(Arc::new(Image::from_bytes(
                        ImageFormat::Png,
                        assets::native_piece_png(set, color, role).to_vec(),
                    )));
                }
            }
        }
        Self {
            pieces,
            brand: assets::native_brand_pngs()
                .map(|b| Arc::new(Image::from_bytes(ImageFormat::Png, b.to_vec()))),
        }
    }
    fn piece(&self, set: PieceSet, piece: Piece) -> Arc<Image> {
        let style = PieceSet::ALL.iter().position(|s| *s == set).unwrap_or(0);
        let color = if piece.color == Color::White { 0 } else { 6 };
        let role = match piece.role {
            Role::Pawn => 0,
            Role::Knight => 1,
            Role::Bishop => 2,
            Role::Rook => 3,
            Role::Queen => 4,
            Role::King => 5,
        };
        self.pieces[style * 12 + color + role].clone()
    }
}

struct Studio {
    adapter: NativeAdapter,
    images: Images,
    focus: FocusHandle,
    dialog_focus: FocusHandle,
    had_dialog: bool,
    modal_kind: u8,
    _ticker: Task<()>,
    closing: bool,
    flipped: bool,
    panel: bool,
    pointer: Point<Pixels>,
    drag_anchor: Option<Point<Pixels>>,
    error: Option<String>,
    text_input: Entity<KitInputState>,
    note_input: Entity<gpui_kit::component::input::TextareaState>,
    replay_tab: ReplayTab,
    game_analysis: bool,
    opening_pane: bool,
    opening_input: Entity<KitInputState>,
    replay_tree_full: bool,
    replay_rows: Vec<(usize, usize)>,
    training_pane: bool,
    training_details: bool,
    game_files: bool,
}
impl Studio {
    fn new(adapter: NativeAdapter, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let weak = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            shell::exit_event("close_requested");
            let _ = weak.update(cx, |this, cx| {
                this.sync_note(cx);
                this.adapter.request(Intent::Close);
                cx.notify();
            });
            // Always veto WM_CLOSE. Only the ticker removes the GPUI window,
            // after the save guard and managed worker cleanup have completed.
            false
        });
        let ticker = cx.spawn_in(window, async move |this, cx| {
            loop {
                let interval = this
                    .update(cx, |this, _| {
                        Duration::from_secs_f64(1. / this.adapter.app.settings.fps.max(1) as f64)
                    })
                    .unwrap_or(Duration::from_millis(16));
                cx.background_executor().timer(interval).await;
                let keep_running = this.update_in(cx, |this, window, cx| {
                    this.sync_note(cx);
                    this.adapter.tick();
                    if this.adapter.close_ready && !this.closing {
                        this.closing = true;
                        shell::exit_event("close_authorized");
                    }
                    if this.adapter.finish_close() {
                        shell::exit_event("managed_cleanup_complete");
                        window.remove_window();
                        return false;
                    }
                    cx.notify();
                    true
                });
                if !matches!(keep_running, Ok(true)) {
                    break;
                }
            }
        });
        let focus = cx.focus_handle();
        let dialog_focus = cx.focus_handle();
        let note_input =
            cx.new(|cx| gpui_kit::component::input::TextareaState::new(window, cx).rows(8));
        let text_input = cx.new(|cx| KitInputState::new(window, cx));
        let opening_input = cx.new(|cx| KitInputState::new(window, cx));
        focus.focus(window, cx);
        apply_theme(adapter.app.settings.theme, cx);
        Self {
            adapter,
            images: Images::new(),
            focus,
            dialog_focus,
            had_dialog: false,
            modal_kind: 0,
            _ticker: ticker,
            closing: false,
            flipped: false,
            panel: true,
            pointer: Point::default(),
            drag_anchor: None,
            error: None,
            text_input,
            note_input,
            replay_tab: ReplayTab::Tree,
            game_analysis: false,
            opening_pane: false,
            opening_input,
            replay_tree_full: false,
            replay_rows: Vec::new(),
            training_pane: false,
            training_details: false,
            game_files: false,
        }
    }
    fn command(&mut self, command: Command, window: &mut Window, cx: &mut Context<Self>) {
        if self.game_files
            && self.adapter.modal.is_none()
            && !matches!(command, Command::GameFiles | Command::Record(_))
        {
            return;
        }
        if self.training_details
            && !matches!(command, Command::DismissDetails)
            && self.adapter.modal.is_none()
            && !self.adapter.app.repertoire.modal()
        {
            return;
        }
        if !command_allowed(&self.adapter, command) {
            return;
        }
        self.drag_anchor = None;
        match command {
            Command::Intent(i) => self.adapter.request(i),
            Command::Action(a) => self.adapter.dispatch(a),
            Command::Continue => self.adapter.continue_game(),
            Command::Resume => {
                if let Err(e) = self.adapter.resume_saved() {
                    self.error = Some(e);
                }
            }
            Command::Later => self.adapter.later_resume(),
            Command::Decide(d) => self.adapter.resolve(d),
            Command::Flip => self.flipped = !self.flipped,
            Command::Panel => self.panel = !self.panel,
            Command::Workspace(action) => {
                let has_input = self.adapter.app.workspace.input.is_some();
                if has_input && matches!(action, WorkspaceAction::Apply | WorkspaceAction::Paste) {
                    let value = self.text_input.read(cx).value().to_string();
                    if let Some(input) = &mut self.adapter.app.workspace.input {
                        input.text = value;
                        input.cursor = input.text.len();
                    }
                }
                self.adapter.app.handle_workspace_action(action);
                if let Some(input) = &self.adapter.app.workspace.input {
                    let value = input.text.clone();
                    self.text_input
                        .update(cx, |state, cx| state.set_value(value, window, cx));
                    self.text_input
                        .update(cx, |state, cx| state.focus(window, cx));
                }
            }
            Command::WorkspacePromote(role) => self.adapter.app.workspace_promote(role),
            Command::Analysis(action) => self.adapter.analysis_action(action),
            Command::Advanced(action) => {
                if action == crate::advanced_app::Action::Play {
                    self.adapter.app.records.message = None;
                }
                self.sync_note(cx);
                self.adapter.app.handle_advanced_action(action);
                if let Some(e) = &self.adapter.app.advanced.editor {
                    let value = e.text.clone();
                    self.note_input.update(cx, |state, cx| {
                        state.set_value(value, window, cx);
                        state.focus(window, cx);
                    });
                }
            }
            Command::Record(a) => {
                if matches!(a, crate::records_ui::Action::ApplyFen) {
                    self.adapter.app.records.fen_input =
                        Some(self.text_input.read(cx).value().to_string());
                }
                self.adapter.app.records.message = None;
                self.adapter.app.handle_record_action(a);
                self.game_files = false;
                if let Some(value) = &self.adapter.app.records.fen_input {
                    let value = value.clone();
                    self.text_input.update(cx, |s, cx| {
                        s.set_value(value, window, cx);
                        s.focus(window, cx);
                    });
                }
            }
            Command::Library(a) => {
                self.adapter.app.handle_library_action(a);
                if matches!(
                    a,
                    crate::library_app::Action::Enter | crate::library_app::Action::Clear
                ) {
                    let query = self.adapter.app.library.query.clone();
                    self.text_input
                        .update(cx, |state, cx| state.set_value(query, window, cx));
                }
            }
            Command::SearchLibrary => {
                let value = self.text_input.read(cx).value().to_string();
                if value.len() > 512 || value.chars().any(char::is_control) {
                    self.adapter.app.library.error =
                        Some("Search requires at most 512 UTF-8 bytes without controls".into());
                    return;
                }
                self.adapter.app.library.query = value;
                self.adapter.app.library.refresh();
            }
            Command::CancelImport => self.adapter.app.cancel_library_import(),
            Command::ReplayPane => {
                if self.adapter.app.screen == Screen::Opening {
                    self.opening_pane = !self.opening_pane;
                } else {
                    self.replay_tree_full = !self.replay_tree_full;
                }
            }
            Command::ReplayTab(tab) => {
                self.replay_tab = tab;
                self.adapter
                    .app
                    .handle_review_action(if tab == ReplayTab::Review {
                        crate::review_ui::ReviewAction::Open
                    } else {
                        crate::review_ui::ReviewAction::Back
                    });
                if tab == ReplayTab::Analysis {
                    self.adapter.app.analysis.panel = true;
                }
            }
            Command::GameAnalysis => {
                self.game_analysis = !self.game_analysis;
                self.adapter.app.analysis.panel = self.game_analysis;
                if !self.game_analysis {
                    self.adapter.app.cancel_analysis();
                }
                self.panel = true;
            }
            Command::Opening(action) => {
                self.adapter.app.handle_opening_action(action);
                if matches!(
                    action,
                    crate::opening_app::Action::Clear | crate::opening_app::Action::Enter
                ) {
                    let value = self.adapter.app.opening.query.clone();
                    self.opening_input
                        .update(cx, |s, cx| s.set_value(value, window, cx));
                }
            }
            Command::SearchOpening => {
                let value = self.opening_input.read(cx).value().to_string();
                if value.len() <= 512 && !value.chars().any(char::is_control) {
                    let o = &mut self.adapter.app.opening;
                    o.query = value;
                    if let Some(b) = &o.book {
                        o.found = b.search(&o.query);
                    }
                    o.scroll = 0;
                } else {
                    self.adapter.app.opening.error =
                        Some("Search requires at most 512 UTF-8 bytes without controls".into());
                }
            }
            Command::Puzzle(action) => {
                if action == crate::puzzle_app::Action::Enter {
                    self.training_pane = false;
                }
                self.adapter.puzzle_action(action);
                self.training_details = action == crate::puzzle_app::Action::Details;
            }
            Command::Repertoire(action) => {
                if matches!(
                    action,
                    crate::repertoire_app::Action::Enter
                        | crate::repertoire_app::Action::Edit
                        | crate::repertoire_app::Action::Train
                        | crate::repertoire_app::Action::FromOpening
                        | crate::repertoire_app::Action::FromLibrary
                ) {
                    self.training_pane = false;
                }
                self.sync_note(cx);
                self.adapter.repertoire_action(action);
                if let Some(input) = &self.adapter.app.repertoire.input {
                    let value = input.text.clone();
                    let focus = self.adapter.app.repertoire.confirm.is_none();
                    self.note_input.update(cx, |s, cx| {
                        s.set_value(value, window, cx);
                        if focus {
                            s.focus(window, cx);
                        }
                    });
                }
                self.training_details = matches!(
                    action,
                    crate::repertoire_app::Action::Details | crate::repertoire_app::Action::Reveal
                ) || (self.adapter.app.screen != Screen::Repertoire
                    && self.adapter.app.repertoire.error.is_some());
            }
            Command::TrainingPane => self.training_pane = !self.training_pane,
            Command::DismissDetails => {
                self.training_details = false;
                self.adapter.app.records.message = None;
            }
            Command::GameFiles => self.game_files = !self.game_files,
        }
        if let Some((width, height)) = self.adapter.app.window_resize_requested.take() {
            window.resize(size(px(width as f32), px(height as f32)));
        }
        if self.adapter.app.screen != Screen::Opening {
            self.adapter.app.opening.cancel();
        }
        if self.adapter.app.screen == Screen::Replay {
            analysis::sync_replay_panels(&mut self.adapter.app, self.replay_tab);
        } else if self.adapter.app.screen == Screen::Game {
            self.adapter.app.analysis.panel = self.game_analysis;
            self.adapter.app.review.panel = false;
        }
        self.adapter.app.poll_analysis();
        self.refresh_replay_rows();
        apply_theme(self.adapter.app.settings.theme, cx);
        cx.notify();
    }
}
impl Drop for Studio {
    fn drop(&mut self) {
        shell::exit_event("studio_dropped");
    }
}
fn session_words(language: Language) -> (&'static str, &'static str) {
    match language {
        Language::Chinese => ("暂无着法", "临时对局 · 不保存"),
        Language::TraditionalChinese => ("尚無著法", "臨時對局 · 不儲存"),
        Language::English => ("No moves yet", "Temporary game · not saved"),
        Language::French => ("Aucun coup", "Partie temporaire · non enregistrée"),
        Language::Spanish => ("Aún no hay jugadas", "Partida temporal · sin guardar"),
        Language::Latin => ("Nulli motus", "Ludus temporarius · non servatur"),
        Language::Japanese => ("まだ指し手がありません", "一時対局 · 保存されません"),
        Language::Korean => ("아직 수가 없습니다", "임시 대국 · 저장 안 됨"),
        Language::German => ("Noch keine Züge", "Temporäre Partie · nicht gespeichert"),
        Language::Italian => ("Nessuna mossa", "Partita temporanea · non salvata"),
        Language::Russian => ("Ходов пока нет", "Временная партия · без сохранения"),
    }
}

fn is_chinese(language: Language) -> bool {
    matches!(language, Language::Chinese | Language::TraditionalChinese)
}

pub fn run(poc: bool) {
    shell::run(poc);
}

#[cfg(test)]
mod tests {
    use super::{Command, command_allowed};
    use crate::{
        native_adapter::{Decision, Intent, NativeAdapter},
        position_workspace::Action as WorkspaceAction,
        ui_model::UiAction,
    };
    use shakmaty::{Role, Square};

    #[test]
    fn lifecycle_modal_blocks_background_keyboard_commands() {
        let mut adapter = NativeAdapter::new(true);
        adapter.request(Intent::Start);
        adapter.request(Intent::Close);
        for command in [
            Command::Flip,
            Command::Panel,
            Command::GameAnalysis,
            Command::Opening(crate::opening_app::Action::Enter),
            Command::Analysis(crate::analysis_ui::Action::Review(
                crate::review_ui::ReviewAction::Start,
            )),
            Command::Continue,
            Command::Intent(Intent::Settings),
            Command::Action(UiAction::Undo),
        ] {
            assert!(!command_allowed(&adapter, command));
        }
        assert!(command_allowed(&adapter, Command::Decide(Decision::Cancel)));
        adapter.resolve(Decision::Cancel);
        assert!(command_allowed(&adapter, Command::Action(UiAction::Undo)));
    }

    #[test]
    fn promotion_and_confirmation_only_accept_their_own_commands() {
        let mut adapter = NativeAdapter::new(true);
        adapter.request(Intent::Start);
        adapter
            .app
            .import_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1")
            .unwrap();
        adapter.app.settings.board.move_confirmation = true;
        adapter.dispatch(UiAction::PointerDown(Square::A7));
        adapter.dispatch(UiAction::PointerUp(Some(Square::A8)));
        assert!(adapter.app.promotion.is_some());
        assert!(!command_allowed(&adapter, Command::Action(UiAction::Undo)));
        assert!(!command_allowed(&adapter, Command::Intent(Intent::Menu)));
        assert!(command_allowed(
            &adapter,
            Command::Action(UiAction::Promote(Role::Rook))
        ));
        adapter.dispatch(UiAction::Promote(Role::Rook));
        assert!(adapter.app.pending_move.is_some());
        assert!(!command_allowed(&adapter, Command::Continue));
        assert!(command_allowed(
            &adapter,
            Command::Action(UiAction::ConfirmMove)
        ));
    }

    #[test]
    fn workspace_input_navigation_and_promotion_are_modal_scoped() {
        use crate::{
            position_workspace::{Field, Input, Mode},
            ui_model::Screen,
        };

        let mut adapter = NativeAdapter::new(true);
        adapter.app.screen = Screen::PositionWorkspace;
        adapter.app.workspace.mode = Mode::Edit;
        adapter.app.workspace.input = Some(Input {
            field: Field::Fen,
            text: "8/8/8/8/8/8/8/8 w - - 0 1".into(),
            cursor: 27,
        });
        assert!(command_allowed(
            &adapter,
            Command::Workspace(WorkspaceAction::Apply)
        ));
        assert!(!command_allowed(
            &adapter,
            Command::Workspace(WorkspaceAction::Starting)
        ));

        adapter.app.workspace.input = None;
        adapter.app.workspace.promotion = Some((Square::A7, Square::A8));
        assert!(command_allowed(
            &adapter,
            Command::WorkspacePromote(Role::Knight)
        ));
        assert!(!command_allowed(
            &adapter,
            Command::Workspace(WorkspaceAction::Back)
        ));
        assert!(command_allowed(
            &adapter,
            Command::Workspace(WorkspaceAction::CancelPromotion)
        ));
    }
}
