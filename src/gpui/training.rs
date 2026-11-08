//! Shared board geometry and modal presentation for the two independent trainers.
use super::*;
impl Studio {
    pub(super) fn training_workspace(
        &self,
        width: f32,
        height: f32,
        title: String,
        panel: AnyElement,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let g = WorkspaceGeometry::new(width, height, true);
        let mut content = div().relative().size_full();
        if width < PANEL_BREAKPOINT && self.training_pane {
            return div()
                .id("training-compact")
                .size_full()
                .p_3()
                .overflow_y_scroll()
                .child(panel)
                .into_any_element();
        }
        content = content.child(
            div()
                .absolute()
                .left(px(g.board.left))
                .top(px(g.board.top - HEADER - PLAYER_HEIGHT))
                .w(px(g.board.side))
                .flex()
                .flex_col()
                .child(div().h(px(PLAYER_HEIGHT)).overflow_hidden().child(title))
                .child(self.board(g.board.side, &self.adapter.view(), cx))
                .child(div().mt_2().child(self.tool_button(
                    "training-flip",
                    crate::position_ui::words(self.adapter.app.settings.language)[9],
                    IconName::RotateCw,
                    Command::Flip,
                    false,
                    cx,
                ))),
        );
        if let Some(left) = g.panel_left {
            content = content.child(
                div()
                    .id("training-panel")
                    .absolute()
                    .left(px(left))
                    .top(px(g.board.top - HEADER - PLAYER_HEIGHT))
                    .w(px(PANEL_WIDTH))
                    .h(px(g.board.side + PLAYER_HEIGHT * 2. + TOOLBAR_HEIGHT))
                    .overflow_y_scroll()
                    .child(panel),
            );
        }
        content.into_any_element()
    }

    pub(super) fn pointer_geometry(&self, width: f32, height: f32) -> BoardGeometry {
        BoardGeometry::for_workspace(
            width,
            height,
            if matches!(self.adapter.app.screen, Screen::Puzzle | Screen::Repertoire) {
                true
            } else {
                self.game_panel_visible()
            },
        )
    }

    pub(super) fn game_panel_visible(&self) -> bool {
        let s = self.adapter.app.settings;
        self.panel
            && (self.adapter.app.screen != Screen::Game
                || self.game_analysis
                || (!s.board.immersive_mode && s.board.zen_mode == crate::preferences::ZenMode::No))
    }

    pub(super) fn training_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.adapter.modal.is_some() || self.adapter.app.advanced.pending.is_some() {
            return None;
        }
        let r = &self.adapter.app.repertoire;
        let w = crate::repertoire_ui::words(self.adapter.app.settings.language);
        let mut body = div().flex().flex_col().gap_3();
        use crate::repertoire_app::{Action as R, Confirm};
        let actions: Vec<(&str, R)>;
        if self.adapter.app.screen == Screen::Repertoire
            && let Some(confirm) = r.confirm
        {
            body = body.child(
                w[match confirm {
                    Confirm::Progress => 75,
                    Confirm::Leave => 36,
                    _ => 39,
                }],
            );
            actions = match confirm {
                Confirm::Progress => vec![
                    (w[73], R::SaveProgress),
                    (w[74], R::DiscardProgress),
                    (w[38], R::KeepEdit),
                ],
                Confirm::Leave => vec![
                    (w[11], R::SaveRoute),
                    (w[37], R::DiscardEdit),
                    (w[38], R::KeepEdit),
                ],
                _ => vec![
                    (
                        if confirm == Confirm::Book {
                            w[6]
                        } else {
                            w[13]
                        },
                        R::ConfirmRemove,
                    ),
                    (w[30], R::CancelRemove),
                ],
            };
        } else if self.adapter.app.screen == Screen::Repertoire && r.input.is_some() {
            body = body
                .child(w[48])
                .child(gpui_kit::component::input::Textarea::new(&self.note_input));
            actions = vec![(w[31], R::ApplyText), (w[30], R::CancelText)];
        } else if self.adapter.app.screen == Screen::Repertoire && r.pending_backup.is_some() {
            body = body.child(w[27]);
            actions = vec![
                (w[28], R::ImportNew),
                (w[29], R::ImportMerge),
                (w[30], R::CancelImport),
            ];
        } else if self.training_details {
            body = body
                .child(
                    div()
                        .id("training-detail-text")
                        .max_h(px(280.))
                        .overflow_y_scroll()
                        .child(self.adapter.app.records.message.clone().unwrap_or_default()),
                )
                .child(self.button(
                    "training-detail-close",
                    crate::records_ui::label(
                        self.adapter.app.settings.language,
                        crate::records_ui::Text::Cancel,
                    ),
                    Command::DismissDetails,
                    false,
                    true,
                    cx,
                ));
            return Some(self.modal_frame("training-details", body));
        } else {
            return None;
        }
        if let Some(e) = &r.error {
            body = body.child(e.clone());
        }
        body = body.child(div().flex().flex_wrap().gap_2().children(
            actions.into_iter().enumerate().map(|(i, (label, a))| {
                self.button(
                    ("repertoire-dialog", i),
                    label.to_string(),
                    Command::Repertoire(a),
                    false,
                    true,
                    cx,
                )
            }),
        ));
        Some(self.modal_frame("repertoire-dialog", body))
    }
}

#[cfg(test)]
mod tests {
    use super::{
        Command, Decision, Intent, Modal, NativeAdapter, Role, Screen, UiAction, command_allowed,
    };
    use crate::repertoire_app::{Action as R, Confirm};
    #[test]
    fn trainer_modals_and_promotions_do_not_allow_background_navigation() {
        let mut a = NativeAdapter::new(true);
        a.app.screen = Screen::Repertoire;
        for (confirm, ok) in [
            (Confirm::Leave, R::SaveRoute),
            (Confirm::Progress, R::SaveProgress),
            (Confirm::Book, R::ConfirmRemove),
        ] {
            a.app.repertoire.confirm = Some(confirm);
            assert!(command_allowed(&a, Command::Repertoire(ok)));
            assert!(!command_allowed(&a, Command::Intent(Intent::Settings)));
            assert!(!command_allowed(
                &a,
                Command::Action(UiAction::PointerDown(shakmaty::Square::E2))
            ));
        }
        a.app.repertoire.confirm = None;
        a.repertoire_action(R::NewWhite);
        assert!(command_allowed(&a, Command::Repertoire(R::ApplyText)));
        assert!(!command_allowed(&a, Command::Repertoire(R::Train)));
        a.app.repertoire.input = None;
        a.app.screen = Screen::Puzzle;
        a.app.puzzles.promotion = Some((shakmaty::Square::A7, shakmaty::Square::A8));
        assert!(command_allowed(
            &a,
            Command::Action(UiAction::Promote(Role::Knight))
        ));
        assert!(!command_allowed(
            &a,
            Command::Puzzle(crate::puzzle_app::Action::Next)
        ));
        a.modal = Some(Modal::Confirm(Intent::Close));
        assert!(command_allowed(&a, Command::Decide(Decision::Cancel)));
        a.modal = None;
        a.app.screen = Screen::Game;
        a.app.puzzles.promotion = None;
        a.app.records.fen_input = Some(String::new());
        assert!(command_allowed(
            &a,
            Command::Record(crate::records_ui::Action::ApplyFen)
        ));
        assert!(!command_allowed(&a, Command::Action(UiAction::Undo)));
    }
}
