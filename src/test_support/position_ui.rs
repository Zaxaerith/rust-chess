//! Historical offscreen regression fixture; never linked into the application.
use super::*;
use crate::{
    App, Screen,
    assets::{PieceImages, draw_scaled, fill_rect, fill_rect_alpha},
    font::TextRenderer,
    position_workspace::{Action as A, Field, Mode},
};
use shakmaty::Position;
pub(crate) struct Canvas<'a> {
    pub font: &'a TextRenderer,
    pub buf: &'a mut [u32],
    pub size: (usize, usize),
    pub mouse: Option<(f32, f32)>,
    pub pressed: bool,
    pub pal: crate::theme::Palette,
    pub actions: Vec<A>,
}
impl Canvas<'_> {
    fn text(&mut self, x: f32, y: f32, s: &str, width: f32) {
        let mut s: String = s.chars().take(300).collect();
        if self.font.text_width(&s, 14.0) > width {
            while !s.is_empty() && self.font.text_width(&format!("{s}…"), 14.0) > width {
                s.pop();
            }
            s.push('…');
        }
        self.font
            .draw_text(self.buf, self.size, (x, y), &s, self.pal.text, 14.0);
    }
    fn button(&mut self, rect: (f32, f32, f32, f32), s: &str, a: A, selected: bool) {
        let (x, y, w, h) = rect;
        let hover = self
            .mouse
            .is_some_and(|(mx, my)| mx >= x && mx < x + w && my >= y && my < y + h);
        fill_rect(
            self.buf,
            self.size,
            x as i32,
            y as i32,
            w as i32,
            h as i32,
            if selected {
                self.pal.button_active
            } else if hover {
                self.pal.button_hover
            } else {
                self.pal.button
            },
        );
        self.text(x + 5.0, y + h * 0.70, s, w - 10.0);
        if hover && self.pressed {
            self.actions.push(a);
        }
    }
    fn wrap(&mut self, x: f32, y: f32, s: &str, width: f32, rows: usize) {
        for (n, line) in crate::analysis_ui::wrap_pv(self.font, s, width, rows)
            .iter()
            .enumerate()
        {
            self.text(x, y + n as f32 * 17.0, line, width);
        }
    }
}
pub(crate) fn source_rect(screen: Screen, size: (usize, usize)) -> (f32, f32, f32, f32) {
    if screen == Screen::Game {
        // Between the existing FEN button and UCI toggle, above board coordinates.
        (size.0 as f32 - 284.0, 4.0, 142.0, 28.0)
    } else {
        (24.0, 4.0, (size.0 as f32 - 320.0).clamp(200.0, 280.0), 28.0)
    }
}
pub fn draw(
    font: &TextRenderer,
    images: &PieceImages,
    buf: &mut [u32],
    size: (usize, usize),
    app: &App,
    mouse: Option<(f32, f32)>,
    pressed: bool,
) -> Vec<A> {
    let t = words(app.settings.language);
    let (w, h) = (size.0 as f32, size.1 as f32);
    let mut c = Canvas {
        font,
        buf,
        size,
        mouse,
        pressed,
        pal: app.settings.theme.palette(),
        actions: vec![],
    };
    if app.records.message.is_some()
        || app.records.resume_prompt
        || app.records.fen_input.is_some()
        || app.advanced_modal()
    {
        return vec![];
    }
    match app.screen {
        Screen::Menu => {
            c.button((36.0, 62.0, 230.0, 32.0), t[0], A::Enter, false);
            return c.actions;
        }
        Screen::Game | Screen::Replay => {
            c.button(source_rect(app.screen, size), t[38], A::FromCurrent, false);
            return c.actions;
        }
        Screen::PositionWorkspace => {}
        _ => return vec![],
    }
    let s = &app.workspace;
    let x = w - 292.0;
    if !app.analysis.panel || s.mode == Mode::Edit {
        fill_rect(c.buf, size, x as i32, 0, 292, size.1 as i32, c.pal.panel);
        c.text(
            x + 12.0,
            23.0,
            &format!("{}{}", t[0], if s.dirty { " *" } else { "" }),
            264.0,
        );
        for (i, (label, a)) in [(t[1], A::Edit), (t[2], A::Analyze)]
            .into_iter()
            .enumerate()
        {
            c.button(
                (x + 12.0 + i as f32 * 132.0, 32.0, 126.0, 28.0),
                label,
                a,
                (i == 0) == (s.mode == Mode::Edit),
            );
        }
        if s.mode == Mode::Edit {
            c.button(
                (x + 12.0, 68.0, 168.0, 28.0),
                if s.parameters { t[3] } else { t[4] },
                A::Parameters,
                false,
            );
            c.button((x + 186.0, 68.0, 90.0, 28.0), t[9], A::Flip, s.flipped);
            if !s.parameters {
                for i in 0..12 {
                    let (px, py) = (
                        x + 12.0 + (i % 6) as f32 * 44.0,
                        104.0 + (i / 6) as f32 * 44.0,
                    );
                    c.button((px, py, 40.0, 40.0), "", A::Tool(i), s.tool == i);
                    draw_scaled(
                        c.buf,
                        size,
                        images.get(
                            app.settings.piece_set,
                            if i < 6 {
                                shakmaty::Color::White
                            } else {
                                shakmaty::Color::Black
                            },
                            [
                                shakmaty::Role::King,
                                shakmaty::Role::Queen,
                                shakmaty::Role::Rook,
                                shakmaty::Role::Bishop,
                                shakmaty::Role::Knight,
                                shakmaty::Role::Pawn,
                            ][i % 6],
                        ),
                        px + 4.0,
                        py + 4.0,
                        32.0,
                        32.0,
                    );
                }
                for (i, (label, a, active)) in [
                    (t[5], A::Tool(12), s.tool == 12),
                    (t[6], A::Tool(13), s.tool == 13),
                ]
                .into_iter()
                .enumerate()
                {
                    c.button(
                        (x + 12.0 + i as f32 * 132.0, 198.0, 126.0, 28.0),
                        label,
                        a,
                        active,
                    );
                }
                for (i, (label, a)) in [
                    (t[7], A::Empty),
                    (t[8], A::Starting),
                    (t[10], A::UndoEdit),
                    (t[11], A::RedoEdit),
                ]
                .into_iter()
                .enumerate()
                {
                    c.button(
                        (
                            x + 12.0 + (i % 2) as f32 * 132.0,
                            234.0 + (i / 2) as f32 * 34.0,
                            126.0,
                            28.0,
                        ),
                        label,
                        a,
                        false,
                    );
                }
                c.button((x + 12.0, 302.0, 258.0, 28.0), t[12], A::ClearSquare, false);
            } else {
                c.button(
                    (x + 12.0, 104.0, 258.0, 28.0),
                    &format!(
                        "{}: {}",
                        t[13],
                        if s.draft.setup.turn == shakmaty::Color::White {
                            t[14]
                        } else {
                            t[15]
                        }
                    ),
                    A::Turn,
                    false,
                );
                c.text(x + 12.0, 154.0, t[16], 258.0);
                for (i, ch) in ["K", "Q", "k", "q"].iter().enumerate() {
                    c.button(
                        (x + 12.0 + i as f32 * 66.0, 164.0, 60.0, 28.0),
                        ch,
                        A::Castle(i),
                        s.draft
                            .setup
                            .castling_rights
                            .contains(crate::position_editor::RIGHTS[i]),
                    );
                }
                for (i, (field, label, value)) in [
                    (
                        Field::Ep,
                        t[17],
                        s.draft
                            .setup
                            .ep_square
                            .map(|s| s.to_string())
                            .unwrap_or_else(|| "-".into()),
                    ),
                    (Field::Halfmove, t[18], s.draft.setup.halfmoves.to_string()),
                    (Field::Fullmove, t[19], s.draft.setup.fullmoves.to_string()),
                ]
                .into_iter()
                .enumerate()
                {
                    c.button(
                        (x + 12.0, 202.0 + i as f32 * 34.0, 258.0, 28.0),
                        &format!("{label}: {value}"),
                        A::Input(field),
                        false,
                    );
                }
            }
            c.button(
                (x + 12.0, 338.0, 126.0, 28.0),
                t[20],
                A::Input(Field::Fen),
                false,
            );
            c.button((x + 144.0, 338.0, 126.0, 28.0), t[21], A::Validate, false);
        } else {
            for (i, (label, a)) in [
                (t[20], A::Input(Field::Fen)),
                (t[22], A::CopyFen),
                (t[23], A::Export),
                (
                    crate::analysis_ui::words(app.settings.language)[0],
                    A::Engine,
                ),
            ]
            .into_iter()
            .enumerate()
            {
                c.button(
                    (x + 12.0, 76.0 + i as f32 * 34.0, 258.0, 28.0),
                    label,
                    a,
                    false,
                );
            }
            let study = s.study.as_ref().unwrap();
            c.text(
                x + 12.0,
                236.0,
                &format!(
                    "{}/{} · {}",
                    study.cursor,
                    study.moves.len(),
                    if study.position().turn() == shakmaty::Color::White {
                        t[14]
                    } else {
                        t[15]
                    }
                ),
                258.0,
            );
            c.wrap(
                x + 12.0,
                260.0,
                &study.sans[..study.cursor].join(" "),
                258.0,
                3,
            );
            if let Some(result) = study.result() {
                c.wrap(
                    x + 12.0,
                    322.0,
                    &crate::render::workspace_result(app.settings.language, result),
                    258.0,
                    2,
                );
            } else {
                c.text(x + 12.0, 322.0, t[31], 258.0);
            }
        }
        if let Some(error) = &s.error {
            c.wrap(
                x + 12.0,
                386.0,
                &format!(
                    "{}: {error}",
                    crate::records_ui::label(app.settings.language, crate::records_ui::Text::Error)
                ),
                258.0,
                ((h - 438.0) / 17.0).max(1.0) as usize,
            );
        } else if let Some(n) = s.notice {
            c.text(x + 12.0, 386.0, t[n], 258.0);
        } else {
            c.wrap(
                x + 12.0,
                386.0,
                if s.mode == Mode::Edit { t[26] } else { t[31] },
                258.0,
                2,
            );
        }
        c.button((x + 12.0, h - 40.0, 126.0, 28.0), t[24], A::Save, false);
        c.button((x + 144.0, h - 40.0, 126.0, 28.0), t[25], A::Back, false);
    }
    // The board gets 64 px of reserved footer; navigation remains available with
    // the existing UCI sidebar open, including the minimum supported window.
    let width = (w - 324.0).clamp(280.0, 720.0);
    c.text(
        24.0,
        h - 96.0,
        &format!(
            "{}{}",
            if s.mode == Mode::Edit {
                format!("{}: ", t[27])
            } else {
                String::new()
            },
            s.text()
        ),
        width,
    );
    for (i, (label, a)) in [
        ("|<", A::First),
        ("<", A::Previous),
        (">", A::Next),
        (">|", A::Last),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            (24.0 + i as f32 * 40.0, h - 80.0, 34.0, 28.0),
            label,
            a,
            false,
        );
    }
    c.button(
        (188.0, h - 80.0, 112.0, 28.0),
        if s.mode == Mode::Edit { t[2] } else { t[1] },
        if s.mode == Mode::Edit {
            A::Analyze
        } else {
            A::Edit
        },
        false,
    );
    c.button((24.0, h - 44.0, 84.0, 28.0), t[9], A::Flip, s.flipped);
    c.button((114.0, h - 44.0, 84.0, 28.0), t[25], A::Back, false);
    c.button(
        (204.0, h - 44.0, 96.0, 28.0),
        "UCI",
        A::Engine,
        app.analysis.panel,
    );
    if s.modal() {
        c.actions.clear();
        fill_rect_alpha(c.buf, size, (0, 0), size.0 as i32, size.1 as i32, 0, 200);
        let bw = (w - 48.0).min(700.0);
        let bh = (h - 48.0).min(340.0);
        let (mx, my) = ((w - bw) / 2.0, (h - bh) / 2.0);
        fill_rect(
            c.buf,
            size,
            mx as i32,
            my as i32,
            bw as i32,
            bh as i32,
            c.pal.panel,
        );
        if s.pending.is_some() {
            c.text(mx + 16.0, my + 32.0, t[28], bw - 32.0);
            c.wrap(mx + 16.0, my + 64.0, t[29], bw - 32.0, 2);
            if s.input.is_some() {
                c.wrap(mx + 16.0, my + 105.0, t[34], bw - 32.0, 2);
            }
            let b = (bw - 48.0) / 3.0;
            for (i, (label, a)) in [(t[24], A::Save), (t[33], A::Discard), (t[34], A::Keep)]
                .into_iter()
                .enumerate()
            {
                c.button(
                    (mx + 12.0 + i as f32 * (b + 12.0), my + bh - 44.0, b, 30.0),
                    label,
                    a,
                    false,
                );
            }
        } else if let Some(i) = &s.input {
            c.text(
                mx + 16.0,
                my + 32.0,
                t[match i.field {
                    Field::Fen => 20,
                    Field::Ep => 17,
                    Field::Halfmove => 18,
                    Field::Fullmove => 19,
                }],
                bw - 32.0,
            );
            let mut shown = i.text.clone();
            shown.insert(i.cursor, '|');
            c.wrap(mx + 16.0, my + 64.0, &shown, bw - 32.0, 6);
            let b = (bw - 48.0) / 3.0;
            for (n, (label, a)) in [
                (t[35], A::Paste),
                (t[36], A::Apply),
                (t[37], A::CancelInput),
            ]
            .into_iter()
            .enumerate()
            {
                c.button(
                    (mx + 12.0 + n as f32 * (b + 12.0), my + bh - 44.0, b, 30.0),
                    label,
                    a,
                    false,
                );
            }
        }
        if let Some(e) = &s.error {
            c.wrap(
                mx + 16.0,
                my + bh - 94.0,
                &format!(
                    "{}: {e}",
                    crate::records_ui::label(app.settings.language, crate::records_ui::Text::Error)
                ),
                bw - 32.0,
                2,
            );
        }
    }
    c.actions
}
