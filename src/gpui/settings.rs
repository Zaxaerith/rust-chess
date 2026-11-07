use super::*;

impl Studio {
    pub(super) fn settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = self.adapter.app.settings;
        let tr = s.language.text();
        let t = Tokens::new(s.theme);
        let section = |name: &'static str, choices: Vec<AnyElement>| {
            div()
                .py_2()
                .child(div().mb_2().text_color(rgb(t.muted)).child(name))
                .child(div().flex().flex_wrap().gap_2().children(choices))
        };
        let mut form = div()
            .w_full()
            .max_w(px(880.))
            .flex()
            .flex_col()
            .gap_2()
            .child(div().mb_3().text_size(px(24.)).child(tr.settings));
        form = form.child(section(
            tr.mode,
            [
                (tr.two_players, None),
                (tr.play_white, Some(Color::Black)),
                (tr.play_black, Some(Color::White)),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (name, mode))| {
                self.button(
                    ("mode", i),
                    name,
                    Command::Action(UiAction::Mode(mode)),
                    s.mode == mode,
                    true,
                    cx,
                )
                .outline()
                .into_any_element()
            })
            .collect(),
        ));
        form = form.child(section(
            tr.difficulty,
            [tr.beginner, tr.easy, tr.medium, tr.hard, tr.master]
                .into_iter()
                .enumerate()
                .map(|(i, name)| {
                    self.button(
                        ("depth", i),
                        name,
                        Command::Action(UiAction::SetDifficulty(i as u32 + 1)),
                        s.ai_depth == i as u32 + 1,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        form = form.child(section(
            tr.theme,
            Theme::ALL
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("theme", i),
                        v.label(),
                        Command::Action(UiAction::SetTheme(v)),
                        s.theme == v,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        form = form.child(section(
            tr.board_skin,
            BoardStyle::ALL
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("board", i),
                        v.label(),
                        Command::Action(UiAction::SetPreference(PreferenceItem::BoardStyle, i)),
                        s.board_style == v,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        form = form.child(section(
            tr.piece_skin,
            PieceSet::ALL
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("pieces", i),
                        v.label(),
                        Command::Action(UiAction::SetPreference(PreferenceItem::PieceSet, i)),
                        s.piece_set == v,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        form = form.child(section(
            tr.language,
            Language::ALL
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("language", i),
                        v.native_name(),
                        Command::Action(UiAction::SetLanguage(v)),
                        s.language == v,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        let labels = if is_chinese(s.language) {
            ["棋钟", "坐标", "合法落点", "走棋动画", "走棋确认", "预走棋"]
        } else {
            [
                "Chess clock",
                "Coordinates",
                "Legal targets",
                "Move animation",
                "Confirm move",
                "Premoves",
            ]
        };
        let values = [
            s.board.chess_clock_enabled,
            s.board.coordinates,
            s.board.piece_destinations,
            s.board.piece_animation,
            s.board.move_confirmation,
            s.board.premoves,
        ];
        let items = [
            PreferenceItem::ChessClockEnabled,
            PreferenceItem::Coordinates,
            PreferenceItem::PieceDestinations,
            PreferenceItem::PieceAnimation,
            PreferenceItem::MoveConfirmation,
            PreferenceItem::Premoves,
        ];
        form = form.child(section(
            if is_chinese(s.language) {
                "对局与显示"
            } else {
                "Game & display"
            },
            items
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("preference", i),
                        format!("{} · {}", labels[i], if values[i] { "✓" } else { "—" }),
                        Command::Action(UiAction::SetPreference(v, usize::from(!values[i]))),
                        values[i],
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        div()
            .id("settings-scroll")
            .size_full()
            .overflow_y_scroll()
            .p_6()
            .flex()
            .flex_col()
            .items_center()
            .child(form)
            .into_any_element()
    }
}
