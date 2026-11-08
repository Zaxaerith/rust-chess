//! Bounded white-view advantage chart. Missing/non-exact evaluations stay gaps.
use crate::{
    game::GameResult,
    game_review::{Job, Point},
    review_scoring,
    uci_protocol::{Bound, Score},
};
pub type Rect = (f32, f32, f32, f32);
#[cfg(test)]
pub fn rect(size: (usize, usize)) -> Rect {
    (
        size.0 as f32 - 280.0,
        225.0,
        252.0,
        (size.1 as f32 - 360.0).clamp(90.0, 230.0),
    )
}
pub fn value(p: &Point) -> Option<(f64, bool)> {
    if let Some(t) = p.terminal {
        return Some(match t {
            GameResult::Checkmate { winner } => (
                if winner == shakmaty::Color::White {
                    1.0
                } else {
                    -1.0
                },
                true,
            ),
            _ => (0.0, false),
        });
    }
    let (score, bound) = p.score?;
    if bound != Bound::Exact {
        return None;
    }
    Some((
        review_scoring::advantage(score),
        !matches!(score, Score::Cp(_)),
    ))
}
pub fn point(rect: Rect, total: usize, index: usize, value: f64) -> (f32, f32) {
    (
        rect.0 + index as f32 / total.max(1) as f32 * rect.2,
        rect.1 + rect.3 / 2.0 - value.clamp(-1.0, 1.0) as f32 * (rect.3 / 2.0 - 7.0),
    )
}
pub fn hit(job: &Job, rect: Rect, mouse: (f32, f32)) -> Option<usize> {
    let mut best = None;
    let mut distance = 81.0;
    for (i, p) in job.points[..=job.limit].iter().enumerate() {
        let Some((v, _)) = p.as_ref().and_then(value) else {
            continue;
        };
        let (x, y) = point(rect, job.game.moves.len(), i, v);
        let d = (mouse.0 - x).powi(2) + (mouse.1 - y).powi(2);
        if d < distance {
            distance = d;
            best = Some(i);
        }
    }
    best
}

#[cfg(test)]
#[path = "test_support/review_chart.rs"]
mod pixel_tests;
#[cfg(test)]
pub(crate) use pixel_tests::draw;
