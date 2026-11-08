//! Historical offscreen regression fixture; never linked into the application.
use super::*;
use crate::{
    App, Screen,
    assets::{fill_rect, fill_rect_alpha},
    font::TextRenderer,
    theme::Palette,
};
pub(crate) struct Canvas<'a> {
    pub(crate) font: &'a TextRenderer,
    pub(crate) buf: &'a mut [u32],
    pub(crate) size: (usize, usize),
    pub(crate) pal: Palette,
    pub(crate) mouse: Option<(f32, f32)>,
    pub(crate) pressed: bool,
    pub(crate) actions: Vec<Action>,
}
impl Canvas<'_> {
    pub(crate) fn button(&mut self, rect: (f32, f32, f32, f32), text: &str, action: Action) {
        let (x, y, w, h) = rect;
        let hover = self
            .mouse
            .is_some_and(|(mx, my)| mx >= x && mx <= x + w && my >= y && my <= y + h);
        fill_rect(
            self.buf,
            self.size,
            x as i32,
            y as i32,
            w as i32,
            h as i32,
            if hover {
                self.pal.button_hover
            } else {
                self.pal.button
            },
        );
        let size = (14.0 * ((w - 12.0) / self.font.text_width(text, 14.0).max(1.0))).min(14.0);
        self.font.draw_text(
            self.buf,
            self.size,
            (x + 6.0, y + h * 0.67),
            text,
            self.pal.text,
            size,
        );
        if hover && self.pressed {
            self.actions.push(action);
        }
    }
    pub(crate) fn line(&mut self, x: f32, y: f32, text: &str, width: f32, color: u32) {
        let size = 16.0 * (width / self.font.text_width(text, 16.0).max(1.0)).min(1.0);
        self.font
            .draw_text(self.buf, self.size, (x, y), text, color, size);
    }
    pub(crate) fn wrapped(&mut self, x: f32, mut y: f32, text: &str, width: f32, max_lines: usize) {
        let mut line = String::new();
        let mut lines = 0;
        for c in text.chars().take(2048) {
            if c == '\n' || self.font.text_width(&format!("{line}{c}"), 16.0) > width {
                self.font
                    .draw_text(self.buf, self.size, (x, y), &line, self.pal.text, 16.0);
                line.clear();
                y += 23.0;
                lines += 1;
                if lines >= max_lines {
                    return;
                }
            }
            if c != '\n' {
                line.push(c);
            }
        }
        self.font
            .draw_text(self.buf, self.size, (x, y), &line, self.pal.text, 16.0);
    }
}

pub fn draw(
    font: &TextRenderer,
    buf: &mut [u32],
    size: (usize, usize),
    app: &App,
    mouse: Option<(f32, f32)>,
    pressed: bool,
) -> Vec<Action> {
    let mut c = Canvas {
        font,
        buf,
        size,
        pal: app.settings.theme.palette(),
        mouse,
        pressed,
        actions: vec![],
    };
    c.actions.extend(crate::library_ui::draw(
        font, c.buf, size, app, mouse, pressed,
    ));
    c.actions.extend(crate::opening_ui::draw(
        font, c.buf, size, app, mouse, pressed,
    ));
    c.actions.extend(crate::puzzle_ui::draw(
        font, c.buf, size, app, mouse, pressed,
    ));
    c.actions.extend(crate::repertoire_ui::draw(
        font, c.buf, size, app, mouse, pressed,
    ));
    let lang = app.settings.language;
    let w = size.0 as f32;
    let h = size.1 as f32;
    if app.screen == Screen::Replay && app.records.replay.is_some() {
        c.actions.extend(crate::advanced_ui::draw_panel(
            font, c.buf, size, app, mouse, pressed,
        ));
    } else if app.screen == Screen::Game {
        let width = ((w - 320.0) / 4.0).clamp(70.0, 130.0);
        for (i, (text, action)) in [
            (Text::Export, Action::ExportPgn),
            (Text::Replay, Action::Replay),
            (Text::CopyFen, Action::CopyFen),
            (Text::InputFen, Action::InputFen),
        ]
        .into_iter()
        .enumerate()
        {
            c.button(
                (12.0 + i as f32 * (width + 6.0), 4.0, width, 28.0),
                label(lang, text),
                action,
            );
        }
    } else if app.screen == Screen::Menu {
        c.button(
            (36.0, h - 76.0, 180.0, 30.0),
            label(lang, Text::Open),
            Action::OpenPgn,
        );
        c.button(
            (224.0, h - 76.0, 150.0, 30.0),
            label(lang, Text::InputFen),
            Action::InputFen,
        );
        if app.records.resume.is_some() || app.records.has_game {
            c.button(
                (36.0, h - 40.0, 180.0, 30.0),
                label(lang, Text::Resume),
                Action::Resume,
            );
        }
    }
    if app.records.save_error.is_some() {
        c.line(
            12.0,
            h - 12.0,
            label(lang, Text::SaveFailed),
            w - 32.0,
            c.pal.accent,
        );
    }
    let modal = app.records.message.is_some()
        || app.records.fen_input.is_some()
        || app.records.resume_prompt;
    if modal {
        c.actions.clear();
        fill_rect_alpha(c.buf, size, (0, 0), w as i32, h as i32, 0, 200);
        let bw = (w - 48.0).min(650.0);
        let bh = (h - 48.0).min(330.0);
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
        if let Some(message) = &app.records.message {
            c.line(
                x + 20.0,
                y + 32.0,
                label(lang, Text::Notice),
                bw - 40.0,
                c.pal.accent,
            );
            c.wrapped(x + 20.0, y + 64.0, message, bw - 40.0, 8);
            c.button(
                (x + 20.0, y + bh - 48.0, bw - 40.0, 32.0),
                label(lang, Text::Back),
                Action::Dismiss,
            );
        } else if let Some(fen) = &app.records.fen_input {
            c.line(
                x + 20.0,
                y + 32.0,
                label(lang, Text::InputFen),
                bw - 40.0,
                c.pal.accent,
            );
            let mut shown = fen.clone();
            shown.insert(app.records.fen_cursor.min(shown.len()), '|');
            c.wrapped(x + 20.0, y + 70.0, &shown, bw - 40.0, 7);
            let width = (bw - 56.0) / 3.0;
            for (i, (text, action)) in [
                (Text::Paste, Action::PasteFen),
                (Text::Apply, Action::ApplyFen),
                (Text::Cancel, Action::Cancel),
            ]
            .into_iter()
            .enumerate()
            {
                c.button(
                    (
                        x + 16.0 + i as f32 * (width + 8.0),
                        y + bh - 48.0,
                        width,
                        32.0,
                    ),
                    label(lang, text),
                    action,
                );
            }
        } else {
            c.wrapped(x + 20.0, y + 56.0, label(lang, Text::Resume), bw - 40.0, 3);
            let width = bw - 40.0;
            for (i, (text, action)) in [
                (Text::Resume, Action::Resume),
                (Text::New, Action::New),
                (Text::Later, Action::Later),
            ]
            .into_iter()
            .enumerate()
            {
                c.button(
                    (x + 20.0, y + bh - 144.0 + i as f32 * 44.0, width, 36.0),
                    label(lang, text),
                    action,
                );
            }
        }
    }
    c.actions
}
