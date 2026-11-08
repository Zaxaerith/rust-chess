use super::*;

impl Studio {
    pub(super) fn player(
        &self,
        color: Color,
        view: &ViewState,
        side: f32,
        cx: &mut Context<Self>,
    ) -> Div {
        let t = Tokens::new(view.settings.theme);
        let tr = view.settings.language.text();
        let active = view.result.is_none() && view.pos.turn() == color;
        let remaining = if color == Color::White {
            view.white_clock
        } else {
            view.black_clock
        };
        let clock = if view.settings.board.chess_clock_enabled {
            crate::preference_ui::format_clock(remaining, view.settings.board.clock_tenths)
        } else {
            "—".into()
        };
        let side_name = if color == Color::White {
            tr.white
        } else {
            tr.black
        };
        let name = self
            .adapter
            .app
            .records
            .metadata
            .tags
            .get(if color == Color::White {
                "White"
            } else {
                "Black"
            })
            .filter(|name| !name.is_empty() && name.as_str() != "?")
            .map(|name| format!("{side_name} · {name}"))
            .unwrap_or_else(|| side_name.into());
        div()
            .w(px(side))
            .h(px(PLAYER_HEIGHT))
            .flex_none()
            .flex()
            .items_center()
            .when(
                view.settings.board.clock_position == crate::preferences::ClockPosition::Left,
                |d| d.flex_row_reverse(),
            )
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_color(rgb(if active { t.text } else { t.muted }))
                    .child(name),
            )
            .when(
                view.settings.board.chess_clock_enabled
                    && view.settings.board.give_more_time
                        != crate::preferences::AccessPolicy::Never
                    && view.result.is_none(),
                |d| {
                    d.child(self.button(
                        ("clock-add", if color == Color::White { 0usize } else { 1 }),
                        "+15",
                        Command::Action(UiAction::AddClockTime(color)),
                        false,
                        true,
                        cx,
                    ))
                },
            )
            .child(
                div()
                    .when(remaining <= Duration::from_secs(30), |d| {
                        d.text_color(rgb(t.accent))
                    })
                    .flex_none()
                    .h(px(24.))
                    .px_2()
                    .rounded(px(2.))
                    .flex()
                    .items_center()
                    .bg(rgb(if active { t.raised } else { t.bg }))
                    .font_family("Consolas")
                    .text_size(px(20.))
                    .line_height(relative(1.))
                    .child(clock),
            )
    }

    pub(super) fn game(&self, width: f32, height: f32, cx: &mut Context<Self>) -> AnyElement {
        if self.game_analysis && width < PANEL_BREAKPOINT {
            return div()
                .id("compact-game-analysis")
                .size_full()
                .p_3()
                .overflow_y_scroll()
                .child(self.analysis_panel(cx))
                .into_any_element();
        }
        let view = self.adapter.view();
        let t = Tokens::new(view.settings.theme);
        let tr = view.settings.language.text();
        let layout = WorkspaceGeometry::new(width, height, self.game_panel_visible());
        let geometry = layout.board;
        let side = geometry.side;
        let top = if self.flipped ^ self.adapter.flipped() {
            Color::White
        } else {
            Color::Black
        };
        let icons_only = side < 400.
            || (!is_chinese(view.settings.language)
                && view.settings.language != Language::English
                && side < 640.);
        let mut toolbar = div()
            .w_full()
            .h(px(TOOLBAR_HEIGHT))
            .mt(px(TOOLBAR_GAP))
            .flex()
            .items_center()
            .gap_1()
            .child(
                self.tool_button(
                    "undo",
                    tr.undo,
                    IconName::Undo2,
                    Command::Action(UiAction::Undo),
                    icons_only,
                    cx,
                )
                .disabled(
                    view.history_sans.is_empty()
                        || view.settings.board.takebacks == crate::preferences::AccessPolicy::Never,
                ),
            )
            .child(self.tool_button(
                "flip",
                crate::position_ui::words(view.settings.language)[9],
                IconName::RotateCw,
                Command::Flip,
                icons_only,
                cx,
            ))
            .child(
                self.tool_button(
                    "hint",
                    tr.hint,
                    IconName::Search,
                    Command::Action(UiAction::Hint),
                    icons_only,
                    cx,
                )
                .disabled(view.ai_thinking || view.hint_thinking || view.result.is_some()),
            )
            .child(div().flex_1());
        if width >= PANEL_BREAKPOINT {
            toolbar = toolbar.child(
                self.tool_button(
                    "panel-toggle",
                    tr.moves,
                    IconName::PanelRight,
                    Command::Panel,
                    true,
                    cx,
                )
                .when(self.panel, |button| button.secondary()),
            );
        }
        toolbar = toolbar.child(self.tool_button(
            "new",
            tr.new_game,
            IconName::Plus,
            Command::Intent(Intent::New),
            icons_only,
            cx,
        ));
        toolbar = toolbar.child(
            self.tool_button(
                "live-replay",
                crate::records_ui::label(view.settings.language, crate::records_ui::Text::Replay),
                IconName::BookOpen,
                Command::Record(crate::records_ui::Action::Replay),
                icons_only,
                cx,
            )
            .disabled(!self.adapter.app.records.has_game),
        );
        toolbar = toolbar.child(self.tool_button(
            "live-files",
            "PGN / FEN",
            IconName::FileText,
            Command::GameFiles,
            true,
            cx,
        ));
        let center = div()
            .absolute()
            .left(px(geometry.left))
            .top(px(geometry.top - HEADER - PLAYER_HEIGHT))
            .w(px(side))
            .flex()
            .flex_col()
            .child(self.player(top, &view, side, cx))
            .child(self.board(side, &view, cx))
            .child(self.player(!top, &view, side, cx))
            .child(toolbar);
        let mut content = div().size_full().relative().child(center);
        if let Some(left) = layout.panel_left {
            let mut moves = div()
                .id("moves")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col();
            for (i, pair) in view
                .history_sans
                .iter()
                .filter(|_| view.settings.board.show_move_list)
                .collect::<Vec<_>>()
                .chunks(2)
                .enumerate()
            {
                let cell = |text: String, last: bool| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .h(px(26.))
                        .px_2()
                        .flex()
                        .items_center()
                        .when(last, |d| d.bg(rgb(t.raised)).text_color(rgb(t.accent)))
                        .child(text)
                };
                moves = moves.child(
                    div()
                        .h(px(26.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .w(px(28.))
                                .flex_none()
                                .text_color(rgb(t.muted))
                                .child(format!("{}.", i + 1)),
                        )
                        .child(cell(
                            crate::preference_ui::move_notation(
                                pair[0],
                                view.settings.board.piece_notation,
                            ),
                            i * 2 + 1 == view.history_sans.len(),
                        ))
                        .child(cell(
                            pair.get(1)
                                .map(|s| {
                                    crate::preference_ui::move_notation(
                                        s,
                                        view.settings.board.piece_notation,
                                    )
                                })
                                .unwrap_or_default(),
                            i * 2 + 2 == view.history_sans.len(),
                        )),
                );
            }
            if view.history_sans.is_empty() {
                moves = moves.child(
                    div()
                        .pt_2()
                        .text_color(rgb(t.muted))
                        .child(session_words(view.settings.language).0),
                );
            }
            content = content.child(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(geometry.top - HEADER - PLAYER_HEIGHT))
                    .w(px(PANEL_WIDTH))
                    .h(px(side + PLAYER_HEIGHT * 2.))
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .child(
                        div()
                            .h(px(PLAYER_HEIGHT))
                            .flex_none()
                            .flex()
                            .items_center()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(
                                view.suggestion
                                    .as_ref()
                                    .map(|(_, _, san)| format!("{}: {}", tr.hint, san))
                                    .unwrap_or_default(),
                            )
                            .child(if self.game_analysis {
                                crate::analysis_ui::words(view.settings.language)[0]
                            } else {
                                tr.moves
                            }),
                    )
                    .child(
                        div()
                            .text_color(rgb(t.muted))
                            .pb_3()
                            .child(crate::ui_model::status_text(&view)),
                    )
                    .child(
                        div()
                            .when(self.game_analysis, |d| d.hidden())
                            .h(px(26.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .border_b_1()
                            .border_color(rgb(t.border))
                            .text_size(px(11.))
                            .text_color(rgb(t.muted))
                            .child(div().w(px(28.)).child("#"))
                            .child(div().flex_1().px_2().child(tr.white))
                            .child(div().flex_1().px_2().child(tr.black)),
                    )
                    .child(if self.game_analysis {
                        div()
                            .id("live-analysis-scroll")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(self.analysis_panel(cx))
                            .into_any_element()
                    } else {
                        moves.into_any_element()
                    }),
            );
        }
        content.into_any_element()
    }
}
