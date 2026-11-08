use super::*;
impl Render for Studio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let s = self.adapter.app.settings;
        let tr = s.language.text();
        let t = Tokens::new(s.theme);
        let screen = self.adapter.app.screen;
        let view = self.adapter.view();
        let dialog_active = self.adapter.modal.is_some()
            || self.adapter.app.advanced.pending.is_some()
            || self.adapter.app.advanced.editor.is_some()
            || self.adapter.app.library.remove.is_some()
            || self.adapter.app.workspace.promotion.is_some()
            || self.adapter.app.promotion.is_some()
            || self.adapter.app.pending_move.is_some();
        let modal_kind = if self.adapter.app.advanced.pending.is_some() {
            1
        } else if self.adapter.app.advanced.editor.is_some() {
            2
        } else if self.adapter.app.library.remove.is_some() {
            3
        } else {
            0
        };
        if dialog_active != self.had_dialog || modal_kind != self.modal_kind {
            self.modal_kind = modal_kind;
            if dialog_active {
                if self.adapter.app.advanced.editor.is_some()
                    && self.adapter.app.advanced.pending.is_none()
                {
                    self.note_input
                        .update(cx, |state, cx| state.focus(window, cx));
                } else {
                    self.dialog_focus.focus(window, cx);
                }
            } else {
                self.focus.focus(window, cx);
            }
            self.had_dialog = dialog_active;
        }
        let mut header = div()
            .id("workspace-header")
            .overflow_x_scroll()
            .h(px(HEADER))
            .w_full()
            .flex_none()
            .px(px(MARGIN))
            .flex()
            .items_center()
            .gap_2();
        if screen != Screen::Menu {
            header = header
                .child(self.brand(24.))
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Rust Chess"));
        }
        header = header.child(div().flex_1());
        if screen != Screen::Menu {
            header = header.child(
                self.button(
                    "home-nav",
                    if screen == Screen::Replay {
                        crate::records_ui::label(s.language, crate::records_ui::Text::Back)
                    } else if screen == Screen::Opening {
                        crate::opening_ui::words(s.language)[7]
                    } else if screen == Screen::PositionWorkspace {
                        crate::position_ui::words(s.language)[25]
                    } else {
                        tr.menu
                    },
                    if screen == Screen::Replay {
                        Command::Record(crate::records_ui::Action::Back)
                    } else if screen == Screen::Opening {
                        Command::Opening(crate::opening_app::Action::Back)
                    } else if screen == Screen::PositionWorkspace {
                        Command::Workspace(WorkspaceAction::Back)
                    } else {
                        Command::Intent(Intent::Menu)
                    },
                    false,
                    true,
                    cx,
                )
                .ghost(),
            );
        }
        if screen == Screen::Settings && self.adapter.app.records.has_game {
            header = header.child(
                self.button(
                    "game-nav",
                    crate::records_ui::label(s.language, crate::records_ui::Text::Resume),
                    Command::Continue,
                    false,
                    true,
                    cx,
                )
                .ghost(),
            );
        }
        if matches!(screen, Screen::Game | Screen::Replay | Screen::Opening) {
            header = header.child(
                self.button(
                    "study-current",
                    crate::position_ui::words(s.language)[38],
                    Command::Workspace(WorkspaceAction::FromCurrent),
                    false,
                    true,
                    cx,
                )
                .ghost(),
            );
        }
        if screen == Screen::Game {
            header = header.child(self.button(
                "game-analysis-tab",
                crate::analysis_ui::words(s.language)[0],
                Command::GameAnalysis,
                self.game_analysis,
                true,
                cx,
            ));
        }
        if screen != Screen::Settings && screen != Screen::PositionWorkspace {
            header = header.child(self.tool_button(
                "settings-nav",
                tr.settings,
                IconName::Settings,
                Command::Intent(Intent::Settings),
                false,
                cx,
            ));
        }
        let body = match screen {
            Screen::Game => self.game(width, height, cx),
            Screen::PositionWorkspace => self.position_workspace(width, height, cx),
            Screen::Settings => self.settings(cx),
            Screen::Replay => self.replay_page(width, height, cx),
            Screen::Library => self.library_page(cx),
            Screen::Opening => self.opening_page(width, height, cx),
            _ => self.home(cx),
        };
        let message = self
            .adapter
            .app
            .records
            .save_error
            .as_ref()
            .or(self.error.as_ref())
            .or(self.adapter.app.records.message.as_ref())
            .cloned()
            .unwrap_or_else(|| {
                let mut text = if screen == Screen::Game
                    && BoardGeometry::for_workspace(width, height, self.panel).compact
                {
                    crate::ui_model::status_text(&self.adapter.view())
                } else {
                    String::new()
                };
                if self.adapter.poc {
                    if !text.is_empty() {
                        text.push_str(" · ");
                    }
                    text.push_str(session_words(s.language).1);
                }
                text
            });
        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(t.bg))
            .text_color(rgb(t.text))
            .font_family("Microsoft YaHei UI")
            .text_size(px(TEXT_SIZE))
            .track_focus(&self.focus)
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.drag_anchor.is_some() {
                    this.pointer = event.position;
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseUpEvent, _, cx| {
                    if this.drag_anchor.take().is_some() {
                        let geometry = BoardGeometry::for_workspace(width, height, this.panel);
                        let flipped = if this.adapter.app.screen == Screen::PositionWorkspace {
                            this.adapter.app.workspace.flipped
                        } else {
                            this.flipped ^ this.adapter.flipped()
                        };
                        let target = geometry.square_at(
                            f32::from(event.position.x),
                            f32::from(event.position.y),
                            flipped,
                        );
                        this.adapter.dispatch(UiAction::PointerUp(target));
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.drag_anchor.take().is_some() {
                        this.adapter.dispatch(UiAction::PointerUp(None));
                        cx.notify();
                    }
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, window, cx| {
                if event.keystroke.key == "escape" {
                    if this.adapter.modal.is_some() {
                        this.command(Command::Decide(Decision::Cancel), window, cx);
                    } else if this.adapter.app.advanced.pending.is_some() {
                        this.command(
                            Command::Advanced(crate::advanced_app::Action::CancelExit),
                            window,
                            cx,
                        );
                    } else if this.adapter.app.advanced.editor.is_some() {
                        this.command(
                            Command::Advanced(crate::advanced_app::Action::CancelEdit),
                            window,
                            cx,
                        );
                    } else if this.adapter.app.library.remove.is_some() {
                        this.command(
                            Command::Library(crate::library_app::Action::CancelRemove),
                            window,
                            cx,
                        );
                    } else if this.adapter.app.screen == Screen::PositionWorkspace
                        && this.adapter.app.workspace.input.is_some()
                    {
                        this.command(Command::Workspace(WorkspaceAction::CancelInput), window, cx);
                    } else if this.adapter.app.screen == Screen::PositionWorkspace {
                        let action = if this.adapter.app.workspace.promotion.is_some() {
                            WorkspaceAction::CancelPromotion
                        } else {
                            WorkspaceAction::Back
                        };
                        this.command(Command::Workspace(action), window, cx);
                    } else if this.adapter.app.pending_move.is_some() {
                        this.command(Command::Action(UiAction::CancelMove), window, cx);
                    }
                } else if event.keystroke.modifiers.control
                    && event.keystroke.key == "z"
                    && matches!(
                        this.adapter.app.screen,
                        Screen::Game | Screen::PositionWorkspace
                    )
                    && this.adapter.modal.is_none()
                    && this.adapter.app.promotion.is_none()
                    && this.adapter.app.pending_move.is_none()
                {
                    let command = if this.adapter.app.screen == Screen::PositionWorkspace
                        && this.adapter.app.workspace.mode == WorkspaceMode::Edit
                    {
                        Command::Workspace(WorkspaceAction::UndoEdit)
                    } else {
                        Command::Action(UiAction::Undo)
                    };
                    this.command(command, window, cx);
                } else if event.keystroke.modifiers.control
                    && event.keystroke.key == "y"
                    && this.adapter.app.screen == Screen::PositionWorkspace
                    && this.adapter.app.workspace.mode == WorkspaceMode::Edit
                {
                    this.command(Command::Workspace(WorkspaceAction::RedoEdit), window, cx);
                }
            }))
            .child(header)
            .child(div().flex_1().min_h_0().min_w_0().child(body))
            .child(
                div()
                    .h(px(FOOTER))
                    .flex_none()
                    .px(px(MARGIN))
                    .flex()
                    .items_center()
                    .text_size(px(12.))
                    .text_color(rgb(t.muted))
                    .child(message),
            );
        if let Some(dialog) = self.dialog(cx) {
            root = root.child(dialog);
        }
        if let Some(dialog) = self.archive_dialog(cx) {
            root = root.child(dialog);
        }
        if let Some(guard) = self.replay_guard(cx) {
            root = root.child(guard);
        }
        let drag_source = if screen == Screen::PositionWorkspace {
            self.adapter.app.workspace.dragging
        } else {
            self.adapter.app.dragging_from
        };
        let drag_board = view
            .board_override
            .as_ref()
            .unwrap_or_else(|| view.pos.board());
        if self.adapter.modal.is_none()
            && self.is_dragging()
            && let Some(from) = drag_source
            && let Some(piece) = drag_board.piece_at(from)
        {
            let side = BoardGeometry::for_workspace(width, height, self.panel).side / 8.;
            root = root.child(
                div()
                    .absolute()
                    .left(self.pointer.x - px(side / 2.))
                    .top(self.pointer.y - px(side / 2.))
                    .size(px(side))
                    .child(
                        img(self.images.piece(s.piece_set, piece))
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    ),
            );
        }
        root
    }
}

/// Interactive entry point, deliberately never invoked by automated tests.
pub(super) fn run(poc: bool) {
    exit_event("application_run_enter");
    gpui_kit::application()
        .with_quit_mode(QuitMode::LastWindowClosed)
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            gpui_kit::component::theme::Theme::update(cx, |theme| {
                theme.font_family = "Microsoft YaHei UI".into();
                theme.font_size = px(TEXT_SIZE);
            });
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    exit_event("last_window_closed");
                }
            })
            .detach();
            cx.on_app_quit(|_| {
                // Windows invokes this after its message loop has stopped.
                exit_event("platform_loop_stopped");
                async {}
            })
            .detach();
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(1280.), px(720.)),
                        cx,
                    ))),
                    window_min_size: Some(size(px(640.), px(480.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Rust Chess".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| Studio::new(poc, window, cx)),
            )
            .expect("GPUI window initialization failed");
            cx.activate(true);
        });
    exit_event("application_run_returned");
}

/// Opt-in stage markers only; never logs positions, paths or user data.
pub(super) fn exit_event(event: &str) {
    use std::io::Write;
    let Some(path) = std::env::var_os("RUST_CHESS_EXIT_LOG") else {
        return;
    };
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(path)
    {
        let _ = writeln!(file, "pid={} {event}", std::process::id());
    }
}
