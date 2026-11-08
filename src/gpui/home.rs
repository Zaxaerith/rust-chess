use super::*;

impl Studio {
    pub(super) fn home(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = self.adapter.app.settings;
        let tr = s.language.text();
        let t = Tokens::new(s.theme);
        let has_game =
            self.adapter.app.records.has_game || self.adapter.app.records.resume.is_some();
        let mode = match s.mode {
            Some(Color::Black) => tr.play_white,
            Some(Color::White) => tr.play_black,
            None => tr.two_players,
        };
        let mut actions = div().flex().flex_wrap().gap_2();
        if has_game {
            actions = actions.child(
                self.button(
                    "continue",
                    crate::records_ui::label(s.language, crate::records_ui::Text::Resume),
                    Command::Continue,
                    true,
                    true,
                    cx,
                )
                .min_w(px(136.))
                .h(px(36.)),
            );
        }
        actions = actions.child(
            self.button(
                "start",
                if has_game { tr.new_game } else { tr.start_game },
                Command::Intent(Intent::Start),
                !has_game,
                true,
                cx,
            )
            .min_w(px(136.))
            .h(px(36.)),
        );
        actions = actions.child(
            self.button(
                "position-editor-entry",
                crate::position_ui::words(s.language)[0],
                Command::Workspace(WorkspaceAction::Enter),
                false,
                true,
                cx,
            )
            .min_w(px(136.))
            .h(px(36.)),
        );
        actions = actions
            .child(self.button(
                "library-home",
                crate::library_ui::words(s.language)[0],
                Command::Library(crate::library_app::Action::Enter),
                false,
                true,
                cx,
            ))
            .child(self.button(
                "pgn-open",
                crate::records_ui::label(s.language, crate::records_ui::Text::Open),
                Command::Record(crate::records_ui::Action::OpenPgn),
                false,
                true,
                cx,
            ));
        actions = actions.child(self.button(
            "opening-home",
            crate::opening_ui::words(s.language)[0],
            Command::Opening(crate::opening_app::Action::Enter),
            false,
            true,
            cx,
        ));
        actions = actions
            .child(self.button(
                "puzzle-home",
                crate::puzzle_ui::words(s.language)[0],
                Command::Puzzle(crate::puzzle_app::Action::Enter),
                false,
                true,
                cx,
            ))
            .child(self.button(
                "repertoire-home",
                crate::repertoire_ui::words(s.language)[0],
                Command::Repertoire(crate::repertoire_app::Action::Enter),
                false,
                true,
                cx,
            ));
        div()
            .id("home-scroll")
            .size_full()
            .overflow_y_scroll()
            .p_6()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(500.))
                    .max_w_full()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(self.brand(72.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(30.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Rust Chess"),
                                    )
                                    .child(div().mt_1().text_color(rgb(t.muted)).child(mode)),
                            ),
                    )
                    .child(div().mt_6().child(actions)),
            )
            .into_any_element()
    }
}
