//! Historical offscreen regression fixture; never linked into the application.
use super::*;
use crate::{
    App,
    analysis_ui::{Action, Canvas},
    assets::fill_rect,
    font::TextRenderer,
    game_review::State,
    review_chart,
};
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
        mouse,
        pressed,
        palette: app.settings.theme.palette(),
        actions: vec![],
    };
    let t = words(app.settings.language);
    let x = size.0 as f32 - 292.0;
    let h = size.1 as f32;
    c.button(
        (x + 12.0, 4.0, 124.0, 28.0),
        t[0],
        Action::Review(ReviewAction::Open),
    );
    c.button(
        (x + 156.0, 4.0, 120.0, 28.0),
        "UCI",
        Action::Review(ReviewAction::Back),
    );
    fill_rect(
        c.buf,
        size,
        x as i32,
        36,
        276,
        (h - 40.0) as i32,
        c.palette.panel,
    );
    let replay = app
        .records
        .replay
        .as_ref()
        .expect("review tab requires Replay");
    let job = app
        .review
        .job
        .as_ref()
        .filter(|j| j.game_key == replay.identity);
    let state = job.map(|j| j.state).unwrap_or(State::Idle);
    let label = match state {
        State::Idle => 8,
        State::Running => 9,
        State::Paused => 10,
        State::Completed => 11,
        State::Cancelled => 12,
        State::Failed => 13,
    };
    c.text(
        x + 12.0,
        55.0,
        job.map(|j| j.engine.as_str())
            .unwrap_or(&app.analysis.report.name),
        252.0,
    );
    let limit = job
        .map(|j| j.limit)
        .unwrap_or(replay.game.moves.len().min(app.review.options.max_plies));
    let state_text = if limit < replay.game.moves.len() {
        format!("{} — {}", t[label], t[24])
    } else {
        t[label].to_owned()
    };
    c.text(x + 12.0, 76.0, &state_text, 252.0);
    c.text(
        x + 12.0,
        97.0,
        &format!(
            "{}: {}/{}  {}: {}",
            t[14],
            job.map(|j| j.done()).unwrap_or(0),
            limit + 1,
            t[15],
            job.and_then(|j| j.next()).unwrap_or(limit)
        ),
        252.0,
    );
    c.text(
        x + 12.0,
        117.0,
        &format!(
            "{}: {:.1}s  0..{} / {} {}",
            t[7],
            (limit as f64 + 1.0) * f64::from(app.review.options.movetime) / 1000.0,
            limit,
            replay.game.moves.len(),
            if limit < replay.game.moves.len() {
                t[24]
            } else {
                ""
            }
        ),
        252.0,
    );
    c.button(
        (x + 12.0, 125.0, 122.0, 27.0),
        &format!("{} {}ms", t[5], app.review.options.movetime),
        Action::Review(ReviewAction::Time),
    );
    c.button(
        (x + 140.0, 125.0, 124.0, 27.0),
        &format!("{} {}", t[6], app.review.options.max_plies),
        Action::Review(ReviewAction::Limit),
    );
    c.button(
        (x + 12.0, 158.0, 98.0, 27.0),
        t[1],
        Action::Review(ReviewAction::Start),
    );
    c.button(
        (x + 116.0, 158.0, 72.0, 27.0),
        if state == State::Paused { t[3] } else { t[2] },
        Action::Review(if state == State::Paused {
            ReviewAction::Resume
        } else {
            ReviewAction::Pause
        }),
    );
    c.button(
        (x + 194.0, 158.0, 70.0, 27.0),
        t[4],
        Action::Review(ReviewAction::Cancel),
    );
    let error = app
        .review
        .error
        .as_ref()
        .or_else(|| job.and_then(|j| j.error.as_ref()))
        .or(app.review.cache_error.as_ref());
    c.text(
        x + 12.0,
        207.0,
        error.map(|e| e.as_str()).unwrap_or(t[25]),
        252.0,
    );
    if !replay.on_mainline() {
        c.text(
            x + 12.0,
            250.0,
            crate::advanced_ui::words(app.settings.language)[20],
            252.0,
        );
    }
    if let Some(job) = job.filter(|_| replay.on_mainline()) {
        review_chart::draw(c.buf, size, font, job, replay.cursor, &c.palette);
        if pressed
            && let Some(mouse) = mouse
            && let Some(ply) = review_chart::hit(job, review_chart::rect(size), mouse)
        {
            c.actions.push(Action::Review(ReviewAction::Jump(ply)));
        }
        let y = review_chart::rect(size).1 + review_chart::rect(size).3 + 25.0;
        if let Some(m) = replay.cursor.checked_sub(1).and_then(|i| job.moves.get(i)) {
            c.text(
                x + 12.0,
                y,
                &format!(
                    "{} #{} {}: {} ({})",
                    t[16],
                    m.ply,
                    if m.side == shakmaty::Color::White {
                        app.settings.language.text().white
                    } else {
                        app.settings.language.text().black
                    },
                    m.san,
                    m.uci
                ),
                252.0,
            );
            c.text(
                x + 12.0,
                y + 19.0,
                &format!(
                    "{}: {} {}",
                    t[17],
                    m.recommended_san.as_deref().unwrap_or("—"),
                    if m.matched { "=" } else { "" }
                ),
                252.0,
            );
            c.text(
                x + 12.0,
                y + 38.0,
                &format!(
                    "{}  d{}/{}  Δ{}",
                    t[quality_index(m.quality)],
                    m.depths
                        .0
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "—".into()),
                    m.depths
                        .1
                        .map(|v| v.to_string())
                        .unwrap_or_else(|| "—".into()),
                    m.loss
                        .map(|v| format!("{v:.3}"))
                        .unwrap_or_else(|| "—".into())
                ),
                252.0,
            );
            let reason = match m.reason {
                crate::review_scoring::Reason::LowDepth => format!(
                    "{} <10 / ? — {}",
                    crate::analysis_ui::words(app.settings.language)[10],
                    t[28]
                ),
                crate::review_scoring::Reason::DepthGap => format!(
                    "Δ{} >6 — {}",
                    crate::analysis_ui::words(app.settings.language)[10],
                    t[28]
                ),
                crate::review_scoring::Reason::Mate => format!("M — {}", t[23]),
                crate::review_scoring::Reason::NonExact => format!(">= / <= — {}", t[28]),
                _ => if m.reliable { t[25] } else { t[28] }.to_owned(),
            };
            c.text(x + 12.0, y + 57.0, &reason, 252.0);
        }
    }
    for (i, (label, action)) in [
        ("|<", Action::First),
        ("<", Action::Previous),
        (">", Action::Next),
        (">|", Action::Last),
    ]
    .into_iter()
    .enumerate()
    {
        c.button(
            (x + 12.0 + i as f32 * 64.0, h - 36.0, 58.0, 26.0),
            label,
            action,
        );
    }
    c.actions
}
