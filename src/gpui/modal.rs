use super::*;

impl Studio {
    pub(super) fn dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = self.adapter.app.settings;
        let tr = s.language.text();
        let t = Tokens::new(s.theme);
        let zh = is_chinese(s.language);
        let title: String;
        let mut detail = String::new();
        let mut buttons = Vec::new();
        if let Some(modal) = self.adapter.modal {
            match modal {
                Modal::Resume => {
                    title = crate::records_ui::label(s.language, crate::records_ui::Text::Resume)
                        .into();
                    detail=if zh{"检测到未完成的对局。恢复原有棋局，或明确放弃后开始新局。"}else{"An unfinished game is available. Restore it or explicitly discard it before starting a new game."}.into();
                    buttons.push(
                        self.button(
                            "resume",
                            crate::records_ui::label(s.language, crate::records_ui::Text::Resume),
                            Command::Resume,
                            true,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                    buttons.push(
                        self.button(
                            "discard-resume",
                            tr.new_game,
                            Command::Decide(Decision::Discard),
                            false,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                    buttons.push(
                        self.button(
                            "later",
                            crate::records_ui::label(s.language, crate::records_ui::Text::Later),
                            Command::Later,
                            false,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                }
                Modal::Confirm(_) => {
                    title = if zh {
                        "保存当前对局？"
                    } else {
                        "Save the current game?"
                    }
                    .into();
                    detail=if zh{"保存成功后继续；放弃将明确丢弃当前未保存状态；取消则留在当前窗口。"}else{"Continue after saving, explicitly discard unsaved changes, or cancel to stay here."}.into();
                    buttons.push(
                        self.button(
                            "save",
                            if zh {
                                "保存并继续"
                            } else {
                                "Save and continue"
                            },
                            Command::Decide(Decision::Save),
                            true,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                    buttons.push(
                        self.button(
                            "discard",
                            if zh { "放弃" } else { "Discard" },
                            Command::Decide(Decision::Discard),
                            false,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                    buttons.push(
                        self.button(
                            "cancel",
                            crate::records_ui::label(s.language, crate::records_ui::Text::Cancel),
                            Command::Decide(Decision::Cancel),
                            false,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                }
            }
        } else if self.adapter.app.screen == Screen::PositionWorkspace
            && self.adapter.app.workspace.promotion.is_some()
        {
            title = tr.promotion.into();
            for (i, (role, name)) in [
                (Role::Queen, tr.queen),
                (Role::Rook, tr.rook),
                (Role::Bishop, tr.bishop),
                (Role::Knight, tr.knight),
            ]
            .into_iter()
            .enumerate()
            {
                buttons.push(
                    self.button(
                        ("workspace-promote", i),
                        name,
                        Command::WorkspacePromote(role),
                        true,
                        true,
                        cx,
                    )
                    .into_any_element(),
                );
            }
            buttons.push(
                self.workspace_button(
                    "workspace-promotion-cancel",
                    crate::records_ui::label(s.language, crate::records_ui::Text::Cancel),
                    WorkspaceAction::CancelPromotion,
                    false,
                    cx,
                )
                .into_any_element(),
            );
        } else if self.adapter.app.promotion.is_some() {
            title = tr.promotion.into();
            for (i, (role, name)) in [
                (Role::Queen, tr.queen),
                (Role::Rook, tr.rook),
                (Role::Bishop, tr.bishop),
                (Role::Knight, tr.knight),
            ]
            .into_iter()
            .enumerate()
            {
                buttons.push(
                    self.button(
                        ("promote", i),
                        name,
                        Command::Action(UiAction::Promote(role)),
                        true,
                        true,
                        cx,
                    )
                    .into_any_element(),
                );
            }
        } else if self.adapter.app.pending_move.is_some() {
            title = if zh { "确认走棋" } else { "Confirm move" }.into();
            buttons.push(
                self.button(
                    "confirm-move",
                    if zh { "确认" } else { "Confirm" },
                    Command::Action(UiAction::ConfirmMove),
                    true,
                    true,
                    cx,
                )
                .into_any_element(),
            );
            buttons.push(
                self.button(
                    "cancel-move",
                    crate::records_ui::label(s.language, crate::records_ui::Text::Cancel),
                    Command::Action(UiAction::CancelMove),
                    false,
                    true,
                    cx,
                )
                .into_any_element(),
            );
        } else {
            return None;
        }
        if let Some(error) = self
            .adapter
            .app
            .records
            .save_error
            .as_ref()
            .or(self.error.as_ref())
        {
            detail.push_str(&format!("\n{error}"));
        }
        Some(
            div()
                .absolute()
                .inset_0()
                .bg(rgba(0x000000a0))
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .id("studio-modal-card")
                        .tab_stop(false)
                        .w(px(500.))
                        .max_w_full()
                        .m_4()
                        .p_6()
                        .rounded(px(RADIUS))
                        .bg(rgb(t.surface))
                        .border_1()
                        .border_color(rgb(t.border))
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(div().text_xl().child(title))
                        .child(div().text_sm().text_color(rgb(t.muted)).child(detail))
                        .child(div().flex().flex_wrap().gap_2().children(buttons))
                        .focus_trap("studio-modal", &self.dialog_focus),
                )
                .into_any_element(),
        )
    }

    pub(super) fn replay_guard(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        self.adapter.app.advanced.pending.as_ref()?;
        let words = crate::advanced_ui::words(self.adapter.app.settings.language);
        let mut buttons = div().flex().flex_wrap().gap_2();
        for (i, label, action) in [
            (0usize, words[13], crate::advanced_app::Action::ExportExit),
            (1, words[14], crate::advanced_app::Action::Discard),
            (2, words[15], crate::advanced_app::Action::CancelExit),
        ] {
            buttons = buttons.child(self.button(
                ("replay-leave", i),
                label,
                Command::Advanced(action),
                i == 0,
                true,
                cx,
            ));
        }
        Some(
            self.modal_frame(
                "replay-leave-dialog",
                div()
                    .flex()
                    .flex_col()
                    .gap_4()
                    .child(words[12])
                    .child(self.adapter.app.advanced.error.clone().unwrap_or_default())
                    .child(buttons),
            ),
        )
    }
}
