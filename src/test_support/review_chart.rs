//! Historical offscreen regression fixture; never linked into the application.
use super::*;
use crate::{
    assets::fill_rect, font::TextRenderer, game_review::Job, review_scoring, theme::Palette,
};
fn line(buf: &mut [u32], size: (usize, usize), a: (f32, f32), b: (f32, f32), color: u32) {
    let steps = (b.0 - a.0).abs().max((b.1 - a.1).abs()).ceil().max(1.0) as usize;
    for n in 0..=steps {
        let t = n as f32 / steps as f32;
        fill_rect(
            buf,
            size,
            (a.0 + (b.0 - a.0) * t) as i32,
            (a.1 + (b.1 - a.1) * t) as i32,
            1,
            1,
            color,
        );
    }
}
pub fn draw(
    buf: &mut [u32],
    size: (usize, usize),
    font: &TextRenderer,
    job: &Job,
    cursor: usize,
    pal: &Palette,
) {
    let r = rect(size);
    let zero = r.1 + r.3 / 2.0;
    fill_rect(
        buf,
        size,
        r.0 as i32,
        r.1 as i32,
        r.2 as i32 + 1,
        r.3 as i32,
        pal.bg,
    );
    line(buf, size, (r.0, zero), (r.0 + r.2, zero), pal.muted);
    let mut previous = None;
    for (i, p) in job.points[..=job.limit].iter().enumerate() {
        let Some((v, mate)) = p.as_ref().and_then(value) else {
            previous = None;
            continue;
        };
        let xy = point(r, job.game.moves.len(), i, v);
        if let Some(prev) = previous {
            line(buf, size, prev, xy, pal.accent);
        }
        previous = Some(xy);
        fill_rect(
            buf,
            size,
            xy.0 as i32 - 1,
            xy.1 as i32 - 1,
            3,
            3,
            pal.accent,
        );
        if mate {
            font.draw_text(
                buf,
                size,
                (xy.0.min(r.0 + r.2 - 12.0), xy.1 + 4.0),
                "M",
                pal.text,
                11.0,
            );
        }
        if i > 0
            && let Some(mark) = match job.moves[i - 1].quality {
                review_scoring::Quality::Mistake => Some("?"),
                review_scoring::Quality::Blunder => Some("??"),
                _ => None,
            }
        {
            font.draw_text(
                buf,
                size,
                (xy.0.min(r.0 + r.2 - 12.0), xy.1 + 15.0),
                mark,
                pal.check_ring,
                12.0,
            );
        }
    }
    let x = point(r, job.game.moves.len(), cursor, 0.0).0;
    line(buf, size, (x, r.1), (x, r.1 + r.3), pal.text);
    font.draw_text(buf, size, (r.0, r.1 + r.3 + 13.0), "0", pal.muted, 12.0);
    font.draw_text(
        buf,
        size,
        (r.0 + r.2 - 38.0, r.1 + r.3 + 13.0),
        &job.game.moves.len().to_string(),
        pal.muted,
        12.0,
    );
}
