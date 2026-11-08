//! Historical offscreen regression fixture; never linked into the application.
use super::*;
use crate::{
    App, Screen,
    assets::{fill_rect, fill_rect_alpha},
    font::TextRenderer,
    library::Sort,
    library_app::{Action as A, RESULTS},
    records_ui::{Action, Canvas},
};
fn short(font: &TextRenderer, text: &str, width: f32) -> String {
    let mut out = String::new();
    for c in text.chars().take(1024) {
        if font.text_width(&format!("{out}{c}…"), 16.0) > width {
            out.push('…');
            break;
        }
        out.push(c);
    }
    out
}
pub fn draw(
    font: &TextRenderer,
    buf: &mut [u32],
    size: (usize, usize),
    app: &App,
    mouse: Option<(f32, f32)>,
    pressed: bool,
) -> Vec<Action> {
    let t = words(app.settings.language);
    let w = size.0 as f32;
    let h = size.1 as f32;
    let mut c = Canvas {
        font,
        buf,
        size,
        pal: app.settings.theme.palette(),
        mouse,
        pressed,
        actions: vec![],
    };
    if app.screen == Screen::Menu {
        c.button(
            (390.0, h - 76.0, (w - 414.0).clamp(80.0, 230.0), 30.0),
            t[0],
            Action::Library(A::Enter),
        );
        return c.actions;
    }
    if app.screen != Screen::Library {
        return vec![];
    }
    fill_rect(c.buf, size, 0, 0, size.0 as i32, size.1 as i32, c.pal.bg);
    let s = &app.library;
    c.line(
        16.0,
        30.0,
        &format!("{} ({})", t[0], s.visible.len()),
        (w - 500.0).clamp(150.0, 700.0),
        c.pal.accent,
    );
    let query = if s.query.is_empty() {
        t[1].into()
    } else {
        short(font, &s.query, w - 150.0)
    };
    c.button(
        (16.0, 44.0, w - 126.0, 32.0),
        &format!("{}{}", if s.focus { "> " } else { "" }, query),
        Action::Library(A::Search),
    );
    c.button(
        (w - 102.0, 44.0, 86.0, 32.0),
        t[24],
        Action::Library(A::Clear),
    );
    let col = (w - 56.0) / 4.0;
    for (i, (label, action)) in [
        (
            format!("{} {}", if s.favorites { "★" } else { "☆" }, t[5]),
            A::Favorites,
        ),
        (format!("{} {}", t[6], RESULTS[s.result]), A::Result),
        (
            format!(
                "{}: {}",
                t[7],
                t[match s.sort {
                    Sort::Recent => 8,
                    Sort::Date => 9,
                    Sort::Players => 10,
                    Sort::Favorite => 11,
                }]
            ),
            A::Sort,
        ),
        (t[25].into(), A::Check),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            (16.0 + i as f32 * (col + 8.0), 84.0, col, 30.0),
            &label,
            Action::Library(action),
        );
    }
    let status = if s.busy() {
        format!(
            "{} {} / ≤200",
            t[26],
            s.progress.load(std::sync::atomic::Ordering::Relaxed)
        )
    } else {
        s.notice.clone().unwrap_or_default()
    };
    c.line(
        16.0,
        137.0,
        &short(font, &status, w - 80.0),
        w - 80.0,
        c.pal.text,
    );
    if let Some(e) = &s.error {
        c.line(
            16.0,
            158.0,
            &short(font, e, w - 32.0),
            w - 32.0,
            c.pal.accent,
        );
    }
    let rows = ((h - 300.0) / 54.0).max(1.0) as usize;
    if s.visible.is_empty() {
        c.line(16.0, 196.0, t[15], w - 32.0, c.pal.text);
    }
    if let Some(store) = &s.store {
        for (row, i) in (s.scroll..s.visible.len()).take(rows).enumerate() {
            let Ok(e) = store.entry(&s.visible[i]) else {
                continue;
            };
            let y = 174.0 + row as f32 * 54.0;
            c.button((16.0, y, w - 72.0, 50.0), "", Action::Library(A::Select(i)));
            let line = format!(
                "{} {}{} vs {} · {}",
                if s.selected.as_ref() == Some(&e.id) {
                    ">"
                } else {
                    ""
                },
                if e.favorite { "★ " } else { "" },
                e.white,
                e.black,
                e.result
            );
            c.line(
                24.0,
                y + 20.0,
                &short(font, &line, w - 94.0),
                w - 94.0,
                c.pal.text,
            );
            c.line(
                24.0,
                y + 41.0,
                &short(
                    font,
                    &format!("{} · {} · {} {}", e.date, e.event, e.plies, t[29]),
                    w - 94.0,
                ),
                w - 94.0,
                c.pal.text,
            );
        }
    }
    c.button((w - 48.0, 174.0, 32.0, 28.0), "↑", Action::Library(A::Up));
    c.button((w - 48.0, 210.0, 32.0, 28.0), "↓", Action::Library(A::Down));
    let col = (w - 48.0) / 3.0;
    for (i, (index, a)) in [
        (2, A::Import),
        (3, A::Open),
        (4, A::Favorite),
        (12, A::Export),
        (13, A::Remove),
        (14, A::Back),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            (
                16.0 + (i % 3) as f32 * (col + 8.0),
                h - 92.0 + (i / 3) as f32 * 40.0,
                col,
                32.0,
            ),
            t[index],
            Action::Library(a),
        );
    }
    if s.error.is_some() {
        c.button(
            (w - 70.0, 120.0, 54.0, 38.0),
            "! …",
            Action::Library(A::Details),
        );
    }
    if s.busy() {
        c.actions.clear();
    }
    if s.remove.is_some() {
        c.actions.clear();
        fill_rect_alpha(c.buf, size, (0, 0), size.0 as i32, size.1 as i32, 0, 190);
        let bw = (w - 48.0).min(600.0);
        let x = (w - bw) / 2.0;
        let y = h / 2.0 - 80.0;
        fill_rect(c.buf, size, x as i32, y as i32, bw as i32, 160, c.pal.panel);
        c.wrapped(x + 16.0, y + 35.0, t[16], bw - 32.0, 3);
        c.button(
            (x + 16.0, y + 110.0, (bw - 48.0) / 2.0, 32.0),
            t[17],
            Action::Library(A::ConfirmRemove),
        );
        c.button(
            (x + bw / 2.0 + 8.0, y + 110.0, (bw - 48.0) / 2.0, 32.0),
            t[27],
            Action::Library(A::CancelRemove),
        );
    }
    c.actions
}
