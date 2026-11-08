use super::*;
use crate::{
    puzzle_app::{Action as P, RANGES, THEMES},
    puzzle_session::{Outcome, State},
};
impl Studio {
    pub(super) fn puzzle_page(
        &self,
        width: f32,
        height: f32,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let app = &self.adapter.app;
        let p = &app.puzzles;
        let w = crate::puzzle_ui::words(app.settings.language);
        let mut panel = div().flex().flex_col().gap_2();
        let mut tools = div().flex().flex_wrap().gap_1();
        for (i, label, a) in [
            (
                0,
                format!(
                    "{}: {}",
                    w[8],
                    if p.theme == 0 { w[24] } else { THEMES[p.theme] }
                ),
                P::Theme,
            ),
            (
                1,
                format!(
                    "{}: {}–{}",
                    w[9], RANGES[p.difficulty].0, RANGES[p.difficulty].1
                ),
                P::Difficulty,
            ),
            (2, format!("{}: {}", w[10], w[24 + p.mode]), P::Mode),
            (3, w[23].into(), P::Themes),
        ] {
            tools = tools.child(self.button(
                ("puzzle-filter", i as usize),
                label,
                Command::Puzzle(a),
                false,
                true,
                cx,
            ));
        }
        panel = panel.child(tools);
        let mut actions = div().flex().flex_wrap().gap_1();
        for (i, label, a) in [
            (0, w[4], P::Hint),
            (1, w[5], P::Reveal),
            (2, w[3], P::Retry),
            (
                3,
                if p.session.as_ref().is_some_and(|s| s.outcome.is_none()) {
                    crate::puzzle_ui::skip_label(app.settings.language)
                } else {
                    w[2]
                },
                P::Next,
            ),
            (4, w[6], P::Previous),
            (5, w[7], P::Forward),
            (
                6,
                if p.busy() { w[12] } else { w[11] },
                if p.busy() { P::Cancel } else { P::Import },
            ),
            (7, w[32], P::Details),
        ] {
            actions = actions.child(self.button(
                ("puzzle-action", i as usize),
                label,
                Command::Puzzle(a),
                false,
                true,
                cx,
            ));
        }
        panel = panel
            .child(actions)
            .child(format!("{} {} / {}", w[27], p.completed, p.bank.len()));
        let mut title = w[0].to_string();
        if let Some(s) = &p.session {
            title = format!(
                "{} · #{} · {}",
                w[0],
                s.puzzle.data.id,
                if s.solver() == Color::White {
                    app.settings.language.text().white
                } else {
                    app.settings.language.text().black
                }
            );
            let status = if let Some(outcome) = s.outcome {
                w[match outcome {
                    Outcome::FirstTry => 14,
                    Outcome::Assisted => 15,
                    Outcome::Revealed => 16,
                    Outcome::Skipped => 17,
                }]
            } else {
                w[if s.state == State::Responding { 19 } else { 18 }]
            };
            panel = panel
                .child(format!(
                    "{} {} · {} {}/{}",
                    w[9],
                    s.puzzle.data.rating,
                    status,
                    s.next,
                    s.puzzle.moves.len()
                ))
                .child(format!(
                    "{} {}s · {} {} · ×{}",
                    w[28],
                    if s.outcome.is_some() {
                        s.elapsed.as_secs()
                    } else {
                        s.started.elapsed().as_secs()
                    },
                    w[33],
                    s.hints,
                    s.errors
                ));
            if p.show_themes {
                panel = panel.child(s.puzzle.data.themes.join(" · "));
            }
            if s.state == State::Answer {
                panel = panel
                    .child(w[34])
                    .child(format!("{} / {}", s.answer_cursor, s.puzzle.moves.len()))
                    .child(s.puzzle.sans.join(" "));
            }
        } else {
            panel = panel.child(w[13]);
        }
        if p.busy() {
            panel = panel.child(format!(
                "{} {}",
                w[31],
                p.work.load(std::sync::atomic::Ordering::Relaxed)
            ));
        }
        if let Some(e) = &p.error {
            panel = panel.child(e.clone());
        }
        if let Some(e) = &p.notice {
            panel = panel.child(e.clone());
        }
        let [attempts, first, assisted, revealed, skipped] = p.totals;
        panel = panel.child(format!(
            "{} {} · {} {} · {} {} · {} {} · {} {}",
            w[29], attempts, w[14], first, w[15], assisted, w[16], revealed, w[17], skipped
        ));
        self.training_workspace(width, height, title, panel.into_any_element(), cx)
    }
}
