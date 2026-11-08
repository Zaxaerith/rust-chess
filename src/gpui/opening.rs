//! Explorer presentation over the original path navigation and snapshot worker.
use super::*;
use crate::opening_app::{Action as O, Status};

impl Studio {
    pub(super) fn opening_page(
        &self,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let app = &self.adapter.app;
        let o = &app.opening;
        let w = crate::opening_ui::words(app.settings.language);
        let t = Tokens::new(app.settings.theme);
        let wide = width >= PANEL_BREAKPOINT;
        let side = ((height - HEADER - FOOTER - 144.)
            .min(width - 64. - if wide { PANEL_WIDTH + 16. } else { 0. })
            / 8.)
            .floor()
            * 8.;
        let title = o
            .book
            .as_ref()
            .zip(o.named.as_ref())
            .map(|(b, m)| {
                format!(
                    "{} {} · {} {} · {}",
                    b.entries[m.primary].eco,
                    b.entries[m.primary].name,
                    w[17],
                    m.candidates,
                    if m.exact { "Path" } else { "Transposition" }
                )
            })
            .unwrap_or_else(|| w[1].into());
        let mut tools = div().flex().flex_wrap().gap_1();
        for (id, label, a) in [
            (0, w[8], O::First),
            (1, w[9], O::Previous),
            (2, w[10], O::Next),
            (
                3,
                if o.busy() { w[6] } else { w[5] },
                if o.busy() { O::Cancel } else { O::Build },
            ),
        ] {
            tools = tools.child(self.button(
                ("opening-tool", id as usize),
                label,
                Command::Opening(a),
                false,
                true,
                cx,
            ));
        }
        tools = tools.child(self.button(
            "opening-flip",
            crate::position_ui::words(app.settings.language)[9],
            Command::Flip,
            false,
            true,
            cx,
        ));
        tools = tools.child(self.button(
            "repertoire-opening",
            crate::repertoire_ui::words(app.settings.language)[41],
            Command::Repertoire(crate::repertoire_app::Action::FromOpening),
            false,
            o.cursor > 0,
            cx,
        ));
        if !wide {
            tools = tools.child(self.button(
                "opening-pane",
                w[0],
                Command::ReplayPane,
                self.opening_pane,
                true,
                cx,
            ));
        }
        let mut content = div()
            .w(px(if wide {
                side + PANEL_WIDTH + 16.
            } else {
                width - 24.
            }))
            .mx_auto()
            .flex_1()
            .min_h_0()
            .flex()
            .gap_4();
        if wide || !self.opening_pane {
            content = content.child(div().flex_none().w(px(side)).mx_auto().child(self.board(
                side,
                &self.adapter.view(),
                cx,
            )));
        }
        if wide || self.opening_pane {
            let mut panel = div().w_full().flex().flex_col().gap_2();
            let state = w[match o.status {
                Status::Idle => 20,
                Status::Loading => 21,
                Status::Running => 22,
                Status::Cancelling => 23,
                Status::Ready => 24,
                Status::Cancelled => 25,
                Status::Failed => 26,
                Status::Stale => 28,
            }];
            panel = panel.child(format!(
                "{} {}/{}{}",
                state,
                o.progress.load(std::sync::atomic::Ordering::Relaxed),
                o.total,
                if o.cached { " ✓" } else { "" }
            ));
            if let Some(e) = &o.error {
                panel = panel.child(div().text_color(rgb(t.accent)).child(e.clone()));
            }
            let node = o
                .current_stats()
                .and_then(|s| s.nodes.get(&crate::game::position_key(o.position())));
            panel = panel.child(if let Some(n) = node {
                format!(
                    "{} {} · {} {}\n{}\n{} {}",
                    w[12],
                    n.counts.total(),
                    w[13],
                    n.counts.unfinished,
                    counts_text(&n.counts),
                    w[15],
                    n.counts.nonstandard
                )
            } else {
                w[11].into()
            });
            if let Some(b) = &o.book {
                let mut names = div().id("opening-names").max_h(px(60.)).overflow_y_scroll();
                for id in b
                    .positions
                    .get(&crate::game::position_key(o.position()))
                    .into_iter()
                    .flatten()
                {
                    let e = &b.entries[*id];
                    names = names.child(format!("{} {}", e.eco, e.name));
                }
                panel = panel.child(names);
            }
            let mut tabs = div().flex().flex_wrap().gap_1();
            for (i, label, a) in [
                (0, w[2], O::Moves),
                (1, w[3], O::Search),
                (2, w[4], O::Games),
            ] {
                tabs = tabs.child(self.button(
                    ("opening-tab", i),
                    label,
                    Command::Opening(a),
                    o.tab == i,
                    true,
                    cx,
                ));
            }
            panel = panel.child(tabs);
            if o.tab == 1 {
                panel = panel
                    .child(
                        div()
                            .flex()
                            .gap_1()
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(KitInput::new(&self.opening_input)),
                            )
                            .child(self.button(
                                "opening-search",
                                w[3],
                                Command::SearchOpening,
                                false,
                                true,
                                cx,
                            )),
                    )
                    .child(self.button(
                        "opening-clear",
                        w[19],
                        Command::Opening(O::Clear),
                        false,
                        true,
                        cx,
                    ));
            }
            panel = panel.child(div().text_color(rgb(t.muted)).child(w[27]));
            panel = panel.child(
                uniform_list(
                    "opening-rows",
                    app.opening_list_len(),
                    cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                        let app = &this.adapter.app;
                        let o = &app.opening;
                        let w = crate::opening_ui::words(app.settings.language);
                        range
                            .map(|i| {
                                let (action, text) = match o.tab {
                                    0 => {
                                        let m = &o.choices[i];
                                        (
                                            O::Choose(i),
                                            format!(
                                                "{} · {}",
                                                m.san,
                                                m.counts
                                                    .as_ref()
                                                    .map(counts_text)
                                                    .unwrap_or_else(|| w[16].into())
                                            ),
                                        )
                                    }
                                    1 => {
                                        let id = o.found[i];
                                        let e = &o.book.as_ref().unwrap().entries[id];
                                        (
                                            O::Reference(id),
                                            format!("{} {}\n{}", e.eco, e.name, w[16]),
                                        )
                                    }
                                    _ => {
                                        let (id, ply) = &o.related[i];
                                        let title = app
                                            .library
                                            .store
                                            .as_ref()
                                            .and_then(|l| l.entry(id).ok())
                                            .map(|e| {
                                                format!("{} — {} · {}", e.white, e.black, e.result)
                                            })
                                            .unwrap_or_else(|| id.clone());
                                        let eco = o
                                            .current_stats()
                                            .and_then(|s| s.classified.get(id))
                                            .and_then(|id| *id)
                                            .and_then(|id| o.book.as_ref()?.entries.get(id))
                                            .map(|e| e.eco.as_str())
                                            .unwrap_or(w[1]);
                                        (O::Game(i), format!("{}\nP{} {}", title, ply, eco))
                                    }
                                };
                                div()
                                    .id(("opening-row", i))
                                    .h(px(96.))
                                    .overflow_hidden()
                                    .child(
                                        this.button(
                                            ("opening-select", i),
                                            "",
                                            Command::Opening(action),
                                            false,
                                            true,
                                            cx,
                                        )
                                        .accessibility_label(text.clone())
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .text_left()
                                                .whitespace_normal()
                                                .line_clamp(4)
                                                .child(text.clone()),
                                        )
                                        .tooltip(text.clone())
                                        .h(px(92.))
                                        .w_full()
                                        .ghost(),
                                    )
                            })
                            .collect::<Vec<_>>()
                    }),
                )
                .h(px((height - HEADER - FOOTER - 300.).max(180.)))
                .flex_none(),
            );
            content = content.child(
                div()
                    .id("opening-panel-scroll")
                    .flex_1()
                    .min_w_0()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(panel),
            );
        }
        div()
            .id("opening-workspace")
            .overflow_y_scroll()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().child(title))
            .child(tools)
            .child(content)
            .child(
                div()
                    .id("opening-path")
                    .max_h(px(44.))
                    .overflow_y_scroll()
                    .text_color(rgb(t.muted))
                    .child(o.path.clone()),
            )
            .into_any_element()
    }
}

fn counts_text(c: &crate::opening_stats::Counts) -> String {
    let percent = c
        .percentages()
        .map(|p| format!("{:.1}/{:.1}/{:.1}% (n={})", p[0], p[1], p[2], c.decided()))
        .unwrap_or_else(|| "— (n=0)".into());
    format!(
        "W/D/L {}/{}/{} · *{} · {}",
        c.white, c.draws, c.black, c.unfinished, percent
    )
}
