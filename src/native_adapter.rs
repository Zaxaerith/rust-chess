//! Small application boundary shared by native frontends. Chess moves, clocks,
//! AI workers and autosave continue to belong to the existing `App`.
use crate::{
    App, Color, Instant,
    ui_model::{Screen, Settings, UiAction, ViewState},
};

#[cfg(test)]
mod m4_tests {
    use super::*;
    #[test]
    fn replay_view_and_dirty_navigation_never_change_live_game() {
        let mut adapter = NativeAdapter::new(true);
        let position = adapter.app.pos.clone();
        let clocks = adapter.app.clocks;
        adapter
            .app
            .import_annotated_bytes(b"[Result \"*\"]\n\n1. e4 (1. d4 d5) e5 *")
            .unwrap();
        adapter
            .app
            .handle_advanced_action(crate::advanced_app::Action::Node(2));
        assert_eq!(
            adapter.view().pos,
            *adapter.app.records.replay.as_ref().unwrap().position()
        );
        adapter
            .app
            .handle_advanced_action(crate::advanced_app::Action::Comment);
        adapter.app.advanced.editor.as_mut().unwrap().text = "Unicode: 棋谱 α".into();
        adapter
            .app
            .handle_advanced_action(crate::advanced_app::Action::Apply);
        for intent in [Intent::Settings, Intent::Menu, Intent::Close] {
            adapter.request(intent);
            assert!(adapter.app.advanced.pending.is_some());
            assert!(!adapter.close_ready);
            assert_eq!(adapter.app.screen, Screen::Replay);
            adapter
                .app
                .handle_advanced_action(crate::advanced_app::Action::CancelExit);
        }
        assert_eq!(adapter.app.pos, position);
        assert_eq!(adapter.app.clocks, clocks);
    }
    #[test]
    fn cancelling_collection_retains_committed_prefix() {
        use std::sync::atomic::{AtomicBool, Ordering};
        let root = std::env::current_dir()
            .unwrap()
            .join("target/m4-qa/tests")
            .join(format!(
                "{}",
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ));
        std::fs::create_dir_all(&root).unwrap();
        let mut library = crate::library::Library::open(root.clone()).unwrap();
        let cancel = AtomicBool::new(false);
        let report = library.import_cancellable(
            b"[Result \"*\"]\n\n1. e4 *\n\n[Result \"*\"]\n\n1. d4 *",
            &cancel,
            |_| cancel.store(true, Ordering::Relaxed),
        );
        assert_eq!(report.added, 1);
        assert!(report.error.unwrap().contains("cancelled"));
        assert_eq!(
            crate::library::Library::open(root).unwrap().entries.len(),
            1
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Intent {
    Start,
    New,
    Menu,
    Settings,
    Close,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Decision {
    Save,
    Discard,
    Cancel,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Modal {
    Resume,
    Confirm(Intent),
}

pub(crate) struct NativeAdapter {
    pub(crate) app: App,
    pub(crate) modal: Option<Modal>,
    pub(crate) close_ready: bool,
    pub(crate) poc: bool,
    close_after_import: bool,
}

impl NativeAdapter {
    pub(crate) fn new(poc: bool) -> Self {
        // In POC mode even settings are defaults: no user configuration or
        // archive is read, and no persistent engine is ever initialized.
        let mut app = if poc {
            App::with_settings(Settings::default())
        } else {
            App::new()
        };
        if poc {
            app.library.root = Some(
                std::env::temp_dir()
                    .join("rust-chess-poc")
                    .join(std::process::id().to_string())
                    .join("library-v1"),
            );
        }
        if !poc {
            app.init_persistence();
        }
        let modal = app.records.resume.is_some().then_some(Modal::Resume);
        Self {
            app,
            modal,
            close_ready: false,
            poc,
            close_after_import: false,
        }
    }

    pub(crate) fn view(&self) -> ViewState {
        let mut view = self.app.view_state(None, false, false, false);
        self.app.workspace_view(&mut view);
        if self.app.screen == Screen::Replay {
            self.app.replay_view(&mut view);
        }
        view
    }

    /// Called from the GPUI entity timer, outside Render. All worker reads use
    /// the existing nonblocking receivers; no UCI process is auto-enabled.
    pub(crate) fn tick(&mut self) {
        // Workspace confirmation is resolved by the shared app state machine.
        // Once that intent requests Quit, route it through the native close
        // guard as well so an active game still gets its existing save prompt.
        if self.app.take_exit_requested() {
            self.request(Intent::Close);
            return;
        }
        if self.modal.is_some() || self.close_ready {
            self.app.clock_last_tick = Instant::now();
            return;
        }
        self.app.poll_library();
        if self.close_after_import && !self.app.library.busy() {
            self.close_after_import = false;
            self.request(Intent::Close);
        }
        self.app.tick_replay_at(Instant::now());
        self.app.poll_ai();
        self.app.poll_hint();
        self.app.poll_analysis();
        self.app.periodic_save();
        self.app.animations.retain(|a| !a.done(Instant::now()));
    }

    pub(crate) fn dispatch(&mut self, action: UiAction) {
        if self.modal.is_some() || self.close_ready {
            return;
        }
        match action {
            UiAction::StartGame => self.request(Intent::Start),
            UiAction::NewGame => self.request(Intent::New),
            UiAction::BackToMenu => self.request(Intent::Menu),
            UiAction::OpenSettings => self.request(Intent::Settings),
            UiAction::ExitGame => self.request(Intent::Close),
            _ if self.poc => self.dispatch_ephemeral(action),
            _ => self.app.handle_action(action),
        }
    }

    fn dispatch_ephemeral(&mut self, action: UiAction) {
        // Shared action handlers intentionally save preferences. The technical
        // POC changes only these preference values in memory; game actions still
        // call the exact shared implementation and have no autosave destination.
        match action {
            UiAction::SetDifficulty(depth) => self.app.settings.ai_depth = depth.clamp(1, 5),
            UiAction::SetResolution(resolution) => self.app.settings.resolution = resolution,
            UiAction::SetFps(fps) => self.app.settings.fps = fps,
            UiAction::SetTheme(theme) => self.app.settings.theme = theme,
            UiAction::SetLanguage(language) => self.app.settings.language = language,
            UiAction::SetFlipForBlack(enabled) => self.app.settings.flip_for_black = enabled,
            UiAction::SetPreference(item, value) => self.app.set_preference(item, value),
            UiAction::Mode(mode) => {
                self.app.settings.mode = mode;
                if self.app.screen == Screen::Game {
                    self.app.change_mode(mode);
                }
            }
            // File dialogs and the advanced modules have not migrated in M2.
            UiAction::Record(_) => {}
            _ => self.app.handle_action(action),
        }
    }

    pub(crate) fn request(&mut self, intent: Intent) {
        if self.close_ready {
            return;
        }
        if self.app.library.busy() {
            if intent == Intent::Close {
                self.app.cancel_library_import();
                self.close_after_import = true;
            }
            return;
        }
        if intent != Intent::Close {
            let action = match intent {
                Intent::Start => UiAction::StartGame,
                Intent::New => UiAction::NewGame,
                Intent::Menu => UiAction::BackToMenu,
                Intent::Settings => UiAction::OpenSettings,
                Intent::Close => unreachable!(),
            };
            if self
                .app
                .defer_replay_loss(crate::advanced_app::Intent::Ui(action))
            {
                return;
            }
        }
        if intent == Intent::Close
            && self
                .app
                .defer_workspace_loss(crate::advanced_app::Intent::Quit)
        {
            return;
        }
        if intent == Intent::Close
            && self
                .app
                .defer_replay_loss(crate::advanced_app::Intent::Quit)
        {
            return;
        }
        // Closing an untouched startup prompt never writes its existing save.
        if intent == Intent::Close && !self.app.records.has_game {
            self.modal = None;
            self.close_ready = true;
            return;
        }
        if self.modal.is_some() {
            return;
        }
        if matches!(intent, Intent::Start | Intent::New) && self.app.records.resume.is_some() {
            self.modal = Some(Modal::Resume);
            return;
        }
        self.app.tick_clock();
        self.app.dragging_from = None;
        // back_to_menu historically saves during its transition. Resolve that
        // write first, so an error cannot move the user away from the game.
        if intent == Intent::Menu && self.app.records.has_game && !self.save() {
            self.modal = Some(Modal::Confirm(intent));
            return;
        }
        if (matches!(intent, Intent::Start | Intent::New | Intent::Close)
            && self.app.records.has_game)
            || self.app.records.save_error.is_some()
        {
            self.modal = Some(Modal::Confirm(intent));
        } else {
            self.perform(intent);
        }
    }

    pub(crate) fn resolve(&mut self, decision: Decision) {
        let Some(modal) = self.modal else {
            return;
        };
        self.app.clock_last_tick = Instant::now();
        match modal {
            Modal::Resume => match decision {
                Decision::Save => {
                    let _ = self.resume_saved();
                }
                Decision::Discard => {
                    // Explicit startup replacement. Existing persistence saves
                    // the previous valid archive to .bak before replacing it.
                    self.app.records.resume = None;
                    self.app.records.resume_prompt = false;
                    self.modal = None;
                    self.perform(Intent::Start);
                }
                Decision::Cancel => self.later_resume(),
            },
            Modal::Confirm(intent) => match decision {
                Decision::Cancel => self.modal = None,
                Decision::Save => {
                    if self.save() {
                        self.modal = None;
                        self.perform(intent);
                    }
                }
                Decision::Discard => {
                    self.modal = None;
                    self.perform(intent);
                }
            },
        }
    }

    /// Save failure leaves both the pending intent and the in-memory game intact.
    pub(crate) fn save(&mut self) -> bool {
        if self.poc || !self.app.records.has_game {
            return true;
        }
        if self.app.records.save_path.is_none() {
            let message = "Autosave destination is unavailable".to_owned();
            self.app.records.save_error = Some(message.clone());
            self.app.records.message = Some(message);
            return false;
        }
        self.app.save_session();
        self.app.records.save_error.is_none()
    }

    pub(crate) fn resume_saved(&mut self) -> Result<(), String> {
        let Some(snapshot) = self.app.records.resume.clone() else {
            return Ok(());
        };
        match self.app.restore_snapshot(snapshot) {
            Ok(()) => {
                self.modal = None;
                Ok(())
            }
            Err(error) => {
                self.app.records.message = Some(error.clone());
                Err(error)
            }
        }
    }

    pub(crate) fn later_resume(&mut self) {
        self.modal = None;
        self.app.records.resume_prompt = false;
        self.app.clock_last_tick = Instant::now();
    }

    pub(crate) fn continue_game(&mut self) {
        if self.modal.is_some() || self.close_ready {
            return;
        }
        if self.app.records.resume.is_some() {
            self.modal = Some(Modal::Resume);
        } else if self.app.records.has_game {
            self.app.screen = Screen::Game;
            self.app.clock_last_tick = Instant::now();
            self.app.maybe_spawn_ai();
        } else {
            self.request(Intent::Start);
        }
    }

    fn perform(&mut self, intent: Intent) {
        match intent {
            Intent::Start => self.app.start_game(),
            Intent::New => {
                self.app.screen = Screen::Game;
                self.app.new_game();
            }
            Intent::Menu => {
                // The menu save was handled by request/resolve. Suppress the
                // legacy handler's duplicate write, including after Discard.
                let save_path = self.app.records.save_path.take();
                self.app.back_to_menu();
                self.app.records.save_path = save_path;
            }
            Intent::Settings => self.app.open_settings(),
            Intent::Close => {
                self.app.invalidate_searches();
                self.close_ready = true;
            }
        }
        self.app.clock_last_tick = Instant::now();
    }

    #[cfg(feature = "gpui")]
    pub(crate) fn flipped(&self) -> bool {
        self.app.settings.flip_for_black && self.app.ai_mode == Some(Color::White)
    }
}

#[cfg(test)]
use crate::gpui_layout::BoardGeometry;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        Duration, Position, Role, Square,
        assets::PieceSet,
        i18n::Language,
        persistence,
        position_workspace::Action as WorkspaceAction,
        theme::{BoardStyle, Theme},
        ui_model::PreferenceItem,
        ui_model::Screen,
    };
    use std::path::PathBuf;

    fn fixture() -> PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let dir = std::env::current_dir()
            .unwrap()
            .join("target/v030-qa/adapter")
            .join(format!(
                "{}-{}",
                std::process::id(),
                N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn click(adapter: &mut NativeAdapter, square: Square) {
        adapter.dispatch(UiAction::PointerDown(square));
        adapter.dispatch(UiAction::PointerUp(Some(square)));
    }

    fn started() -> NativeAdapter {
        let mut adapter = NativeAdapter::new(true);
        adapter.request(Intent::Start);
        adapter
    }

    #[test]
    fn closing_unsaved_workspace_requires_resolution_before_native_close() {
        let mut adapter = NativeAdapter::new(true);
        adapter.app.screen = Screen::PositionWorkspace;
        adapter.app.workspace.dirty = true;

        adapter.request(Intent::Close);
        assert!(matches!(
            adapter.app.workspace.pending,
            Some(crate::advanced_app::Intent::Quit)
        ));
        assert!(!adapter.close_ready);

        adapter.app.handle_workspace_action(WorkspaceAction::Keep);
        adapter.tick();
        assert!(adapter.app.workspace.pending.is_none());
        assert!(adapter.app.workspace.dirty);
        assert!(!adapter.close_ready);

        adapter.request(Intent::Close);
        adapter
            .app
            .handle_workspace_action(WorkspaceAction::Discard);
        adapter.tick();
        assert!(!adapter.app.workspace.dirty);
        assert!(adapter.close_ready);
    }

    #[test]
    fn geometry_roundtrips_every_square_both_orientations_at_two_window_sizes() {
        for (width, height) in [(640., 480.), (1280., 720.)] {
            let geometry = BoardGeometry::for_viewport(width, height);
            assert!(geometry.side >= 200.);
            assert!(geometry.left >= 0. && geometry.left + geometry.side <= width);
            assert!(geometry.top + geometry.side <= height);
            assert_eq!(geometry.compact, width == 640.);
            let expanded = BoardGeometry::for_workspace(width, height, false);
            assert!(expanded.side >= geometry.side);
            for flipped in [false, true] {
                for index in 0..64 {
                    let square = Square::new(index);
                    let (x, y) = geometry.square_center(square, flipped);
                    assert_eq!(geometry.square_at(x, y, flipped), Some(square));
                }
            }
            assert_eq!(geometry.square_at(f32::NAN, 0., false), None);
            assert_eq!(
                geometry.square_at(geometry.left - 0.01, geometry.top, false),
                None
            );
            assert_eq!(
                geometry.square_at(geometry.left + geometry.side, geometry.top, false),
                None
            );
        }
    }

    #[test]
    fn pointer_events_share_legal_move_selection_drag_and_clock_undo() {
        let mut adapter = started();
        click(&mut adapter, Square::E2);
        let view = adapter.view();
        assert_eq!(view.selected, Some(Square::E2));
        assert!(view.legal_targets.contains(&Square::E4));
        click(&mut adapter, Square::E5);
        assert!(adapter.app.history.is_empty());
        adapter.app.clocks.white = Duration::from_secs(590);
        adapter.dispatch(UiAction::PointerDown(Square::E2));
        adapter.dispatch(UiAction::PointerUp(Some(Square::E4)));
        assert_eq!(adapter.app.history_sans, ["e4"]);
        assert_eq!(adapter.app.pos.turn(), Color::Black);
        adapter.dispatch(UiAction::Undo);
        assert!(adapter.app.history.is_empty());
        assert_eq!(adapter.app.pos, crate::Chess::default());
        assert_eq!(adapter.app.clocks.white, Duration::from_secs(600));
    }

    #[test]
    fn promotion_and_move_confirmation_reuse_app_without_committing_early() {
        let mut adapter = started();
        adapter
            .app
            .import_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1")
            .unwrap();
        adapter.app.settings.board.move_confirmation = true;
        click(&mut adapter, Square::A7);
        click(&mut adapter, Square::A8);
        assert_eq!(adapter.app.promotion, Some((Square::A7, Square::A8)));
        adapter.dispatch(UiAction::Promote(Role::Knight));
        assert!(adapter.app.history.is_empty());
        assert!(adapter.app.pending_move.is_some());
        adapter.dispatch(UiAction::ConfirmMove);
        assert_eq!(adapter.app.history.len(), 1);
        assert_eq!(
            adapter.app.pos.board().role_at(Square::A8),
            Some(Role::Knight)
        );
    }

    #[test]
    fn modal_pauses_clocks_and_blocks_moves_cancel_keeps_current_game() {
        let mut adapter = started();
        adapter.app.settings.board.chess_clock_enabled = true;
        adapter.app.settings.board.clock_warning = false;
        adapter.request(Intent::New);
        assert_eq!(adapter.modal, Some(Modal::Confirm(Intent::New)));
        let clock = adapter.app.clocks;
        adapter.app.clock_last_tick = Instant::now() - Duration::from_secs(30);
        adapter.tick();
        click(&mut adapter, Square::E2);
        assert_eq!(adapter.app.clocks, clock);
        assert!(adapter.app.selected.is_none());
        adapter.resolve(Decision::Cancel);
        assert!(adapter.modal.is_none());
        assert!(!adapter.close_ready);
        assert_eq!(adapter.app.clocks, clock);
    }

    #[test]
    fn startup_resume_is_read_only_until_explicit_restore_or_replacement() {
        let dir = fixture();
        let path = dir.join("autosave-v1.json");
        let mut original = started();
        click(&mut original, Square::D2);
        click(&mut original, Square::D4);
        persistence::save(&path, &original.app.snapshot()).unwrap();
        let bytes = std::fs::read(&path).unwrap();

        let mut adapter = NativeAdapter::new(true);
        adapter.poc = false;
        adapter.app.records.save_path = Some(path.clone());
        adapter.app.records.resume = persistence::load(&path).unwrap();
        adapter.modal = Some(Modal::Resume);
        adapter.tick();
        adapter.dispatch(UiAction::StartGame);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        adapter.later_resume();
        adapter.request(Intent::Start);
        assert_eq!(adapter.modal, Some(Modal::Resume));
        adapter.resolve(Decision::Save);
        assert!(adapter.modal.is_none());
        assert_eq!(adapter.app.history_sans, ["d4"]);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        adapter.request(Intent::New);
        assert_eq!(adapter.modal, Some(Modal::Confirm(Intent::New)));
        adapter.resolve(Decision::Discard);
        assert!(adapter.app.history.is_empty());
        assert!(
            persistence::load(&path)
                .unwrap()
                .unwrap()
                .record
                .moves
                .is_empty()
        );
        assert_eq!(
            std::fs::read(path.with_extension("json.bak")).unwrap(),
            bytes
        );
    }

    #[test]
    fn failed_save_keeps_close_pending_and_preserves_corrupt_archive() {
        let mut adapter = started();
        let path = fixture().join("autosave-v1.json");
        std::fs::write(&path, b"preserve corrupt user archive").unwrap();
        adapter.poc = false;
        adapter.app.records.save_path = Some(path.clone());
        adapter.request(Intent::Close);
        adapter.resolve(Decision::Save);
        assert_eq!(adapter.modal, Some(Modal::Confirm(Intent::Close)));
        assert!(!adapter.close_ready);
        assert!(adapter.app.records.save_error.is_some());
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"preserve corrupt user archive"
        );
        adapter.resolve(Decision::Cancel);
        assert!(adapter.modal.is_none());
        adapter.request(Intent::Close);
        adapter.resolve(Decision::Discard);
        assert!(adapter.close_ready);
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"preserve corrupt user archive"
        );
    }

    #[test]
    fn menu_save_failure_stays_in_game_and_discard_never_retries_write() {
        let mut adapter = started();
        click(&mut adapter, Square::E2);
        click(&mut adapter, Square::E4);
        let dir = fixture();
        let path = dir.join("autosave-v1.json");
        std::fs::write(&path, b"temporarily unreadable archive").unwrap();
        adapter.poc = false;
        adapter.app.records.save_path = Some(path.clone());
        adapter.request(Intent::Menu);
        assert_eq!(adapter.modal, Some(Modal::Confirm(Intent::Menu)));
        assert_eq!(adapter.app.screen, Screen::Game);
        assert_eq!(adapter.app.history_sans, ["e4"]);

        // Simulate storage recovery while the modal is open. Discard must not
        // sneak in another save even though a write would now succeed.
        let recovery = dir.join("recovered-v1.json");
        persistence::save(&recovery, &adapter.app.snapshot()).unwrap();
        std::fs::copy(&recovery, &path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        adapter.resolve(Decision::Discard);
        assert_eq!(adapter.app.screen, Screen::Menu);
        assert_eq!(std::fs::read(&path).unwrap(), bytes);
        assert!(!path.with_extension("json.bak").exists());
        assert_eq!(adapter.app.records.save_path.as_ref(), Some(&path));
        adapter.continue_game();
        assert_eq!(adapter.app.screen, Screen::Game);
        assert_eq!(adapter.app.history_sans, ["e4"]);
    }

    #[test]
    fn poc_settings_actions_and_gameplay_never_write_config_or_start_uci() {
        let path = crate::settings::settings_path();
        let before = std::fs::read(&path).ok();
        let mut adapter = started();
        for action in [
            UiAction::SetDifficulty(1),
            UiAction::SetResolution((640, 480)),
            UiAction::SetFps(30),
            UiAction::SetTheme(Theme::Nord),
            UiAction::SetLanguage(Language::English),
            UiAction::SetFlipForBlack(false),
            UiAction::SetPreference(PreferenceItem::BoardStyle, 1),
            UiAction::SetPreference(PreferenceItem::PieceSet, 1),
            UiAction::Mode(None),
        ] {
            adapter.dispatch(action);
        }
        click(&mut adapter, Square::E2);
        click(&mut adapter, Square::E4);
        adapter.tick();
        assert_eq!(std::fs::read(&path).ok(), before);
        assert!(adapter.app.records.save_path.is_none());
        assert!(adapter.app.analysis.controller.is_none());
        assert_eq!(adapter.app.settings.piece_set, PieceSet::Merida);
        assert_eq!(adapter.app.settings.board_style, BoardStyle::ALL[1]);
        assert_eq!(adapter.app.history_sans, ["e4"]);
    }
}
