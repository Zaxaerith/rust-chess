use super::*;
use crate::{advanced_app::Action as A, records_ui::Action as R};

impl Studio {
    pub(super) fn refresh_replay_rows(&mut self) {
        self.replay_rows = self
            .adapter
            .app
            .records
            .replay
            .as_ref()
            .map(|r| tree_rows(&r.tree))
            .unwrap_or_default();
    }
    pub(super) fn sync_note(&mut self, cx: &App) {
        if let Some(input) = &mut self.adapter.app.repertoire.input {
            input.text = self.note_input.read(cx).value().to_string();
            input.cursor = input.text.len();
        }
        if let Some(e) = &mut self.adapter.app.advanced.editor {
            e.text = self.note_input.read(cx).value().to_string();
            e.cursor = e.text.len();
        }
    }

    pub(super) fn replay_page(
        &self,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let Some(r) = &self.adapter.app.records.replay else {
            return div().into_any_element();
        };
        let t = Tokens::new(self.adapter.app.settings.theme);
        let words = crate::advanced_ui::words(self.adapter.app.settings.language);
        let player = |key: &str| {
            r.game
                .record
                .tags
                .get(key)
                .map(String::as_str)
                .unwrap_or("?")
        };
        let matchup = format!("{} — {}", player("White"), player("Black"));
        let mut view = self.adapter.view();
        self.adapter.app.replay_view(&mut view);
        // At narrow sizes the tree occupies its own pane, with the board collapsible.
        let narrow_tree = width < PANEL_BREAKPOINT && self.replay_tree_full;
        let g = WorkspaceGeometry::new(width, height, true).board;
        let mut page = div()
            .id("replay-workspace")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .p_3()
            .gap_2();
        let mut tools = div().flex().flex_wrap().gap_1();
        for (i, label, command) in [
            (0, "|◀", Command::Record(R::First)),
            (1, "◀", Command::Record(R::Previous)),
            (2, "▶", Command::Record(R::Next)),
            (3, "▶|", Command::Record(R::Last)),
            (
                4,
                if r.playing { words[4] } else { words[3] },
                Command::Advanced(A::Play),
            ),
            (
                5,
                crate::replay::SPEEDS[r.speed_index].0,
                Command::Advanced(A::Speed),
            ),
            (6, words[7], Command::Advanced(A::Parent)),
            (7, words[8], Command::Advanced(A::Mainline)),
            (8, "PGN ↑", Command::Record(R::OpenPgn)),
            (9, "PGN ↓", Command::Record(R::ExportPgn)),
            (
                10,
                crate::library_ui::words(self.adapter.app.settings.language)[22],
                Command::Library(crate::library_app::Action::Save),
            ),
            (
                11,
                crate::library_ui::words(self.adapter.app.settings.language)[23],
                Command::Library(crate::library_app::Action::Add),
            ),
        ] {
            tools = tools.child(self.button(
                ("replay-tool", i as usize),
                label,
                command,
                false,
                !(i == 10 && self.adapter.app.records.library_id.is_none()),
                cx,
            ));
        }
        if width < PANEL_BREAKPOINT {
            tools = tools.child(self.button(
                "replay-pane",
                words[2],
                Command::ReplayPane,
                false,
                true,
                cx,
            ));
        }
        tools = tools.child(self.button(
            "replay-flip",
            crate::position_ui::words(self.adapter.app.settings.language)[9],
            Command::Flip,
            false,
            true,
            cx,
        ));
        page = page.child(tools);
        let mut content = div()
            .w(px(if width >= PANEL_BREAKPOINT {
                g.side + PANEL_WIDTH + 16.
            } else {
                width - 24.
            }))
            .mx_auto()
            .flex_1()
            .min_h_0()
            .flex()
            .gap_4();
        if !narrow_tree {
            content = content.child(
                div()
                    .flex_none()
                    .w(px(g.side))
                    .child(self.board(g.side, &view, cx)),
            );
        }
        if width >= PANEL_BREAKPOINT || narrow_tree {
            let mut panel = div()
                .flex_1()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .gap_2()
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .child(self.button(
                            "tree-tab",
                            words[2],
                            Command::ReplayTab(ReplayTab::Tree),
                            self.replay_tab == ReplayTab::Tree,
                            true,
                            cx,
                        ))
                        .child(self.button(
                            "notes-tab",
                            words[9],
                            Command::ReplayTab(ReplayTab::Notes),
                            self.replay_tab == ReplayTab::Notes,
                            true,
                            cx,
                        ))
                        .child(self.button(
                            "replay-uci-tab",
                            crate::analysis_ui::words(self.adapter.app.settings.language)[0],
                            Command::ReplayTab(ReplayTab::Analysis),
                            self.replay_tab == ReplayTab::Analysis,
                            true,
                            cx,
                        ))
                        .child(self.button(
                            "replay-review-tab",
                            crate::review_ui::words(self.adapter.app.settings.language)[0],
                            Command::ReplayTab(ReplayTab::Review),
                            self.replay_tab == ReplayTab::Review,
                            true,
                            cx,
                        )),
                )
                .child(div().child(format!(
                    "{}{} · {}",
                    if r.dirty { "* " } else { "" },
                    words[0],
                    r.game.record.result
                )));
            panel = panel.child(div().text_color(rgb(t.muted)).child(matchup));
            if matches!(self.replay_tab, ReplayTab::Analysis | ReplayTab::Review) {
                panel = panel.child(
                    div()
                        .id("replay-context-scroll")
                        .flex_1()
                        .min_h_0()
                        .overflow_y_scroll()
                        .child(if self.replay_tab == ReplayTab::Review {
                            self.review_panel(cx)
                        } else {
                            self.analysis_panel(cx)
                        }),
                );
            } else if self.replay_tab == ReplayTab::Notes {
                let node = &r.tree.nodes[r.node];
                let text = format!(
                    "{}\n{}\n{}\n{}",
                    node.before.join("\n"),
                    node.san,
                    node.nags
                        .iter()
                        .map(|n| crate::advanced_app::nag_label(*n))
                        .collect::<Vec<_>>()
                        .join(" "),
                    node.after.join("\n")
                );
                panel = panel
                    .child(
                        div()
                            .flex()
                            .gap_2()
                            .child(self.button(
                                "edit-note",
                                words[9],
                                Command::Advanced(A::Comment),
                                false,
                                true,
                                cx,
                            ))
                            .child(self.button(
                                "edit-nag",
                                words[10],
                                Command::Advanced(A::Nags),
                                false,
                                true,
                                cx,
                            )),
                    )
                    .child(
                        div()
                            .id("replay-notes")
                            .flex_1()
                            .min_h_0()
                            .overflow_y_scroll()
                            .child(text),
                    );
            } else {
                // Virtual rows keep stable node IDs; indentation records RAV depth.
                panel = panel.child(
                    uniform_list(
                        "rav-tree",
                        self.replay_rows.len(),
                        cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                            let t = Tokens::new(this.adapter.app.settings.theme);
                            range
                                .map(|row| {
                                    let (id, depth) = this.replay_rows[row];
                                    let r = this.adapter.app.records.replay.as_ref().unwrap();
                                    let n = &r.tree.nodes[id];
                                    let label = format!(
                                        "{}{} {} {}",
                                        "  ".repeat(depth.min(12)),
                                        if id == 0 {
                                            "Initial position".into()
                                        } else {
                                            format!(
                                                "{}{} {}",
                                                r.tree.nodes[n.parent.unwrap()]
                                                    .position
                                                    .fullmoves(),
                                                if r.tree.nodes[n.parent.unwrap()].position.turn()
                                                    == Color::Black
                                                {
                                                    "..."
                                                } else {
                                                    "."
                                                },
                                                n.san
                                            )
                                        },
                                        n.nags
                                            .iter()
                                            .map(|v| crate::advanced_app::nag_label(*v))
                                            .collect::<Vec<_>>()
                                            .join(" "),
                                        n.branch_result.as_deref().unwrap_or("")
                                    );
                                    div()
                                        .id(("rav-node", id))
                                        .h(px(28.))
                                        .px_2()
                                        .overflow_hidden()
                                        .bg(rgb(if id == r.node { t.raised } else { t.bg }))
                                        .child(label)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.command(Command::Advanced(A::Node(id)), window, cx)
                                        }))
                                })
                                .collect::<Vec<_>>()
                        }),
                    )
                    .flex_1()
                    .min_h_0(),
                );
            }
            if let Some(error) = &self.adapter.app.advanced.error {
                panel = panel.child(div().text_color(rgb(t.accent)).child(error.clone()));
            }
            panel = panel.child(
                self.adapter
                    .app
                    .library
                    .error
                    .clone()
                    .or(self.adapter.app.library.notice.clone())
                    .unwrap_or_default(),
            );
            content = content.child(panel);
        }
        page.child(content).into_any_element()
    }

    pub(super) fn archive_dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        if self.adapter.app.advanced.pending.is_some() {
            return None;
        }
        let words = crate::advanced_ui::words(self.adapter.app.settings.language);
        let mut body = div().flex().flex_col().gap_3();
        if let Some(editor) = &self.adapter.app.advanced.editor {
            let kind = match editor.kind {
                crate::advanced_app::EditKind::Before => "着前 / Before",
                crate::advanced_app::EditKind::After => "着后 / After",
                crate::advanced_app::EditKind::Nags => "NAG",
            };
            body = body.child(format!("{} · {}", words[9], kind));
            body = body
                .child(gpui_kit::component::input::Textarea::new(&self.note_input))
                .child(
                    div().flex().flex_wrap().gap_2().children(
                        [
                            (words[16], A::Apply),
                            (words[15], A::CancelEdit),
                            (words[17], A::Clear),
                            (words[18], A::ToggleBefore),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(i, (label, a))| {
                            self.button(
                                ("note-action", i),
                                label,
                                Command::Advanced(a),
                                false,
                                true,
                                cx,
                            )
                        }),
                    ),
                )
                .child(self.adapter.app.advanced.error.clone().unwrap_or_default());
        } else if self.adapter.app.library.remove.is_some() {
            let w = crate::library_ui::words(self.adapter.app.settings.language);
            body = body
                .child(w[16])
                .child(self.button(
                    "remove-confirm",
                    w[17],
                    Command::Library(crate::library_app::Action::ConfirmRemove),
                    true,
                    true,
                    cx,
                ))
                .child(self.button(
                    "remove-cancel",
                    w[27],
                    Command::Library(crate::library_app::Action::CancelRemove),
                    false,
                    true,
                    cx,
                ));
        } else {
            return None;
        }
        Some(self.modal_frame("archive-modal", body))
    }
}

fn tree_rows(tree: &crate::annotated_game::AnnotatedGame) -> Vec<(usize, usize)> {
    let mut rows = Vec::new();
    let mut stack = vec![(0, 0)];
    while let Some((id, depth)) = stack.pop() {
        rows.push((id, depth));
        for (i, child) in tree.nodes[id].children.iter().enumerate().rev() {
            stack.push((*child, depth + usize::from(i > 0)));
        }
    }
    rows
}
#[cfg(test)]
mod tests {
    use super::{A, Command, Intent, NativeAdapter, R, command_allowed, tree_rows};
    #[test]
    fn nested_tree_projection_preserves_all_ids_and_modal_scope() {
        let mut a = NativeAdapter::new(true);
        a.app
            .import_annotated_bytes(b"[Result \"*\"]\n\n1. e4 (1. d4 d5 (1... Nf6)) e5 *")
            .unwrap();
        let tree = &a.app.records.replay.as_ref().unwrap().tree;
        let rows = tree_rows(tree);
        assert_eq!(rows.len(), tree.nodes.len());
        assert!(rows.iter().any(|(_, depth)| *depth == 2));
        let ids: std::collections::BTreeSet<_> = rows.iter().map(|(id, _)| *id).collect();
        assert_eq!(ids, (0..tree.nodes.len()).collect());
        a.app.handle_advanced_action(A::Comment);
        assert!(!command_allowed(&a, Command::Record(R::Next)));
        assert!(!command_allowed(&a, Command::Intent(Intent::Menu)));
        assert!(command_allowed(&a, Command::Advanced(A::Apply)));
        assert!(command_allowed(&a, Command::Advanced(A::CancelEdit)));
    }
}
