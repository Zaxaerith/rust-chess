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
        use crate::preference_ui::{
            BEHAVIOR_PREFERENCES, CLOCK_PREFERENCES, DISPLAY_PREFERENCES, preference_label,
            preference_options, preference_selected_index,
        };
        form = form.child(section(
            tr.resolution,
            self.adapter
                .app
                .resolutions
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("resolution", i),
                        format!("{} × {}", v.0, v.1),
                        Command::Action(UiAction::SetResolution(*v)),
                        s.resolution == *v,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        form = form.child(section(
            tr.refresh_rate,
            self.adapter
                .app
                .refreshes
                .iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("fps", i),
                        format!("{} Hz", v),
                        Command::Action(UiAction::SetFps(*v)),
                        s.fps == *v,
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
            vec![
                self.button(
                    "flip-black",
                    if s.flip_for_black {
                        tr.flip_on
                    } else {
                        tr.flip_off
                    },
                    Command::Action(UiAction::SetFlipForBlack(!s.flip_for_black)),
                    s.flip_for_black,
                    true,
                    cx,
                )
                .outline()
                .into_any_element(),
            ],
        ));
        for (group, items) in [
            (&DISPLAY_PREFERENCES[2..], 0usize),
            (&BEHAVIOR_PREFERENCES[..], 1usize),
            (&CLOCK_PREFERENCES[..], 2usize),
        ] {
            let mut rows = div().flex().flex_col().gap_2();
            for (row, item) in group.iter().enumerate() {
                let selected = preference_selected_index(*item, &s);
                rows = rows.child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap_2()
                        .child(
                            div()
                                .w(px(210.))
                                .max_w_full()
                                .child(preference_label(*item, s.language)),
                        )
                        .children(
                            preference_options(*item, &s, s.language)
                                .into_iter()
                                .enumerate()
                                .map(|(i, (label, a))| {
                                    self.button(
                                        SharedString::from(format!("pref-{items}-{row}-{i}")),
                                        label
                                            .trim_start_matches("[x] ")
                                            .trim_start_matches("[ ] ")
                                            .to_string(),
                                        Command::Action(a),
                                        i == selected,
                                        true,
                                        cx,
                                    )
                                    .outline()
                                }),
                        ),
                );
            }
            form = form.child(div().py_2().child(rows));
        }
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
