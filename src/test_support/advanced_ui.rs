//! Historical offscreen regression fixture; never linked into the application.
use super::*;
use crate::{
    App,
    advanced_app::{Action as A, EditKind},
    assets::{fill_rect, fill_rect_alpha},
    font::TextRenderer,
    records_ui::{Action, Canvas},
};
fn text(c: &mut Canvas<'_>, x: f32, y: f32, value: &str, width: f32) {
    let mut shown: String = value.chars().take(180).collect();
    let size = 13.0;
    if c.font.text_width(&shown, size) > width {
        while !shown.is_empty() && c.font.text_width(&format!("{shown}…"), size) > width {
            shown.pop();
        }
        shown.push('…');
    }
    c.font
        .draw_text(c.buf, c.size, (x, y), &shown, c.pal.text, size);
}
pub fn draw_panel(
    font: &TextRenderer,
    buf: &mut [u32],
    size: (usize, usize),
    app: &App,
    mouse: Option<(f32, f32)>,
    pressed: bool,
) -> Vec<Action> {
    let Some(r) = &app.records.replay else {
        return vec![];
    };
    let t = words(app.settings.language);
    let x = size.0 as f32 - 292.0;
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
    fill_rect(c.buf, size, x as i32, 0, 276, h as i32, c.pal.panel);
    let n = &r.tree.nodes[r.node];
    text(
        &mut c,
        x + 12.0,
        53.0,
        &format!(
            "{} {} #{} {} {}",
            if r.tree.has_annotations() {
                t[0]
            } else {
                t[22]
            },
            if app.needs_replay_save() { t[11] } else { "" },
            r.node,
            if r.on_mainline() { t[1] } else { t[2] },
            crate::records_ui::label(
                app.settings.language,
                if r.game.record.omitted_annotations {
                    crate::records_ui::Text::MainlineOnly
                } else if r.external {
                    crate::records_ui::Text::ReadOnly
                } else {
                    crate::records_ui::Text::Live
                }
            )
        ),
        252.0,
    );
    text(
        &mut c,
        x + 12.0,
        75.0,
        &format!(
            "{}/{} · {} · {} {}",
            r.path_cursor(),
            r.path_len(),
            r.game.record.result,
            n.san,
            n.nags
                .iter()
                .map(|v| crate::advanced_app::nag_label(*v))
                .collect::<Vec<_>>()
                .join(" ")
        ),
        252.0,
    );
    for (i, (s, a)) in [
        ("|<", Action::First),
        ("<", Action::Previous),
        (">", Action::Next),
        (">|", Action::Last),
    ]
    .into_iter()
    .enumerate()
    {
        c.button((x + 12.0 + i as f32 * 64.0, 86.0, 58.0, 26.0), s, a);
    }
    c.button(
        (x + 12.0, 118.0, 122.0, 26.0),
        if r.playing { t[4] } else { t[3] },
        Action::Advanced(A::Play),
    );
    c.button(
        (x + 140.0, 118.0, 124.0, 26.0),
        &format!("{} {}", t[5], r.speed_label()),
        Action::Advanced(A::Speed),
    );
    c.button(
        (x + 12.0, 150.0, 112.0, 26.0),
        &format!("{} ({})", t[6], r.choices().len()),
        Action::Advanced(A::Choices),
    );
    c.button(
        (x + 130.0, 150.0, 64.0, 26.0),
        t[7],
        Action::Advanced(A::Parent),
    );
    c.button(
        (x + 200.0, 150.0, 64.0, 26.0),
        t[8],
        Action::Advanced(A::Mainline),
    );
    c.button(
        (x + 12.0, 182.0, 122.0, 26.0),
        t[9],
        Action::Advanced(A::Comment),
    );
    c.button(
        (x + 140.0, 182.0, 124.0, 26.0),
        t[10],
        Action::Advanced(A::Nags),
    );
    let offset = app.advanced.note_scroll * 16;
    let excerpt: String = n
        .before
        .iter()
        .chain(&n.after)
        .flat_map(|s| s.chars().chain(std::iter::once('\n')))
        .skip(offset)
        .take(32)
        .collect();
    text(
        &mut c,
        x + 12.0,
        226.0,
        &format!("{} [{}+]", t[23], app.advanced.note_scroll),
        204.0,
    );
    c.button(
        (x + 220.0, 211.0, 20.0, 20.0),
        "↑",
        Action::Advanced(A::NoteUp),
    );
    c.button(
        (x + 244.0, 211.0, 20.0, 20.0),
        "↓",
        Action::Advanced(A::NoteDown),
    );
    let first: String = excerpt.chars().take(16).collect();
    let second: String = excerpt.chars().skip(16).collect();
    text(
        &mut c,
        x + 12.0,
        246.0,
        app.advanced
            .error
            .as_deref()
            .unwrap_or(&first.replace('\n', " ")),
        252.0,
    );
    text(&mut c, x + 12.0, 265.0, &second.replace('\n', " "), 252.0);
    let rows = ((h - 404.0) / 24.0).max(2.0) as usize;
    if app.advanced.choices {
        let choices = r.choices();
        for (row, i) in (app.advanced.choice_scroll..choices.len())
            .take(rows)
            .enumerate()
        {
            let id = choices[i];
            let node = &r.tree.nodes[id];
            c.button(
                (x + 12.0, 274.0 + row as f32 * 24.0, 252.0, 22.0),
                &format!("{} {}: {}", t[2], i + 1, node.san),
                Action::Advanced(A::Choose(i)),
            );
        }
    } else {
        for (row, i) in (r.scroll..r.path_len()).take(rows).enumerate() {
            let id = r.selected_path[i + 1];
            let node = &r.tree.nodes[id];
            let pos = &r.tree.nodes[node.parent.expect("move parent")].position;
            use shakmaty::Position;
            c.button(
                (x + 12.0, 274.0 + row as f32 * 24.0, 252.0, 22.0),
                &format!(
                    "{} {}{} {} {}",
                    if id == r.node { ">" } else { "" },
                    pos.fullmoves(),
                    if pos.turn() == shakmaty::Color::White {
                        "."
                    } else {
                        "..."
                    },
                    node.san,
                    node.nags
                        .iter()
                        .map(|v| crate::advanced_app::nag_label(*v))
                        .collect::<Vec<_>>()
                        .join(" ")
                ),
                Action::Advanced(A::Node(id)),
            );
        }
    }
    c.button(
        (x + 12.0, h - 124.0, 252.0, 32.0),
        crate::records_ui::label(app.settings.language, crate::records_ui::Text::Export),
        Action::ExportPgn,
    );
    c.button(
        (x + 12.0, h - 84.0, 122.0, 32.0),
        crate::records_ui::label(app.settings.language, crate::records_ui::Text::CopyFen),
        Action::CopyFen,
    );
    c.button(
        (x + 140.0, h - 84.0, 124.0, 32.0),
        crate::library_ui::words(app.settings.language)[if app.records.library_id.is_some() {
            22
        } else {
            23
        }],
        Action::Library(if app.records.library_id.is_some() {
            crate::library_app::Action::Save
        } else {
            crate::library_app::Action::Add
        }),
    );
    c.button(
        (x + 12.0, h - 44.0, 252.0, 32.0),
        crate::records_ui::label(app.settings.language, crate::records_ui::Text::Back),
        Action::Back,
    );
    c.actions
}
pub fn draw_modal(
    font: &TextRenderer,
    buf: &mut [u32],
    size: (usize, usize),
    app: &App,
    mouse: Option<(f32, f32)>,
    pressed: bool,
) -> Vec<Action> {
    if !app.advanced_modal() || app.records.message.is_some() {
        return vec![];
    }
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
    fill_rect_alpha(c.buf, size, (0, 0), w as i32, h as i32, 0, 210);
    let bw = (w - 48.0).min(650.0);
    let bh = (h - 48.0).min(350.0);
    let x = (w - bw) / 2.0;
    let y = (h - bh) / 2.0;
    fill_rect(
        c.buf,
        size,
        x as i32,
        y as i32,
        bw as i32,
        bh as i32,
        c.pal.panel,
    );
    if app.advanced.pending.is_some() {
        text(&mut c, x + 16.0, y + 35.0, t[12], bw - 32.0);
        for (i, (s, a)) in [
            (t[13], A::ExportExit),
            (t[14], A::Discard),
            (t[15], A::CancelExit),
        ]
        .into_iter()
        .enumerate()
        {
            c.button(
                (x + 16.0, y + 75.0 + i as f32 * 48.0, bw - 32.0, 36.0),
                s,
                Action::Advanced(a),
            );
        }
    } else if let Some(e) = &app.advanced.editor {
        text(
            &mut c,
            x + 16.0,
            y + 30.0,
            &format!(
                "{} #{} {}",
                if e.kind == EditKind::Nags {
                    t[10]
                } else {
                    t[9]
                },
                e.node,
                match e.kind {
                    EditKind::Before => "<",
                    EditKind::After => ">",
                    EditKind::Nags => "$0..255",
                }
            ),
            bw - 32.0,
        );
        let start = e.text[..e.cursor]
            .char_indices()
            .rev()
            .nth(150)
            .map(|v| v.0)
            .unwrap_or(0);
        let mut shown = e.text[start..].chars().take(330).collect::<String>();
        let caret = e.cursor - start;
        if caret <= shown.len() {
            shown.insert(caret, '|');
        }
        if start > 0 {
            shown.insert(0, '…');
        }
        c.wrapped(x + 16.0, y + 62.0, &shown, bw - 32.0, 6);
        let labels = [
            (t[16], A::Apply),
            (t[15], A::CancelEdit),
            (t[17], A::Clear),
            (t[19], A::Paste),
            (t[18], A::ToggleBefore),
        ];
        let count = if e.kind == EditKind::Nags { 4 } else { 5 };
        let width = (bw - 40.0) / count as f32;
        for (i, (s, a)) in labels.into_iter().take(count).enumerate() {
            c.button(
                (
                    x + 16.0 + i as f32 * (width + 2.0),
                    y + bh - 48.0,
                    width,
                    32.0,
                ),
                s,
                Action::Advanced(a),
            );
        }
    }
    if let Some(error) = &app.advanced.error {
        text(&mut c, x + 16.0, y + bh - 66.0, error, bw - 32.0);
    }
    c.actions
}
