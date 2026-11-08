//! Historical offscreen regression fixture; never linked into the application.
use super::*;
use crate::{
    App, Screen,
    assets::fill_rect,
    font::TextRenderer,
    puzzle_app::{Action as A, RANGES, THEMES},
    puzzle_session::{Outcome, State},
    records_ui::{Action, Canvas},
};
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
            (390.0, h - 112.0, (w - 414.0).clamp(80.0, 230.0), 30.0),
            t[0],
            Action::Puzzle(A::Enter),
        );
        return c.actions;
    }
    if app.screen != Screen::Puzzle {
        return vec![];
    }
    let p = &app.puzzles;
    let x = w - 292.0;
    fill_rect(c.buf, size, x as i32, 0, 292, size.1 as i32, c.pal.panel);
    c.line(x + 10.0, 24.0, t[0], 270.0, c.pal.text);
    for (i, (label, a)) in [
        (
            format!(
                "{}: {}",
                t[8],
                if THEMES[p.theme].is_empty() {
                    t[24]
                } else {
                    THEMES[p.theme]
                }
            ),
            A::Theme,
        ),
        (
            format!(
                "{}: {}–{}",
                t[9], RANGES[p.difficulty].0, RANGES[p.difficulty].1
            ),
            A::Difficulty,
        ),
        (format!("{}: {}", t[10], t[24 + p.mode]), A::Mode),
        (
            format!("{} {}", if p.show_themes { "✓" } else { "□" }, t[23]),
            A::Themes,
        ),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            (x + 10.0, 34.0 + i as f32 * 32.0, 270.0, 28.0),
            &label,
            Action::Puzzle(a),
        );
    }
    c.line(
        x + 10.0,
        180.0,
        &format!("{} {}", t[27], p.bank.len()),
        270.0,
        c.pal.text,
    );
    if let Some(s) = &p.session {
        c.line(
            x + 10.0,
            202.0,
            &format!("#{} · {} {}", s.puzzle.data.id, t[9], s.puzzle.data.rating),
            270.0,
            c.pal.text,
        );
        let status = if let Some(outcome) = s.outcome {
            t[match outcome {
                Outcome::FirstTry => 14,
                Outcome::Assisted => 15,
                Outcome::Revealed => 16,
                Outcome::Skipped => 17,
            }]
        } else {
            t[if s.state == State::Responding { 19 } else { 18 }]
        };
        c.line(
            x + 10.0,
            224.0,
            &format!(
                "{} {}/{} {}",
                status,
                s.next,
                s.puzzle.moves.len(),
                if s.hints > 0 { t[33] } else { "" }
            ),
            270.0,
            c.pal.text,
        );
        c.line(
            x + 10.0,
            246.0,
            &format!(
                "{} · {}s",
                if s.solver() == shakmaty::Color::White {
                    app.settings.language.text().white
                } else {
                    app.settings.language.text().black
                },
                if s.outcome.is_some() {
                    s.elapsed.as_secs()
                } else {
                    s.started.elapsed().as_secs()
                }
            ),
            270.0,
            c.pal.text,
        );
        if p.show_themes {
            c.line(
                x + 10.0,
                268.0,
                &s.puzzle.data.themes.join(" · "),
                270.0,
                c.pal.text,
            );
        }
        let line = if s.state == State::Answer {
            format!(
                "{} {}/{}: {}",
                t[34],
                s.answer_cursor,
                s.puzzle.moves.len(),
                s.puzzle.sans[s.answer_cursor - 1]
            )
        } else {
            p.notice.clone().unwrap_or_default()
        };
        c.line(12.0, h - 52.0, &line, x - 20.0, c.pal.accent);
    } else {
        c.line(x + 10.0, 224.0, t[13], 270.0, c.pal.text);
    }
    for (i, (label, a)) in [
        (t[4], A::Hint),
        (t[5], A::Reveal),
        (t[3], A::Retry),
        (t[2], A::Next),
        (t[6], A::Previous),
        (t[7], A::Forward),
        (
            if p.busy() { t[12] } else { t[11] },
            if p.busy() { A::Cancel } else { A::Import },
        ),
        (t[32], A::Details),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            (
                x + 10.0 + (i % 2) as f32 * 138.0,
                282.0 + (i / 2) as f32 * 32.0,
                132.0,
                28.0,
            ),
            label,
            Action::Puzzle(a),
        );
    }
    let [attempts, first, assisted, revealed, skipped] = p.totals;
    c.line(
        x + 10.0,
        426.0,
        &format!(
            "{} {} · {} {:.0}%",
            t[29],
            attempts,
            t[14],
            if attempts > 0 {
                100.0 * first as f64 / attempts as f64
            } else {
                0.0
            }
        ),
        270.0,
        c.pal.text,
    );
    c.line(
        x + 10.0,
        447.0,
        &format!(
            "✓{} +{} ×{} →{} · #{} / ✓#{}",
            first,
            assisted,
            revealed,
            skipped,
            p.progress.entries.len(),
            p.completed
        ),
        270.0,
        c.pal.text,
    );
    c.line(
        x + 10.0,
        469.0,
        &format!("{} {}s", t[28], p.started.elapsed().as_secs()),
        270.0,
        c.pal.text,
    );
    if p.busy() {
        c.line(
            12.0,
            24.0,
            &format!(
                "{} {}",
                t[31],
                p.work.load(std::sync::atomic::Ordering::Relaxed)
            ),
            x - 20.0,
            c.pal.text,
        );
    } else if p.error.is_some() {
        c.line(12.0, 24.0, &format!("! {}", t[32]), x - 20.0, c.pal.accent);
    }
    c.button(
        (12.0, h - 38.0, (x - 34.0).max(80.0), 28.0),
        t[1],
        Action::Puzzle(A::Back),
    );
    c.actions
}
