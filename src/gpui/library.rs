use super::*;
use crate::library_app::Action as A;
impl Studio {
    pub(super) fn library_page(&self, cx: &mut Context<Self>) -> AnyElement {
        let l = &self.adapter.app.library;
        let w = crate::library_ui::words(self.adapter.app.settings.language);
        let mut tools = div().flex().flex_wrap().gap_2();
        for (i, label, a) in [
            (0, w[2], A::Import),
            (1, w[3], A::Open),
            (2, w[4], A::Favorite),
            (3, w[5], A::Favorites),
            (4, crate::library_app::RESULTS[l.result], A::Result),
            (
                5,
                w[match l.sort {
                    crate::library::Sort::Recent => 8,
                    crate::library::Sort::Date => 9,
                    crate::library::Sort::Players => 10,
                    crate::library::Sort::Favorite => 11,
                }],
                A::Sort,
            ),
            (6, w[12], A::Export),
            (7, w[13], A::Remove),
            (8, w[25], A::Check),
            (9, w[24], A::Clear),
        ] {
            tools = tools.child(self.button(
                ("library-tool", i as usize),
                if label.is_empty() { w[6] } else { label },
                Command::Library(a),
                matches!(a, A::Favorites) && l.favorites,
                !l.busy()
                    && (!matches!(a, A::Open | A::Favorite | A::Remove | A::Export)
                        || l.selected.is_some()),
                cx,
            ));
        }
        tools = tools.child(self.button(
            "opening-library",
            crate::opening_ui::words(self.adapter.app.settings.language)[0],
            Command::Opening(crate::opening_app::Action::Enter),
            false,
            !l.busy(),
            cx,
        ));
        tools = tools.child(self.button(
            "repertoire-library",
            crate::repertoire_ui::words(self.adapter.app.settings.language)[41],
            Command::Repertoire(crate::repertoire_app::Action::FromLibrary),
            false,
            !l.busy() && l.selected.is_some(),
            cx,
        ));
        if l.busy() {
            tools = tools.child(self.button(
                "cancel-import",
                w[27],
                Command::CancelImport,
                false,
                true,
                cx,
            ));
        }
        let status = if l.busy() {
            format!(
                "{} {}",
                w[26],
                l.progress.load(std::sync::atomic::Ordering::Relaxed)
            )
        } else {
            l.error.clone().or(l.notice.clone()).unwrap_or_default()
        };
        div()
            .size_full()
            .p_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().text_lg().child(w[0]))
            .child(tools)
            .child(
                div()
                    .flex()
                    .gap_2()
                    .child(div().flex_1().child(KitInput::new(&self.text_input)))
                    .child(self.button(
                        "search-library",
                        w[1],
                        Command::SearchLibrary,
                        false,
                        !l.busy(),
                        cx,
                    )),
            )
            .child(status)
            .when(l.visible.is_empty(), |d| d.child(w[15]))
            .child(
                uniform_list(
                    "library-rows",
                    l.visible.len(),
                    cx.processor(|this, range: std::ops::Range<usize>, _, cx| {
                        let t = Tokens::new(this.adapter.app.settings.theme);
                        range
                            .filter_map(|i| {
                                let l = &this.adapter.app.library;
                                let id = l.visible.get(i)?;
                                let e = l.store.as_ref()?.entries.iter().find(|e| &e.id == id)?;
                                let label = format!(
                                    "{} {} — {}    {}    {}    {}",
                                    if e.favorite { "★" } else { "☆" },
                                    e.white,
                                    e.black,
                                    e.result,
                                    e.date,
                                    e.event
                                );
                                Some(
                                    div()
                                        .id(("archive-row", i))
                                        .h(px(32.))
                                        .px_2()
                                        .overflow_hidden()
                                        .bg(rgb(if l.selected.as_ref() == Some(id) {
                                            t.raised
                                        } else {
                                            t.bg
                                        }))
                                        .child(label)
                                        .on_click(cx.listener(move |this, _, window, cx| {
                                            this.command(Command::Library(A::Select(i)), window, cx)
                                        })),
                                )
                            })
                            .collect::<Vec<_>>()
                    }),
                )
                .flex_1()
                .min_h_0(),
            )
            .into_any_element()
    }
}
