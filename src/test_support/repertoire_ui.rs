//! Historical offscreen regression fixture; never linked into the application.
use super::*;
use crate::{
    App, Screen,
    assets::{fill_rect, fill_rect_alpha},
    font::TextRenderer,
    records_ui::{Action, Canvas},
    repertoire_app::{Action as A, Confirm, Page},
};
fn short(font: &TextRenderer, text: &str, width: f32) -> String {
    let mut out = String::new();
    for c in text.chars().take(256) {
        if font.text_width(&format!("{out}{c}…"), 14.0) > width {
            out.push('…');
            return out;
        }
        out.push(c);
    }
    if text.chars().count() > 256 {
        out.push('…');
    }
    out
}
fn button(c: &mut Canvas<'_>, rect: (f32, f32, f32, f32), label: &str, a: A) {
    c.button(rect, label, Action::Repertoire(a));
}
fn line(c: &mut Canvas<'_>, x: f32, y: f32, text: &str, width: f32) {
    c.line(x, y, &short(c.font, text, width), width, c.pal.text);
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
        button(&mut c, (36.0, 24.0, 230.0, 32.0), t[0], A::Enter);
        return c.actions;
    }
    if app.screen == Screen::Opening {
        button(
            &mut c,
            (w - 282.0, h - 78.0, 270.0, 30.0),
            t[41],
            A::FromOpening,
        );
        return c.actions;
    }
    if app.screen == Screen::Library {
        if !app.library.busy() && app.library.remove.is_none() {
            button(
                &mut c,
                ((w - 460.0).max(180.0), 6.0, 214.0, 30.0),
                t[41],
                A::FromLibrary,
            );
        }
        return c.actions;
    }
    if app.screen != Screen::Repertoire {
        return vec![];
    }
    let s = &app.repertoire;
    let x = w - 292.0;
    let dirty = if s.dirty {
        format!(" · * {}", t[35])
    } else {
        String::new()
    };
    if s.page == Page::Home {
        fill_rect(c.buf, size, 0, 0, size.0 as i32, size.1 as i32, c.pal.bg);
        fill_rect(c.buf, size, x as i32, 0, 292, size.1 as i32, c.pal.panel);
        line(
            &mut c,
            16.0,
            28.0,
            &format!("{} ({})", t[0], s.content.repertoires.len()),
            x - 32.0,
        );
        line(&mut c, 16.0, 53.0, &s.stats, x - 32.0);
        let top = if s.pending_route.is_some() {
            112.0
        } else {
            76.0
        };
        if s.pending_route.is_some() {
            line(&mut c, 16.0, 86.0, t[40], x - 32.0);
        }
        let rows = ((h - top - 130.0) / 58.0).max(1.0) as usize;
        if s.content.repertoires.is_empty() {
            line(&mut c, 16.0, top + 24.0, t[9], x - 32.0);
        }
        for (row, i) in (s.scroll..s.content.repertoires.len())
            .take(rows)
            .enumerate()
        {
            let b = &s.content.repertoires[i];
            let y = top + row as f32 * 58.0;
            button(&mut c, (16.0, y, x - 54.0, 52.0), "", A::SelectBook(i));
            let selected = if s.selected.as_ref() == Some(&b.id) {
                "> "
            } else {
                ""
            };
            line(
                &mut c,
                24.0,
                y + 20.0,
                &format!("{selected}{}", b.name),
                x - 74.0,
            );
            let color = if b.side.color() == shakmaty::Color::White {
                app.settings.language.text().white
            } else {
                app.settings.language.text().black
            };
            line(
                &mut c,
                24.0,
                y + 43.0,
                &format!(
                    "{} · {} {} · {}",
                    color,
                    t[8],
                    b.routes.len(),
                    s.book_stats.get(&b.id).map(String::as_str).unwrap_or("")
                ),
                x - 74.0,
            );
        }
        button(&mut c, (x - 34.0, top, 22.0, 28.0), "↑", A::Up);
        button(&mut c, (x - 34.0, top + 36.0, 22.0, 28.0), "↓", A::Down);
        for (i, (label, a)) in [
            (t[1], A::NewWhite),
            (t[2], A::NewBlack),
            (t[3], A::Rename),
            (t[32], A::BookNote),
            (t[4], A::Edit),
            (t[5], A::Train),
            (t[6], A::RemoveBook),
            (t[26], A::Export),
            (t[27], A::Import),
        ]
        .into_iter()
        .enumerate()
        {
            button(
                &mut c,
                (x + 10.0, 16.0 + i as f32 * 35.0, 270.0, 30.0),
                label,
                a,
            );
        }
        button(
            &mut c,
            (x + 10.0, 336.0, 270.0, 30.0),
            &format!("{}: {}", t[21], t[22 + s.mode.min(3)]),
            A::Mode,
        );
        button(
            &mut c,
            (x + 10.0, 374.0, 270.0, 30.0),
            &format!("{}{}", if s.error.is_some() { "! " } else { "" }, t[47]),
            A::Details,
        );
        if s.pending_route.is_some() {
            line(
                &mut c,
                16.0,
                h - 118.0,
                &format!("{}: {} · {}", t[42], s.import_plies, t[54]),
                x - 32.0,
            );
            button(
                &mut c,
                (16.0, h - 102.0, (x - 120.0).max(80.0), 30.0),
                t[41],
                A::AddPending,
            );
            button(
                &mut c,
                (x - 96.0, h - 102.0, 38.0, 30.0),
                "−",
                A::PrefixLess,
            );
            button(
                &mut c,
                (x - 50.0, h - 102.0, 38.0, 30.0),
                "+",
                A::PrefixMore,
            );
        } else if let Some(notice) = &s.notice {
            line(&mut c, 16.0, h - 87.0, notice, x - 32.0);
        }
        button(&mut c, (16.0, h - 40.0, x - 32.0, 30.0), t[7], A::Back);
    } else {
        fill_rect(c.buf, size, x as i32, 0, 292, size.1 as i32, c.pal.panel);
        let name = s.book().map(|b| b.name.as_str()).unwrap_or(t[9]);
        line(&mut c, x + 10.0, 24.0, &format!("{name}{dirty}"), 270.0);
        line(
            &mut c,
            12.0,
            24.0,
            &format!(
                "{}{}",
                if s.error.is_some() { "! " } else { "" },
                if s.eco.is_empty() { t[45] } else { &s.eco }
            ),
            x - 24.0,
        );
        let ply = if s.page == Page::Train {
            s.session
                .as_ref()
                .map(|session| session.path.len())
                .unwrap_or(0)
        } else {
            s.cursor
        };
        line(
            &mut c,
            12.0,
            h - 53.0,
            &format!(
                "{}{} · {}",
                s.notice
                    .as_ref()
                    .map(|v| format!("{v} · "))
                    .unwrap_or_default(),
                ply,
                s.path
            ),
            x - 24.0,
        );
        if s.page == Page::Edit {
            for (i, (label, a)) in [
                (t[11], A::SaveRoute),
                (t[12], A::Branch),
                (t[33], A::RouteName),
                (t[34], A::RouteNote),
                (t[13], A::RemoveRoute),
                (t[32], A::BookNote),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    &mut c,
                    (
                        x + 10.0 + (i % 2) as f32 * 138.0,
                        34.0 + (i / 2) as f32 * 32.0,
                        132.0,
                        28.0,
                    ),
                    label,
                    a,
                );
            }
            line(&mut c, x + 10.0, 146.0, t[8], 245.0);
            if let Some(b) = s.book() {
                let rows = ((h - 300.0) / 42.0).max(1.0) as usize;
                for (row, i) in (s.scroll..b.routes.len()).take(rows).enumerate() {
                    let r = &b.routes[i];
                    let y = 154.0 + row as f32 * 42.0;
                    let label = format!(
                        "{}{} · {}",
                        if s.route.as_ref() == Some(&r.id) {
                            "> "
                        } else {
                            ""
                        },
                        if r.name.is_empty() {
                            format!("{} {}", t[8], i + 1)
                        } else {
                            r.name.clone()
                        },
                        r.moves.len()
                    );
                    button(
                        &mut c,
                        (x + 10.0, y, 244.0, 38.0),
                        &short(font, &label, 230.0),
                        A::SelectRoute(i),
                    );
                }
            }
            button(&mut c, (x + 260.0, 154.0, 20.0, 28.0), "↑", A::Up);
            button(&mut c, (x + 260.0, 190.0, 20.0, 28.0), "↓", A::Down);
            button(
                &mut c,
                (x + 10.0, h - 104.0, 132.0, 28.0),
                &format!("{}{}", if s.error.is_some() { "! " } else { "" }, t[47]),
                A::Details,
            );
            button(&mut c, (x + 148.0, h - 104.0, 132.0, 28.0), t[5], A::Train);
            line(&mut c, x + 10.0, h - 58.0, t[49], 270.0);
            button(&mut c, (x + 10.0, h - 40.0, 270.0, 28.0), t[7], A::Back);
            let col = (x - 40.0) / 3.0;
            for (i, (label, a)) in [(t[14], A::First), (t[15], A::Previous), (t[16], A::Next)]
                .into_iter()
                .enumerate()
            {
                button(
                    &mut c,
                    (12.0 + i as f32 * (col + 8.0), h - 38.0, col, 28.0),
                    label,
                    a,
                );
            }
        } else {
            button(
                &mut c,
                (x + 10.0, 34.0, 270.0, 28.0),
                &format!("{}: {}", t[21], t[22 + s.mode.min(3)]),
                A::Mode,
            );
            for (i, (label, a)) in [
                (t[17], A::Hint),
                (t[18], A::Reveal),
                (t[19], A::Retry),
                (t[20], A::NextItem),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    &mut c,
                    (
                        x + 10.0 + (i % 2) as f32 * 138.0,
                        68.0 + (i / 2) as f32 * 32.0,
                        132.0,
                        28.0,
                    ),
                    label,
                    a,
                );
            }
            line(&mut c, x + 10.0, 153.0, &s.training_status, 270.0);
            c.wrapped(x + 10.0, 181.0, &s.training_detail, 270.0, 5);
            line(&mut c, x + 10.0, 312.0, t[46], 270.0);
            c.wrapped(x + 10.0, 336.0, &s.stats, 270.0, 3);
            button(
                &mut c,
                (x + 10.0, h - 76.0, 270.0, 28.0),
                &format!("{}{}", if s.error.is_some() { "! " } else { "" }, t[47]),
                A::Details,
            );
            button(&mut c, (x + 10.0, h - 40.0, 270.0, 28.0), t[7], A::Back);
        }
    }
    if s.pending_backup.is_some() || s.input.is_some() || s.confirm.is_some() {
        c.actions.clear();
        fill_rect_alpha(c.buf, size, (0, 0), size.0 as i32, size.1 as i32, 0, 190);
        let bw = (w - 48.0).min(650.0);
        let bh = (h - 48.0).min(350.0);
        let mx = (w - bw) / 2.0;
        let my = (h - bh) / 2.0;
        fill_rect(
            c.buf,
            size,
            mx as i32,
            my as i32,
            bw as i32,
            bh as i32,
            c.pal.panel,
        );
        // Exit guards must remain visible even while a text editor is open.
        if let Some(confirm) = s.confirm {
            if confirm == Confirm::Progress {
                c.wrapped(mx + 16.0, my + 36.0, t[75], bw - 32.0, 3);
                for (i, (label, a)) in [
                    (t[73], A::SaveProgress),
                    (t[74], A::DiscardProgress),
                    (t[38], A::KeepEdit),
                ]
                .into_iter()
                .enumerate()
                {
                    button(
                        &mut c,
                        (mx + 16.0, my + 112.0 + i as f32 * 48.0, bw - 32.0, 36.0),
                        label,
                        a,
                    );
                }
            } else if confirm == Confirm::Leave {
                c.wrapped(mx + 16.0, my + 36.0, t[36], bw - 32.0, 3);
                for (i, (label, a)) in [
                    (t[11], A::SaveRoute),
                    (t[37], A::DiscardEdit),
                    (t[38], A::KeepEdit),
                ]
                .into_iter()
                .enumerate()
                {
                    button(
                        &mut c,
                        (mx + 16.0, my + 112.0 + i as f32 * 48.0, bw - 32.0, 36.0),
                        label,
                        a,
                    );
                }
            } else {
                c.wrapped(mx + 16.0, my + 36.0, t[39], bw - 32.0, 3);
                button(
                    &mut c,
                    (mx + 16.0, my + bh - 52.0, (bw - 48.0) / 2.0, 34.0),
                    if confirm == Confirm::Route {
                        t[13]
                    } else {
                        t[6]
                    },
                    A::ConfirmRemove,
                );
                button(
                    &mut c,
                    (mx + bw / 2.0 + 8.0, my + bh - 52.0, (bw - 48.0) / 2.0, 34.0),
                    t[30],
                    A::CancelRemove,
                );
            }
        } else if let Some(input) = &s.input {
            line(&mut c, mx + 16.0, my + 30.0, t[48], bw - 32.0);
            let before = input.text.get(..input.cursor).unwrap_or(&input.text);
            let after = input.text.get(input.cursor..).unwrap_or("");
            let nearby: String = before
                .rsplit('\n')
                .take(3)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\n");
            let left: String = nearby
                .chars()
                .rev()
                .take(120)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect();
            let right: String = after.chars().take(80).collect();
            c.wrapped(
                mx + 16.0,
                my + 64.0,
                &format!("{left}▏{right}"),
                bw - 32.0,
                8,
            );
            button(
                &mut c,
                (mx + 16.0, my + bh - 48.0, (bw - 48.0) / 2.0, 32.0),
                t[31],
                A::ApplyText,
            );
            button(
                &mut c,
                (mx + bw / 2.0 + 8.0, my + bh - 48.0, (bw - 48.0) / 2.0, 32.0),
                t[30],
                A::CancelText,
            );
        } else if let Some(incoming) = &s.pending_backup {
            line(&mut c, mx + 16.0, my + 30.0, t[27], bw - 32.0);
            line(
                &mut c,
                mx + 16.0,
                my + 60.0,
                &format!("{}: {}", t[0], incoming.repertoires.len()),
                bw - 32.0,
            );
            let target = s
                .book()
                .map(|b| {
                    format!(
                        "{} · {}",
                        b.name,
                        if b.side.color() == shakmaty::Color::White {
                            app.settings.language.text().white
                        } else {
                            app.settings.language.text().black
                        }
                    )
                })
                .unwrap_or_else(|| t[40].into());
            line(&mut c, mx + 16.0, my + 90.0, &target, bw - 32.0);
            for (i, (label, a)) in [
                (t[28], A::ImportNew),
                (t[29], A::ImportMerge),
                (t[30], A::CancelImport),
            ]
            .into_iter()
            .enumerate()
            {
                button(
                    &mut c,
                    (mx + 16.0, my + 125.0 + i as f32 * 48.0, bw - 32.0, 36.0),
                    label,
                    a,
                );
            }
        }
        if let Some(error) = &s.error {
            let y = if s.confirm.is_some() {
                my + 94.0
            } else if s.input.is_some() {
                my + bh - 62.0
            } else {
                my + 112.0
            };
            c.line(
                mx + 16.0,
                y,
                &short(font, &format!("! {error}"), bw - 32.0),
                bw - 32.0,
                c.pal.accent,
            );
        }
    }

    c.actions
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        assets::PieceImages,
        render::{Layout, Renderer},
        repertoire::{Collection, Side, validate_route},
        repertoire_train::{Mode, Session},
        uci_tests,
    };
    use std::sync::atomic::{AtomicUsize, Ordering};

    fn app() -> App {
        static N: AtomicUsize = AtomicUsize::new(0);
        let mut a = uci_tests::app();
        let root = std::env::current_dir()
            .unwrap()
            .join("target/v028-qa/ui")
            .join(format!(
                "{}-{}",
                std::process::id(),
                N.fetch_add(1, Ordering::Relaxed)
            ));
        a.records.save_path = Some(root.join("autosave-v1.json"));
        a.repertoire.root = Some(root);
        let mut content = Collection::default();
        let white = content
            .create("Unicode 白方 repertoire", Side::White, 1)
            .unwrap();
        let black = content
            .create("Unicode 黑方 repertoire", Side::Black, 1)
            .unwrap();
        for id in [&white, &black] {
            for last in ["f8c5", "g8f6"] {
                content
                    .add_route(
                        id,
                        ["e2e4", "e7e5", "g1f3", "b8c6", "f1c4", last]
                            .into_iter()
                            .map(str::to_owned)
                            .collect(),
                        "Italian variation",
                        "Unicode 注释",
                        2,
                    )
                    .unwrap();
            }
        }
        a.repertoire.content = content;
        a.repertoire.selected = Some(white);
        a.repertoire.page = Page::Edit;
        a.screen = Screen::Repertoire;
        set_editor(&mut a);
        a
    }
    fn set_editor(a: &mut App) {
        let route = a.repertoire.book().unwrap().routes[0].clone();
        let validated = validate_route(&route).unwrap();
        a.repertoire.route = Some(route.id);
        a.repertoire.positions = validated.positions;
        a.repertoire.moves = validated.moves;
        a.repertoire.cursor = 3;
        a.refresh_repertoire();
    }
    fn click(a: &App, font: &TextRenderer, size: (usize, usize), point: (f32, f32), expected: A) {
        let mut buf = vec![0; size.0 * size.1];
        let actions = draw(font, &mut buf, size, a, Some(point), true);
        assert!(
            actions
                .iter()
                .any(|action| matches!(action,Action::Repertoire(found) if *found==expected)),
            "expected {expected:?}, got {actions:?}"
        );
    }
    #[test]
    fn all_repertoire_labels_have_eleven_language_text() {
        for language in crate::i18n::Language::ALL {
            assert!(super::words(language).iter().all(|s| !s.is_empty()));
        }
    }
    #[test]
    fn home_editor_training_eleven_languages_two_sizes_keep_board_and_coordinates_clear() {
        let mut a = app();
        let images = PieceImages::load();
        let font = TextRenderer::load();
        let renderer = Renderer::new(&images, &font);
        let live = crate::fen::write(&a.pos);
        let clocks = a.clocks;
        for lang in Language::ALL {
            a.settings.language = lang;
            for size in [(640, 480), (1280, 720)] {
                for page in [Page::Home, Page::Edit, Page::Train] {
                    a.repertoire.page = page;
                    if page == Page::Train {
                        let book = a.repertoire.book().unwrap().clone();
                        a.repertoire.session = Some(
                            Session::new(&book, Mode::All, &a.repertoire.progress, 100, 0).unwrap(),
                        );
                    }
                    a.refresh_repertoire();
                    let mut view = a.view_state(None, false, false, false);
                    a.repertoire_view(&mut view);
                    let mut buf = vec![0; size.0 * size.1];
                    assert!(renderer.render(&mut buf, size.0, size.1, &view).is_empty());
                    let baseline = buf.clone();
                    assert!(draw(&font, &mut buf, size, &a, None, false).is_empty());
                    if page == Page::Train {
                        // The hidden editor cursor must not change the displayed training ply.
                        let editor_cursor = a.repertoire.cursor;
                        a.repertoire.cursor = 0;
                        let mut independent_cursor = baseline.clone();
                        draw(&font, &mut independent_cursor, size, &a, None, false);
                        assert_eq!(buf, independent_cursor, "training inherited editor cursor");
                        a.repertoire.cursor = editor_cursor;
                    }
                    if page != Page::Home {
                        let layout = Layout::for_screen(size.0, size.1, Screen::Repertoire, false);
                        for y in layout.board_top as usize
                            ..(layout.board_top + layout.board_size + 24.0) as usize
                        {
                            let start = y * size.0 + layout.board_left as usize;
                            let end = start + layout.board_size as usize;
                            assert_eq!(
                                &buf[start..end],
                                &baseline[start..end],
                                "{lang:?} {size:?} {page:?} y={y}"
                            );
                        }
                    }
                }
                for i in 0..a.repertoire.content.repertoires.len() {
                    a.repertoire.selected = Some(a.repertoire.content.repertoires[i].id.clone());
                    a.repertoire.page = Page::Train;
                    let book = a.repertoire.book().unwrap().clone();
                    a.repertoire.session = Some(
                        Session::new(&book, Mode::All, &a.repertoire.progress, 100, 0).unwrap(),
                    );
                    let mut view = a.view_state(None, false, false, false);
                    a.repertoire_view(&mut view);
                    assert_eq!(view.settings.mode, Some(!book.side.color()));
                    assert!(view.settings.flip_for_black);
                }
            }
        }
        assert_eq!(crate::fen::write(&a.pos), live);
        assert_eq!(a.clocks, clocks);
        assert!(a.analysis.controller.is_none());
    }
    #[test]
    fn main_controls_import_sources_and_pending_prefix_hit_expected_actions() {
        let mut a = app();
        let font = TextRenderer::load();
        for size in [(640, 480), (1280, 720)] {
            let (w, h) = (size.0 as f32, size.1 as f32);
            let x = w - 292.0;
            a.screen = Screen::Menu;
            click(&a, &font, size, (42.0, 30.0), A::Enter);
            a.screen = Screen::Opening;
            click(&a, &font, size, (w - 272.0, h - 70.0), A::FromOpening);
            a.screen = Screen::Library;
            click(
                &a,
                &font,
                size,
                ((w - 460.0).max(180.0) + 6.0, 12.0),
                A::FromLibrary,
            );
            a.screen = Screen::Repertoire;
            a.repertoire.page = Page::Home;
            for (i, expected) in [
                A::NewWhite,
                A::NewBlack,
                A::Rename,
                A::BookNote,
                A::Edit,
                A::Train,
                A::RemoveBook,
                A::Export,
                A::Import,
            ]
            .into_iter()
            .enumerate()
            {
                click(
                    &a,
                    &font,
                    size,
                    (x + 20.0, 20.0 + i as f32 * 35.0),
                    expected,
                );
            }
            click(&a, &font, size, (x + 20.0, 342.0), A::Mode);
            click(&a, &font, size, (x + 20.0, 380.0), A::Details);
            click(&a, &font, size, (20.0, 84.0), A::SelectBook(0));
            click(&a, &font, size, (x - 25.0, 82.0), A::Up);
            click(&a, &font, size, (x - 25.0, 118.0), A::Down);
            click(&a, &font, size, (20.0, h - 34.0), A::Back);
            a.repertoire.pending_route = Some(vec!["e2e4".into()]);
            click(&a, &font, size, (20.0, h - 96.0), A::AddPending);
            click(&a, &font, size, (x - 90.0, h - 96.0), A::PrefixLess);
            click(&a, &font, size, (x - 44.0, h - 96.0), A::PrefixMore);
            a.repertoire.pending_route = None;
            a.repertoire.page = Page::Edit;
            for (i, expected) in [
                A::SaveRoute,
                A::Branch,
                A::RouteName,
                A::RouteNote,
                A::RemoveRoute,
                A::BookNote,
            ]
            .into_iter()
            .enumerate()
            {
                click(
                    &a,
                    &font,
                    size,
                    (
                        x + 20.0 + (i % 2) as f32 * 138.0,
                        40.0 + (i / 2) as f32 * 32.0,
                    ),
                    expected,
                );
            }
            click(&a, &font, size, (x + 20.0, 160.0), A::SelectRoute(0));
            click(&a, &font, size, (x + 266.0, 160.0), A::Up);
            click(&a, &font, size, (x + 266.0, 196.0), A::Down);
            click(&a, &font, size, (x + 20.0, h - 98.0), A::Details);
            click(&a, &font, size, (x + 154.0, h - 98.0), A::Train);
            click(&a, &font, size, (x + 20.0, h - 34.0), A::Back);
            let col = (x - 40.0) / 3.0;
            for (i, expected) in [A::First, A::Previous, A::Next].into_iter().enumerate() {
                click(
                    &a,
                    &font,
                    size,
                    (18.0 + i as f32 * (col + 8.0), h - 32.0),
                    expected,
                );
            }
            a.repertoire.page = Page::Train;
            click(&a, &font, size, (x + 20.0, 40.0), A::Mode);
            for (i, expected) in [A::Hint, A::Reveal, A::Retry, A::NextItem]
                .into_iter()
                .enumerate()
            {
                click(
                    &a,
                    &font,
                    size,
                    (
                        x + 20.0 + (i % 2) as f32 * 138.0,
                        74.0 + (i / 2) as f32 * 32.0,
                    ),
                    expected,
                );
            }
            click(&a, &font, size, (x + 20.0, h - 70.0), A::Details);
            click(&a, &font, size, (x + 20.0, h - 34.0), A::Back);
        }
    }
    #[test]
    fn text_backup_delete_and_unsaved_progress_modals_only_emit_their_own_actions() {
        let mut a = app();
        let font = TextRenderer::load();
        a.handle_repertoire_action(A::Rename);
        assert!(a.repertoire.input.is_some());
        let input = a.repertoire.input.as_mut().unwrap();
        input.text = "中文 keyboard cursor".into();
        input.cursor = 3;
        for size in [(640, 480), (1280, 720)] {
            let (w, h) = (size.0 as f32, size.1 as f32);
            let bw = (w - 48.0).min(650.0);
            let bh = (h - 48.0).min(350.0);
            let (mx, my) = ((w - bw) / 2.0, (h - bh) / 2.0);
            a.repertoire.confirm = None;
            a.repertoire.pending_backup = None;
            click(&a, &font, size, (mx + 20.0, my + bh - 42.0), A::ApplyText);
            click(
                &a,
                &font,
                size,
                (mx + bw / 2.0 + 14.0, my + bh - 42.0),
                A::CancelText,
            );
            // A close guard must take precedence over a still-open text editor.
            for (confirm, expected) in [
                (Confirm::Leave, [A::SaveRoute, A::DiscardEdit, A::KeepEdit]),
                (
                    Confirm::Progress,
                    [A::SaveProgress, A::DiscardProgress, A::KeepEdit],
                ),
            ] {
                a.repertoire.confirm = Some(confirm);
                for (i, action) in expected.into_iter().enumerate() {
                    click(
                        &a,
                        &font,
                        size,
                        (mx + 20.0, my + 118.0 + i as f32 * 48.0),
                        action,
                    );
                }
                let mut buf = vec![0; size.0 * size.1];
                let got = draw(&font, &mut buf, size, &a, Some((w - 272.0, 40.0)), true);
                assert!(
                    got.iter().all(
                        |g| matches!(g,Action::Repertoire(action) if expected.contains(action))
                    )
                );
            }
            for confirm in [Confirm::Book, Confirm::Route] {
                a.repertoire.confirm = Some(confirm);
                click(
                    &a,
                    &font,
                    size,
                    (mx + 20.0, my + bh - 46.0),
                    A::ConfirmRemove,
                );
                click(
                    &a,
                    &font,
                    size,
                    (mx + bw / 2.0 + 14.0, my + bh - 46.0),
                    A::CancelRemove,
                );
            }
            a.repertoire.confirm = None;
        }
        a.repertoire.input = None;
        a.repertoire.pending_backup = Some(a.repertoire.content.clone());
        for size in [(640, 480), (1280, 720)] {
            let (w, h) = (size.0 as f32, size.1 as f32);
            let bw = (w - 48.0).min(650.0);
            let bh = (h - 48.0).min(350.0);
            let (mx, my) = ((w - bw) / 2.0, (h - bh) / 2.0);
            for (i, action) in [A::ImportNew, A::ImportMerge, A::CancelImport]
                .into_iter()
                .enumerate()
            {
                click(
                    &a,
                    &font,
                    size,
                    (mx + 20.0, my + 131.0 + i as f32 * 48.0),
                    action,
                );
            }
            let mut buf = vec![0; size.0 * size.1];
            let actions = draw(&font, &mut buf, size, &a, Some((w - 272.0, 40.0)), true);
            assert!(
                actions.is_empty(),
                "underlying edit controls leaked through backup modal: {actions:?}"
            );
        }
    }
}
