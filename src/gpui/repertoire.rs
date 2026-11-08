//! Personal content and memory training remain owned by the shared RepState.
use super::*;
use crate::repertoire_app::{Action as R, Page};
impl Studio {
    pub(super) fn repertoire_page(
        &self,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let app = &self.adapter.app;
        let r = &app.repertoire;
        let w = crate::repertoire_ui::words(app.settings.language);
        let book = r.book();
        let has_book = book.is_some();
        let mut panel = div().flex().flex_col().gap_2();
        let mut tools = div().flex().flex_wrap().gap_1();
        if r.page == Page::Home {
            for (i, label, a, can) in [
                (0, w[1], R::NewWhite, true),
                (1, w[2], R::NewBlack, true),
                (2, w[3], R::Rename, has_book),
                (3, w[32], R::BookNote, has_book),
                (4, w[4], R::Edit, has_book),
                (5, w[5], R::Train, has_book),
                (6, w[6], R::RemoveBook, has_book),
                (7, w[26], R::Export, true),
                (8, w[27], R::Import, true),
            ] {
                tools = tools.child(self.button(
                    ("rep-home-tool", i as usize),
                    label,
                    Command::Repertoire(a),
                    false,
                    can,
                    cx,
                ));
            }
        } else if r.page == Page::Edit {
            for (i, label, a, can) in [
                (0, w[11], R::SaveRoute, true),
                (1, w[12], R::Branch, true),
                (2, w[13], R::RemoveRoute, r.route.is_some()),
                (3, w[14], R::First, true),
                (4, w[15], R::Previous, true),
                (5, w[16], R::Next, true),
                (6, w[33], R::RouteName, true),
                (7, w[34], R::RouteNote, true),
            ] {
                tools = tools.child(self.button(
                    ("rep-edit-tool", i as usize),
                    label,
                    Command::Repertoire(a),
                    false,
                    can,
                    cx,
                ));
            }
        } else {
            for (i, label, a) in [
                (0, w[17], R::Hint),
                (1, w[18], R::Reveal),
                (2, w[19], R::Retry),
                (3, w[20], R::NextItem),
            ] {
                tools = tools.child(self.button(
                    ("rep-train-tool", i as usize),
                    label,
                    Command::Repertoire(a),
                    false,
                    true,
                    cx,
                ));
            }
        }
        panel = panel.child(tools);
        if r.page != Page::Edit {
            panel = panel.child(self.button(
                "rep-mode",
                format!("{}: {}", w[21], w[22 + r.mode]),
                Command::Repertoire(R::Mode),
                false,
                true,
                cx,
            ));
        }
        if let Some(b) = book {
            panel = panel
                .child(format!(
                    "{} · {}",
                    b.name,
                    if b.side.color() == Color::White {
                        app.settings.language.text().white
                    } else {
                        app.settings.language.text().black
                    }
                ))
                .child(b.note.clone());
        }
        if r.pending_route.is_some() {
            panel = panel
                .child(w[40])
                .child(format!("{} {}", w[42], r.import_plies))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap_1()
                        .child(self.button(
                            "rep-prefix-less",
                            w[44],
                            Command::Repertoire(R::PrefixLess),
                            false,
                            true,
                            cx,
                        ))
                        .child(self.button(
                            "rep-prefix-more",
                            w[43],
                            Command::Repertoire(R::PrefixMore),
                            false,
                            true,
                            cx,
                        ))
                        .child(self.button(
                            "rep-add-pending",
                            w[41],
                            Command::Repertoire(R::AddPending),
                            true,
                            has_book,
                            cx,
                        )),
                );
        }
        if r.page == Page::Train {
            panel = panel
                .child(r.training_status.clone())
                .child(r.training_detail.clone());
        } else if r.page == Page::Edit {
            panel = panel
                .child(format!(
                    "{} {} / {} {}",
                    if r.dirty { w[35] } else { "" },
                    r.cursor,
                    r.moves.len(),
                    r.eco
                ))
                .child(r.path.clone())
                .child(r.route_name.clone())
                .child(r.route_note.clone());
        }
        panel = panel.child(r.stats.clone());
        if let Some(e) = &r.error {
            panel = panel.child(e.clone());
        }
        if let Some(e) = &r.notice {
            panel = panel.child(e.clone());
        }
        panel = panel.child(self.button(
            "rep-details",
            w[47],
            Command::Repertoire(R::Details),
            false,
            true,
            cx,
        ));
        if r.page == Page::Home {
            let books = uniform_list(
                "rep-books",
                r.content.repertoires.len(),
                cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                    let r = &this.adapter.app.repertoire;
                    let tr = this.adapter.app.settings.language.text();
                    range
                        .map(|i| {
                            let b = &r.content.repertoires[i];
                            let text = format!(
                                "{} · {}\n{} · {}",
                                b.name,
                                if b.side.color() == Color::White {
                                    tr.white
                                } else {
                                    tr.black
                                },
                                b.routes.len(),
                                r.book_stats.get(&b.id).cloned().unwrap_or_default()
                            );
                            div().id(("rep-book", i)).h(px(64.)).child(
                                this.button(
                                    ("rep-book-select", i),
                                    "",
                                    Command::Repertoire(R::SelectBook(i)),
                                    r.selected.as_ref() == Some(&b.id),
                                    true,
                                    cx,
                                )
                                .tooltip(text.clone())
                                .child(
                                    div()
                                        .whitespace_normal()
                                        .text_left()
                                        .line_clamp(2)
                                        .child(text),
                                )
                                .h(px(60.))
                                .w_full(),
                            )
                        })
                        .collect::<Vec<_>>()
                }),
            )
            .flex_1()
            .min_h(px(150.));
            let empty = if r.content.repertoires.is_empty() {
                w[9]
            } else {
                ""
            };
            let body = if width >= PANEL_BREAKPOINT {
                div()
                    .flex_1()
                    .min_h_0()
                    .flex()
                    .gap_4()
                    .child(books)
                    .child(
                        div()
                            .id("rep-home-panel")
                            .w(px(PANEL_WIDTH))
                            .overflow_y_scroll()
                            .child(panel),
                    )
                    .into_any_element()
            } else {
                div()
                    .id("rep-home-compact")
                    .flex_1()
                    .min_h_0()
                    .overflow_y_scroll()
                    .child(panel)
                    .child(books.h(px(240.)).flex_none())
                    .into_any_element()
            };
            return div()
                .size_full()
                .p_3()
                .flex()
                .flex_col()
                .gap_3()
                .child(div().text_lg().child(w[0]))
                .child(empty)
                .child(body)
                .into_any_element();
        }
        if r.page == Page::Edit {
            let count = book.map_or(0, |b| b.routes.len());
            panel = panel.child(w[8]).child(
                uniform_list(
                    "rep-routes",
                    count,
                    cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                        let r = &this.adapter.app.repertoire;
                        range
                            .map(|i| {
                                let route = &r.book().unwrap().routes[i];
                                div().id(("rep-route", i)).h(px(34.)).child(
                                    this.button(
                                        ("rep-route-select", i),
                                        format!(
                                            "{} · {}",
                                            if route.name.is_empty() {
                                                format!("#{}", i + 1)
                                            } else {
                                                route.name.clone()
                                            },
                                            route.moves.len()
                                        ),
                                        Command::Repertoire(R::SelectRoute(i)),
                                        r.route.as_ref() == Some(&route.id),
                                        true,
                                        cx,
                                    )
                                    .tooltip(route.note.clone())
                                    .w_full(),
                                )
                            })
                            .collect::<Vec<_>>()
                    }),
                )
                .h(px(180.))
                .flex_none(),
            );
        }
        self.training_workspace(
            width,
            height,
            format!("{} · {}", w[0], book.map(|b| b.name.as_str()).unwrap_or("")),
            panel.into_any_element(),
            cx,
        )
    }
}
