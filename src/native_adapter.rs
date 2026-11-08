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

#[cfg(test)]
mod m4b_tests {
    use super::*;
    use crate::{
        analysis_ui::Action as A,
        review_ui::ReviewAction as R,
        uci::{Controller, Report, Status},
        uci_protocol::{Bound, Info, Score},
    };
    use std::{
        sync::{Arc, Mutex},
        time::Duration,
    };

    #[test]
    fn native_timer_schedules_review_then_clears_manual_pv_on_rav_navigation() {
        let mut a = NativeAdapter::new(true);
        let live = a.app.pos.clone();
        let clocks = a.app.clocks;
        a.app
            .import_annotated_bytes(b"1. e4 (1. d4 d5) e5 *")
            .unwrap();
        let report = Arc::new(Mutex::new(Report {
            status: Status::Ready,
            multipv: 1,
            requested_multipv: 1,
            engine_key: "native-mock".into(),
            ..Report::default()
        }));
        a.app.analysis.controller = Some(Controller::with_test_report(report.clone()));
        a.analysis_action(A::Review(R::Open));
        a.analysis_action(A::Review(R::Start));
        a.tick();
        assert!(a.app.review.job.as_ref().unwrap().pending());
        {
            let mut r = report.lock().unwrap();
            r.status = Status::Complete;
            r.request = Some(a.app.analysis.sequence);
            r.best = Some("e2e4".into());
            r.info = Info {
                depth: Some(12),
                score: Some((Score::Cp(20), Bound::Exact)),
                ..Info::default()
            };
        }
        a.tick();
        assert_eq!(a.app.review.job.as_ref().unwrap().done(), 1);
        a.analysis_action(A::Review(R::Pause));
        a.analysis_action(A::Analyze);
        assert!(
            a.app
                .analysis
                .error
                .as_ref()
                .unwrap()
                .contains("owns engine")
        );
        a.analysis_action(A::Review(R::Resume));
        a.analysis_action(A::Review(R::Cancel));
        assert_eq!(a.app.review.job.as_ref().unwrap().done(), 1);
        a.analysis_action(A::Review(R::Back));
        a.app.handle_record_action(crate::records_ui::Action::First);
        a.app.analysis.panel = true;
        a.analysis_action(A::Analyze);
        {
            let mut r = report.lock().unwrap();
            r.request = Some(a.app.analysis.sequence);
            r.lines[0] = Some(Info {
                pv: Some(vec!["e2e4".into()]),
                depth: Some(12),
                score: Some((Score::Cp(20), Bound::Exact)),
                ..Info::default()
            });
        }
        a.tick();
        assert!(a.view().analysis.arrow.is_some());
        let branch = a
            .app
            .records
            .replay
            .as_ref()
            .unwrap()
            .tree
            .nodes
            .iter()
            .position(|n| n.san == "d4")
            .unwrap();
        a.app
            .handle_advanced_action(crate::advanced_app::Action::Node(branch));
        a.tick();
        assert!(a.app.analysis.report.lines.iter().all(Option::is_none));
        assert!(a.view().analysis.arrow.is_none());
        a.analysis_action(A::Analyze);
        assert!(a.app.analysis.error.is_some());
        assert_eq!(a.app.pos, live);
        assert_eq!(a.app.clocks, clocks);
        for _ in 0..4 {
            a.analysis_action(A::Review(R::Limit));
            assert!(a.app.review.options.max_plies <= 160);
        }
    }

    #[test]
    fn native_opening_poll_preserves_replay_return_and_waits_for_cancel_on_close() {
        let mut a = NativeAdapter::new(true);
        let root = std::env::current_dir()
            .unwrap()
            .join("target/m4b-qa/tests")
            .join(format!(
                "opening-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .unwrap()
                    .as_nanos()
            ))
            .join("library-v1");
        let mut lib = crate::library::Library::open(root.clone()).unwrap();
        lib.add(&crate::pgn::import_annotated(b"1. e4 e5 1-0").unwrap())
            .unwrap();
        a.app.library.root = Some(root);
        a.app.library.store = Some(lib);
        let live = a.app.pos.clone();
        let clocks = a.app.clocks;
        a.app
            .handle_opening_action(crate::opening_app::Action::Enter);
        let until = Instant::now() + Duration::from_secs(10);
        while a.app.opening.busy() {
            a.tick();
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(2));
        }
        a.app
            .handle_opening_action(crate::opening_app::Action::Build);
        while a.app.opening.busy() {
            a.tick();
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(a.app.opening.status, crate::opening_app::Status::Ready);
        a.app
            .handle_opening_action(crate::opening_app::Action::Choose(0));
        let explorer = a.app.opening.position().clone();
        assert_eq!(a.view().pos, explorer);
        let query = "test retained".to_string();
        a.app.opening.query = query.clone();
        a.app
            .handle_opening_action(crate::opening_app::Action::Game(0));
        assert_eq!(a.app.screen, Screen::Replay);
        a.app.handle_record_action(crate::records_ui::Action::Back);
        assert_eq!(a.app.screen, Screen::Opening);
        assert_eq!(a.app.opening.query, query);
        assert_eq!(*a.app.opening.position(), explorer);
        a.app
            .handle_opening_action(crate::opening_app::Action::Build);
        a.request(Intent::Close);
        assert!(!a.close_ready);
        while !a.close_ready {
            a.tick();
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert!(!a.app.opening.busy());
        assert_eq!(a.app.pos, live);
        assert_eq!(a.app.clocks, clocks);
    }

    #[test]
    fn resume_from_settings_uses_live_game_not_retained_replay_target() {
        let mut a = NativeAdapter::new(true);
        a.request(Intent::Start);
        a.app.import_annotated_bytes(b"1. e4 e5 *").unwrap();
        a.request(Intent::Settings);
        assert!(a.app.records.replay.is_some());
        a.continue_game();
        assert_eq!(a.app.screen, Screen::Game);
        assert!(a.app.records.replay.is_none());
    }
}

#[cfg(test)]
mod m4c_tests {
    use super::*;
    use crate::{
        Square,
        puzzle_app::Action as P,
        repertoire_app::{Action as R, Confirm},
    };
    use std::time::Duration;
    fn fixture() -> std::path::PathBuf {
        static N: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
        let path = std::env::current_dir()
            .unwrap()
            .join("target/m4c-qa/tests")
            .join(format!(
                "{}-{}",
                std::process::id(),
                N.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
        std::fs::create_dir_all(&path).unwrap();
        path
    }
    fn click(a: &mut NativeAdapter, from: Square, to: Square) {
        a.dispatch(UiAction::PointerDown(from));
        a.dispatch(UiAction::PointerUp(Some(to)));
    }
    #[test]
    fn puzzle_bridge_uses_shared_session_progress_and_freezes_live_game() {
        let mut a = NativeAdapter::new(true);
        let root = fixture();
        a.app.puzzles.root = Some(root.clone());
        a.request(Intent::Start);
        a.dispatch(UiAction::SetPreference(
            crate::ui_model::PreferenceItem::ChessClockEnabled,
            1,
        ));
        a.app.clock_last_tick = Instant::now() - Duration::from_secs(2);
        a.tick();
        let live = a.app.pos.clone();
        let study = a.app.workspace.text();
        a.puzzle_action(P::Enter);
        let clocks = a.app.clocks;
        let until = Instant::now() + Duration::from_secs(10);
        while a.app.puzzles.busy() {
            a.tick();
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(2));
        }
        assert_eq!(a.app.puzzles.bank.len(), 512);
        let s = a.app.puzzles.session.as_ref().unwrap();
        assert_eq!(a.view().pos, *s.display());
        let mv = s.puzzle.moves[s.next].clone();
        let promotion = mv.promotion();
        click(&mut a, mv.from().unwrap(), crate::puzzle_app::target(&mv));
        if let Some(role) = promotion {
            a.dispatch(UiAction::Promote(role));
        }
        a.tick();
        a.puzzle_action(P::Reveal);
        a.puzzle_action(P::Previous);
        assert!(root.join("puzzle-progress-v1.json").is_file());
        assert!(
            !crate::puzzle_store::progress(&root.join("puzzle-progress-v1.json"))
                .unwrap()
                .entries
                .is_empty()
        );
        a.app.clock_last_tick = Instant::now() - Duration::from_secs(30);
        a.tick();
        assert_eq!(a.app.pos, live);
        assert_eq!(a.app.clocks, clocks);
        assert_eq!(a.app.workspace.text(), study);
        assert!(a.app.analysis.controller.is_none());
    }
    #[test]
    fn puzzle_cancel_and_replaced_root_never_publish_late_bank() {
        for replace in [false, true] {
            let mut a = NativeAdapter::new(true);
            a.app.puzzles.root = Some(fixture());
            a.puzzle_action(P::Enter);
            if replace {
                a.app.puzzles.root = Some(fixture());
            } else {
                a.puzzle_action(P::Cancel);
            }
            let until = Instant::now() + Duration::from_secs(10);
            while a.app.puzzles.busy() {
                a.tick();
                assert!(Instant::now() < until);
                std::thread::sleep(Duration::from_millis(2));
            }
            assert!(a.app.puzzles.bank.is_empty());
            assert!(a.app.puzzles.session.is_none());
        }
    }
    #[test]
    fn repertoire_bridge_guards_native_navigation_and_persists_original_content_and_training() {
        let mut a = NativeAdapter::new(true);
        let root = fixture();
        a.app.repertoire.root = Some(root.clone());
        a.request(Intent::Start);
        let live = a.app.pos.clone();
        let clocks = a.app.clocks;
        let study = a.app.workspace.text();
        let cfg = std::fs::read(crate::settings::settings_path()).ok();
        a.repertoire_action(R::Enter);
        a.repertoire_action(R::NewWhite);
        a.app.repertoire.input.as_mut().unwrap().text = "我的白方库 α".into();
        a.repertoire_action(R::ApplyText);
        a.repertoire_action(R::Edit);
        click(&mut a, Square::E2, Square::E4);
        assert!(a.app.repertoire.dirty);
        a.request(Intent::Settings);
        assert_eq!(a.app.repertoire.confirm, Some(Confirm::Leave));
        assert!(!a.close_ready);
        a.repertoire_action(R::KeepEdit);
        assert_eq!(a.app.screen, Screen::Repertoire);
        a.request(Intent::Settings);
        a.repertoire_action(R::SaveRoute);
        a.tick();
        assert_eq!(a.app.screen, Screen::Settings);
        assert!(!a.close_ready);
        assert!(root.join("repertoires-v1.json").is_file());
        a.repertoire_action(R::Enter);
        a.repertoire_action(R::Train);
        a.repertoire_action(R::Reveal);
        a.tick();
        assert!(root.join("repertoire-progress-v1.json").is_file());
        assert_eq!(a.app.pos, live);
        assert_eq!(a.app.clocks, clocks);
        assert_eq!(a.app.workspace.text(), study);
        assert_eq!(std::fs::read(crate::settings::settings_path()).ok(), cfg);
        a.request(Intent::Close);
        if a.app.repertoire.confirm.is_some() {
            a.repertoire_action(R::DiscardProgress);
            a.tick();
        }
        if a.modal.is_some() {
            a.resolve(Decision::Cancel);
            assert!(!a.close_ready);
            a.request(Intent::Close);
            a.resolve(Decision::Discard);
        }
        let until = Instant::now() + Duration::from_secs(10);
        while !a.finish_close() {
            a.tick();
            assert!(Instant::now() < until);
            std::thread::sleep(Duration::from_millis(2));
        }
    }
    #[test]
    fn all_preference_actions_share_existing_values_without_poc_settings_writes() {
        use crate::{i18n::Language, preference_ui::*};
        let mut a = NativeAdapter::new(true);
        let before = std::fs::read(crate::settings::settings_path()).ok();
        let items: Vec<_> = DISPLAY_PREFERENCES
            .into_iter()
            .chain(BEHAVIOR_PREFERENCES)
            .chain(CLOCK_PREFERENCES)
            .collect();
        assert_eq!(items.len(), 24);
        for lang in Language::ALL {
            for item in &items {
                assert!(!preference_label(*item, lang).is_empty());
                for (i, (label, action)) in preference_options(*item, &a.app.settings, lang)
                    .into_iter()
                    .enumerate()
                {
                    assert!(!label.is_empty());
                    a.dispatch(action);
                    assert_eq!(preference_selected_index(*item, &a.app.settings), i);
                }
            }
        }
        assert_eq!(std::fs::read(crate::settings::settings_path()).ok(), before);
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
    close_after_tasks: bool,
    after_repertoire_guard: Option<Intent>,
}

impl NativeAdapter {
    pub(crate) fn new(poc: bool) -> Self {
        // In POC mode even settings are defaults: no user configuration or
        // archive is read, and no engine is initialized automatically.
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
            app.init_analysis();
        }
        let modal = app.records.resume.is_some().then_some(Modal::Resume);
        Self {
            app,
            modal,
            close_ready: false,
            poc,
            close_after_tasks: false,
            after_repertoire_guard: None,
        }
    }

    pub(crate) fn view(&self) -> ViewState {
        let mut view = self.app.view_state(None, false, false, false);
        self.app.workspace_view(&mut view);
        if self.app.screen == Screen::Replay {
            self.app.replay_view(&mut view);
        }
        self.app.opening_view(&mut view);
        self.app.puzzle_view(&mut view);
        self.app.repertoire_view(&mut view);
        view
    }

    /// Called from the GPUI entity timer, outside Render. All worker reads use
    /// the existing nonblocking receivers; no UCI process is auto-enabled.
    pub(crate) fn tick(&mut self) {
        // Workspace confirmation is resolved by the shared app state machine.
        // Once that intent requests Quit, route it through the native close
        // guard as well so an active game still gets its existing save prompt.
        if self.app.take_exit_requested() {
            let intent = self.after_repertoire_guard.take().unwrap_or(Intent::Close);
            self.request(intent);
            return;
        }
        if self.modal.is_some() || self.close_ready {
            self.app.clock_last_tick = Instant::now();
            return;
        }
        self.app.poll_library();
        self.app.poll_opening();
        self.app.poll_review();
        self.app.poll_puzzles();
        self.app.poll_repertoire();
        if self.close_after_tasks && !self.app.library.busy() && !self.app.opening.busy() {
            self.close_after_tasks = false;
            self.request(Intent::Close);
        }
        self.app.tick_clock();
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

    pub(crate) fn analysis_action(&mut self, action: crate::analysis_ui::Action) {
        self.app.handle_analysis_action(action);
        // Native review budget is bounded to the requested 160-ply stage limit.
        // Keep the legacy budget controls and scoring unchanged.
        if matches!(
            action,
            crate::analysis_ui::Action::Review(crate::review_ui::ReviewAction::Limit)
        ) && !self.app.review.owns_engine()
            && self.app.review.options.max_plies > 160
        {
            self.app.review.options.max_plies = 40;
        }
        self.app.poll_analysis();
    }

    pub(crate) fn puzzle_action(&mut self, action: crate::puzzle_app::Action) {
        if action == crate::puzzle_app::Action::Back {
            self.app.puzzles.cancel();
        }
        self.app.handle_puzzle_action(action);
    }

    pub(crate) fn repertoire_action(&mut self, action: crate::repertoire_app::Action) {
        if action == crate::repertoire_app::Action::KeepEdit {
            self.after_repertoire_guard = None;
        }
        self.app.handle_repertoire_action(action);
        if self.app.screen == Screen::Repertoire {
            self.app.cancel_review();
            self.app.cancel_analysis();
            self.app.analysis.panel = false;
            self.app.review.panel = false;
        }
    }

    /// Called only by the native window owner. Authorization and cleanup are
    /// separate: a cancelled/failed save must never close an engine or window.
    pub(crate) fn finish_close(&mut self) -> bool {
        if !self.close_ready {
            return false;
        }
        self.app.invalidate_searches();
        self.app.cancel_review();
        let puzzles = self.app.puzzles.shutdown(std::time::Duration::ZERO);
        let repertoire = self.app.repertoire.shutdown(std::time::Duration::ZERO);
        self.app.poll_analysis_shutdown() && puzzles && repertoire
    }

    fn dispatch_ephemeral(&mut self, action: UiAction) {
        // Shared action handlers intentionally save preferences. The technical
        // POC changes only these preference values in memory; game actions still
        // call the exact shared implementation and have no autosave destination.
        match action {
            UiAction::SetDifficulty(depth) => self.app.settings.ai_depth = depth.clamp(1, 5),
            UiAction::SetResolution(resolution) => {
                self.app.settings.resolution = resolution;
                self.app.window_resize_requested = Some(resolution);
            }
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
        if self
            .app
            .defer_repertoire_loss(crate::advanced_app::Intent::Quit)
        {
            self.after_repertoire_guard.get_or_insert(intent);
            return;
        }
        self.after_repertoire_guard = None;
        if intent == Intent::Close && self.app.opening.busy() {
            self.app.opening.cancel();
            self.close_after_tasks = true;
            return;
        }
        if self.app.library.busy() {
            if intent == Intent::Close {
                self.app.cancel_library_import();
                self.close_after_tasks = true;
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
            self.app.cancel_review();
            self.app.cancel_analysis();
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
            self.app
                .handle_record_action(crate::records_ui::Action::Resume);
        } else {
            self.request(Intent::Start);
        }
    }

    fn perform(&mut self, intent: Intent) {
        if self.app.screen == Screen::Puzzle {
            self.app.finish_puzzle();
            self.app.puzzles.cancel();
        }
        self.app.cancel_review();
        self.app.opening.cancel();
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
        if self.app.screen == Screen::Puzzle {
            return self
                .app
                .puzzles
                .session
                .as_ref()
                .is_some_and(|s| s.solver() == Color::Black);
        }
        if self.app.screen == Screen::Repertoire {
            return self
                .app
                .repertoire
                .book()
                .is_some_and(|b| b.side.color() == Color::Black);
        }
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
    fn native_close_waits_for_authorization_then_reaps_engine_without_losing_failed_save() {
        let mut adapter = started();
        let (config, dir) = crate::uci_tests::fixture("hold");
        adapter.app.analysis.config = config;
        adapter.app.enable_analysis().unwrap();
        crate::uci_tests::ready(adapter.app.analysis.controller.as_ref().unwrap());
        adapter.app.request_analysis().unwrap();
        crate::uci_tests::wait(adapter.app.analysis.controller.as_ref().unwrap(), |r| {
            r.status == crate::uci::Status::Searching
        });
        let position = adapter.app.pos.clone();

        adapter.request(Intent::Close);
        assert!(!adapter.finish_close());
        adapter.resolve(Decision::Cancel);
        assert!(!adapter.finish_close());
        assert!(adapter.app.analysis.controller.is_some());

        adapter.poc = false;
        let blocked = dir.join("blocked-save-directory");
        std::fs::create_dir_all(&blocked).unwrap();
        adapter.app.records.save_path = Some(blocked.clone());
        adapter.request(Intent::Close);
        adapter.resolve(Decision::Save);
        assert!(adapter.app.records.save_error.is_some());
        assert!(!adapter.finish_close());
        assert!(adapter.modal.is_some());
        assert!(adapter.app.analysis.controller.is_some());
        assert_eq!(adapter.app.pos, position);
        assert!(blocked.is_dir());

        adapter.resolve(Decision::Discard);
        let until = Instant::now() + std::time::Duration::from_secs(6);
        while !adapter.finish_close() {
            assert!(Instant::now() < until, "native cleanup did not finish");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
        assert!(adapter.app.analysis.controller.is_none());
        assert!(adapter.finish_close());
        assert!(
            std::fs::read_to_string(dir.join("commands.log"))
                .unwrap()
                .contains("quit\n")
        );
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
