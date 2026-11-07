use super::*;

impl Studio {
    pub(super) fn position_workspace(
        &self,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let app = &self.adapter.app;
        let ws = &app.workspace;
        let view = self.adapter.view();
        let labels = crate::position_ui::words(view.settings.language);
        let t = Tokens::new(view.settings.theme);
        let geometry = WorkspaceGeometry::new(width, height, self.panel);
        let board = geometry.board;
        let wide = geometry.panel_left.is_some();
        let board_top = board.top - HEADER - PLAYER_HEIGHT;
        let side = board.side;
        let mut content = div()
            .relative()
            .w_full()
            .min_h(px(height - HEADER - FOOTER));
        let board_group = div()
            .absolute()
            .left(px(board.left))
            .top(px(board_top))
            .w(px(side))
            .flex()
            .flex_col()
            .child(
                div()
                    .h(px(PLAYER_HEIGHT))
                    .flex()
                    .items_center()
                    .text_color(rgb(t.muted))
                    .child(if ws.mode == WorkspaceMode::Edit {
                        labels[27]
                    } else {
                        labels[2]
                    }),
            )
            .child(self.board(side, &view, cx))
            .child(
                div()
                    .h(px(PLAYER_HEIGHT))
                    .flex()
                    .items_center()
                    .text_color(rgb(t.muted))
                    .child(if ws.mode == WorkspaceMode::Analyze {
                        format!(
                            "{} · {}",
                            labels[13],
                            if view.pos.turn() == Color::White {
                                labels[14]
                            } else {
                                labels[15]
                            }
                        )
                    } else {
                        labels[31].to_string()
                    }),
            )
            .child(
                div()
                    .h(px(TOOLBAR_HEIGHT))
                    .mt(px(TOOLBAR_GAP))
                    .flex()
                    .items_center()
                    .gap_1()
                    .child(
                        self.button(
                            "ws-first",
                            "|◀",
                            Command::Workspace(WorkspaceAction::First),
                            false,
                            ws.mode == WorkspaceMode::Analyze,
                            cx,
                        )
                        .ghost(),
                    )
                    .child(
                        self.button(
                            "ws-prev",
                            "◀",
                            Command::Workspace(WorkspaceAction::Previous),
                            false,
                            ws.mode == WorkspaceMode::Analyze,
                            cx,
                        )
                        .ghost(),
                    )
                    .child(
                        self.button(
                            "ws-next",
                            "▶",
                            Command::Workspace(WorkspaceAction::Next),
                            false,
                            ws.mode == WorkspaceMode::Analyze,
                            cx,
                        )
                        .ghost(),
                    )
                    .child(
                        self.button(
                            "ws-last",
                            "▶|",
                            Command::Workspace(WorkspaceAction::Last),
                            false,
                            ws.mode == WorkspaceMode::Analyze,
                            cx,
                        )
                        .ghost(),
                    )
                    .child(div().flex_1())
                    .child(self.tool_button(
                        "ws-flip",
                        labels[9],
                        IconName::RotateCw,
                        Command::Workspace(WorkspaceAction::Flip),
                        true,
                        cx,
                    )),
            );
        content = content.child(board_group);

        let mut panel = div()
            .id("position-workspace-panel")
            .flex()
            .flex_col()
            .gap_2()
            .p_3()
            .rounded(px(RADIUS))
            .bg(rgb(t.surface))
            .border_1()
            .border_color(rgb(t.border));
        panel = panel.child(
            div()
                .flex()
                .items_center()
                .gap_2()
                .child(
                    div()
                        .flex_1()
                        .font_weight(FontWeight::SEMIBOLD)
                        .child(labels[0]),
                )
                .child(self.workspace_button(
                    "ws-back",
                    labels[25],
                    WorkspaceAction::Back,
                    false,
                    cx,
                )),
        );
        panel = panel.child(
            div()
                .flex()
                .gap_2()
                .child(self.workspace_button(
                    "ws-edit-mode",
                    labels[1],
                    WorkspaceAction::Edit,
                    ws.mode == WorkspaceMode::Edit,
                    cx,
                ))
                .child(self.workspace_button(
                    "ws-analyze-mode",
                    labels[2],
                    WorkspaceAction::Analyze,
                    ws.mode == WorkspaceMode::Analyze,
                    cx,
                )),
        );
        if ws.mode == WorkspaceMode::Edit {
            panel = panel.child(div().text_color(rgb(t.muted)).child(labels[3]));
            let mut tools = div().flex().flex_wrap().gap_1();
            let tool_names = [
                "♔", "♕", "♖", "♗", "♘", "♙", "♚", "♛", "♜", "♝", "♞", "♟", "⌫", "↔",
            ];
            for (i, glyph) in tool_names.into_iter().enumerate() {
                tools = tools.child(
                    self.workspace_button(
                        ("ws-tool", i),
                        glyph,
                        WorkspaceAction::Tool(i),
                        ws.tool == i,
                        cx,
                    )
                    .w(px(32.)),
                );
            }
            panel = panel.child(tools);
            let mut edit = div().flex().flex_wrap().gap_1();
            for (id, label, cmd) in [
                ("ws-empty", labels[7], WorkspaceAction::Empty),
                ("ws-starting", labels[8], WorkspaceAction::Starting),
                ("ws-undo", labels[10], WorkspaceAction::UndoEdit),
                ("ws-redo", labels[11], WorkspaceAction::RedoEdit),
            ] {
                edit = edit.child(self.workspace_button(id, label, cmd, false, cx));
            }
            panel = panel.child(edit);
            panel = panel.child(div().text_color(rgb(t.muted)).child(labels[16]));
            let mut rights = div().flex().gap_1();
            for (i, label) in ["K", "Q", "k", "q"].into_iter().enumerate() {
                let selected = ws
                    .draft
                    .setup
                    .castling_rights
                    .contains(crate::position_editor::RIGHTS[i]);
                rights = rights.child(self.workspace_button(
                    ("ws-right", i),
                    label,
                    WorkspaceAction::Castle(i),
                    selected,
                    cx,
                ));
            }
            panel = panel
                .child(rights)
                .child(self.workspace_button(
                    "ws-turn",
                    format!(
                        "{} · {}",
                        labels[13],
                        if ws.draft.setup.turn == Color::White {
                            labels[14]
                        } else {
                            labels[15]
                        }
                    ),
                    WorkspaceAction::Turn,
                    false,
                    cx,
                ))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .child(self.workspace_button(
                            "ws-ep",
                            format!(
                                "{} · {}",
                                labels[17],
                                ws.draft
                                    .setup
                                    .ep_square
                                    .map(|sq| sq.to_string())
                                    .unwrap_or_else(|| "-".into())
                            ),
                            WorkspaceAction::Input(WorkspaceField::Ep),
                            false,
                            cx,
                        ))
                        .child(self.workspace_button(
                            "ws-half",
                            format!("{} · {}", labels[18], ws.draft.setup.halfmoves),
                            WorkspaceAction::Input(WorkspaceField::Halfmove),
                            false,
                            cx,
                        ))
                        .child(self.workspace_button(
                            "ws-full",
                            format!("{} · {}", labels[19], ws.draft.setup.fullmoves),
                            WorkspaceAction::Input(WorkspaceField::Fullmove),
                            false,
                            cx,
                        )),
                )
                .child(
                    div()
                        .text_size(px(11.))
                        .text_color(rgb(t.muted))
                        .child(ws.text()),
                )
                .child(self.workspace_button(
                    "ws-fen",
                    format!("{} · ✎", labels[20]),
                    WorkspaceAction::Input(WorkspaceField::Fen),
                    false,
                    cx,
                ));
            panel = panel.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .child(self.workspace_button(
                        "ws-validate",
                        labels[21],
                        WorkspaceAction::Validate,
                        false,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-analyze",
                        labels[2],
                        WorkspaceAction::Analyze,
                        true,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-copy-fen",
                        labels[22],
                        WorkspaceAction::CopyFen,
                        false,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-save",
                        labels[24],
                        WorkspaceAction::Save,
                        false,
                        cx,
                    )),
            );
        } else {
            panel = panel.child(div().text_color(rgb(t.muted)).child(format!(
                "{} / {}",
                ws.study.as_ref().map_or(0, |s| s.cursor),
                ws.study.as_ref().map_or(0, |s| s.moves.len())
            )));
            if let Some(study) = &ws.study {
                let mut notation = div()
                    .id("study-notation")
                    .max_h(px(132.))
                    .overflow_y_scroll()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .p_2()
                    .bg(rgb(t.bg));
                for (i, san) in study.sans.iter().enumerate() {
                    let number = if i % 2 == 0 {
                        format!("{}. ", study.positions[i].fullmoves())
                    } else {
                        String::new()
                    };
                    notation = notation.child(
                        div()
                            .px_1()
                            .py_1()
                            .when(i + 1 == study.cursor, |d| {
                                d.text_color(rgb(t.accent)).bg(rgb(t.raised))
                            })
                            .child(format!("{number}{san}")),
                    );
                }
                panel = panel.child(notation);
            }
            panel = panel.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .child(self.workspace_button(
                        "ws-engine-panel",
                        crate::analysis_ui::words(view.settings.language)[0],
                        WorkspaceAction::Engine,
                        app.analysis.panel,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-copy-fen",
                        labels[22],
                        WorkspaceAction::CopyFen,
                        false,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-export",
                        labels[23],
                        WorkspaceAction::Export,
                        false,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-save",
                        labels[24],
                        WorkspaceAction::Save,
                        false,
                        cx,
                    )),
            );
            if app.analysis.panel {
                panel = panel.child(self.analysis_panel(cx));
            }
        }
        if let Some(input) = &ws.input {
            let field = match input.field {
                WorkspaceField::Fen => labels[20],
                WorkspaceField::Ep => labels[17],
                WorkspaceField::Halfmove => labels[18],
                WorkspaceField::Fullmove => labels[19],
            };
            panel = panel.child(div().text_color(rgb(t.muted)).child(field));
            panel = panel.child(
                div()
                    .h(px(34.))
                    .min_w_0()
                    .flex()
                    .items_center()
                    .px_2()
                    .bg(rgb(t.bg))
                    .border_1()
                    .border_color(rgb(t.border))
                    .child(KitInput::new(&self.text_input)),
            );
            panel = panel.child(
                div()
                    .flex()
                    .gap_1()
                    .child(self.workspace_button(
                        "ws-paste",
                        labels[35],
                        WorkspaceAction::Paste,
                        false,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-apply",
                        labels[36],
                        WorkspaceAction::Apply,
                        true,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-cancel-input",
                        labels[37],
                        WorkspaceAction::CancelInput,
                        false,
                        cx,
                    )),
            );
        }
        if let Some(error) = &ws.error {
            panel = panel.child(div().text_color(rgb(0xe88d70)).child(error.clone()));
        } else if let Some(notice) = ws.notice {
            panel = panel.child(
                div()
                    .text_color(rgb(t.accent))
                    .child(labels.get(notice).copied().unwrap_or("OK")),
            );
        }
        if ws.pending.is_some() {
            panel = panel.child(div().text_color(rgb(0xe8bd7a)).child(labels[28]));
            panel = panel.child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_1()
                    .child(self.workspace_button(
                        "ws-pending-save",
                        labels[24],
                        WorkspaceAction::Save,
                        true,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-pending-discard",
                        labels[33],
                        WorkspaceAction::Discard,
                        false,
                        cx,
                    ))
                    .child(self.workspace_button(
                        "ws-pending-keep",
                        labels[34],
                        WorkspaceAction::Keep,
                        false,
                        cx,
                    )),
            );
        }
        if wide {
            content = content.child(
                panel
                    .absolute()
                    .left(px(geometry.panel_left.unwrap()))
                    .top(px(board_top))
                    .w(px(PANEL_WIDTH))
                    .max_h(px(side + PLAYER_HEIGHT * 2. + TOOLBAR_HEIGHT))
                    .overflow_y_scroll(),
            );
        } else {
            let panel_top =
                board_top + PLAYER_HEIGHT * 2. + side + TOOLBAR_GAP + TOOLBAR_HEIGHT + 12.;
            content = content.child(
                div()
                    .absolute()
                    .left(px(MARGIN))
                    .right(px(MARGIN))
                    .top(px(panel_top))
                    .child(panel),
            );
            content = content.min_h(px(panel_top + 520.));
        }
        div()
            .id("position-workspace-scroll")
            .size_full()
            .overflow_y_scroll()
            .child(content)
            .into_any_element()
    }

    pub(super) fn analysis_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let app = &self.adapter.app;
        let words = crate::analysis_ui::words(app.settings.language);
        let t = Tokens::new(app.settings.theme);
        let status = match app.analysis.report.status {
            crate::uci::Status::Off => words[13],
            crate::uci::Status::Starting => words[14],
            crate::uci::Status::Ready => words[15],
            crate::uci::Status::Searching => words[16],
            crate::uci::Status::Complete => words[17],
            crate::uci::Status::Stopped => words[18],
            crate::uci::Status::Failed => words[19],
        };
        let mut panel = div()
            .flex()
            .flex_col()
            .gap_1()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(words[0]));
        panel = panel.child(div().text_color(rgb(t.muted)).child(status));
        let enabled = app.analysis.controller.is_some();
        panel = panel.child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(self.button(
                    "uci-choose",
                    words[1],
                    Command::Analysis(AnalysisAction::Choose),
                    false,
                    true,
                    cx,
                ))
                .child(self.button(
                    if enabled { "uci-disable" } else { "uci-enable" },
                    if enabled { words[3] } else { words[2] },
                    Command::Analysis(if enabled {
                        AnalysisAction::Disable
                    } else {
                        AnalysisAction::Enable
                    }),
                    enabled,
                    true,
                    cx,
                ))
                .child(self.button(
                    "uci-analyze",
                    words[4],
                    Command::Analysis(AnalysisAction::Analyze),
                    true,
                    enabled,
                    cx,
                ))
                .child(self.button(
                    "uci-stop",
                    words[5],
                    Command::Analysis(AnalysisAction::Stop),
                    false,
                    enabled,
                    cx,
                )),
        );
        panel = panel.child(
            div()
                .flex()
                .flex_wrap()
                .gap_1()
                .child(self.button(
                    "uci-multipv",
                    format!("MultiPV {}", app.analysis.config.multipv),
                    Command::Analysis(AnalysisAction::MultiPV),
                    false,
                    true,
                    cx,
                ))
                .child(self.button(
                    "uci-time",
                    format!("{} {} ms", words[6], app.analysis.config.movetime),
                    Command::Analysis(AnalysisAction::Time),
                    false,
                    true,
                    cx,
                ))
                .child(self.button(
                    "uci-threads",
                    format!("{} {}", words[7], app.analysis.config.threads),
                    Command::Analysis(AnalysisAction::Threads),
                    false,
                    true,
                    cx,
                ))
                .child(self.button(
                    "uci-hash",
                    format!("{} {} MB", words[8], app.analysis.config.hash),
                    Command::Analysis(AnalysisAction::Hash),
                    false,
                    true,
                    cx,
                )),
        );
        panel = panel.child(div().text_color(rgb(t.accent)).child(format!(
                "{} · {} · {}",
                words[9],
                crate::analysis_board::score_label(app.analysis.report.info.score),
                app.analysis
                    .report
                    .info
                    .depth
                    .map(|n| n.to_string())
                    .unwrap_or_else(|| "—".into())
            )));
        for (i, line) in app.analysis.report.lines.iter().enumerate() {
            if let Some(line) = line {
                let san = app
                    .workspace
                    .chess()
                    .and_then(|position| {
                        line.pv
                            .as_ref()
                            .map(|pv| crate::uci_protocol::variation(position, pv).san)
                    })
                    .unwrap_or_default();
                panel = panel.child(
                    self.button(
                        ("uci-line", i),
                        format!(
                            "{} {} · {}",
                            crate::analysis_board::score_label(line.score),
                            line.depth.map(|d| format!("d{d}")).unwrap_or_default(),
                            san
                        ),
                        Command::Analysis(AnalysisAction::Select(i)),
                        app.analysis.selected_line == i,
                        true,
                        cx,
                    )
                    .ghost()
                    .into_any_element(),
                );
            }
        }
        if let Some(error) = app
            .analysis
            .error
            .as_ref()
            .or(app.analysis.report.error.as_ref())
        {
            panel = panel.child(div().text_color(rgb(0xe88d70)).child(error.clone()));
        }
        panel.into_any_element()
    }
}
