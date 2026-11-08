//! Read-only overlays. Geometry comes from the renderer; no input or game mutation.
use crate::uci_protocol::{Bound, Score};

#[derive(Clone, Copy, Debug, Default)]
pub struct Visual {
    pub active: bool,
    pub score: Option<(Score, Bound)>,
    pub arrow: Option<(shakmaty::Square, shakmaty::Square)>,
}
/// A bounded monotonic visualization, NOT a win probability.
pub fn white_fraction(score: Option<(Score, Bound)>) -> f64 {
    match score.map(|s| s.0) {
        Some(Score::Cp(cp)) => {
            0.5 + f64::from(cp.clamp(-4000, 4000)).atan2(400.0) / std::f64::consts::PI
        }
        Some(Score::Mate(n)) => {
            if n > 0 {
                1.0
            } else {
                0.0
            }
        }
        Some(Score::Mated(side)) => {
            if side == shakmaty::Color::White {
                0.0
            } else {
                1.0
            }
        }
        None => 0.5,
    }
}
pub fn score_label(score: Option<(Score, Bound)>) -> String {
    score
        .map(|(s, b)| {
            format!(
                "{}{}",
                match b {
                    Bound::Exact => "",
                    Bound::Lower => ">=",
                    Bound::Upper => "<=",
                },
                match s {
                    Score::Cp(cp) => format!("{:+.2}", f64::from(cp) / 100.0),
                    Score::Mate(m) => format!("M{m:+}"),
                    Score::Mated(side) =>
                        if side == shakmaty::Color::White {
                            "M-0".into()
                        } else {
                            "M+0".into()
                        },
                }
            )
        })
        .unwrap_or_else(|| "—".into())
}

#[cfg(test)]
#[path = "test_support/analysis_board.rs"]
mod pixel_tests;
#[cfg(test)]
pub(crate) use pixel_tests::draw;
