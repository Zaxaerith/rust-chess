//! Replay context panel. Scoring, chart values and jobs remain in shared modules.
use super::*;
use crate::review_ui::ReviewAction as R;

impl Studio {
    pub(super) fn review_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let app = &self.adapter.app;
        let w = crate::review_ui::words(app.settings.language);
        let t = Tokens::new(app.settings.theme);
        let Some(replay) = &app.records.replay else {
            return div().into_any_element();
        };
        let job = app
            .review
            .job
            .as_ref()
            .filter(|j| j.game_key == replay.identity);
        let state = job
            .map(|j| j.state)
            .unwrap_or(crate::game_review::State::Idle);
        use crate::game_review::State;
        let mut p = div().flex().flex_col().gap_2().min_w_0();
        let mut tools = div().flex().flex_wrap().gap_1();
        for (id, label, a, enabled) in [
            (0, w[1].to_string(), R::Start, !app.review.owns_engine()),
            (1, w[2].into(), R::Pause, state == State::Running),
            (2, w[3].into(), R::Resume, state == State::Paused),
            (3, w[4].into(), R::Cancel, app.review.owns_engine()),
            (
                4,
                format!("{} {}ms", w[5], app.review.options.movetime),
                R::Time,
                !app.review.owns_engine(),
            ),
            (
                5,
                format!("{} {}", w[6], app.review.options.max_plies),
                R::Limit,
                !app.review.owns_engine(),
            ),
        ] {
            tools = tools.child(self.button(
                ("review-tool", id as usize),
                label,
                Command::Analysis(AnalysisAction::Review(a)),
                false,
                enabled,
                cx,
            ));
        }
        let limit = job
            .map(|j| j.limit)
            .unwrap_or(replay.game.moves.len().min(app.review.options.max_plies));
        let state_word = w[match state {
            State::Idle => 8,
            State::Running => 9,
            State::Paused => 10,
            State::Completed => 11,
            State::Cancelled => 12,
            State::Failed => 13,
        }];
        p = p
            .child(tools)
            .child(format!(
                "{} · {} {}/{} · P{}",
                state_word,
                w[14],
                job.map_or(0, |j| j.done()),
                limit + 1,
                job.and_then(|j| j.next()).unwrap_or(limit)
            ))
            .child(format!(
                "P0…P{} / {} · {} {:.1}s",
                limit,
                replay.game.moves.len(),
                w[7],
                (limit + 1) as f64 * app.review.options.movetime as f64 / 1000.
            ))
            .child(div().text_color(rgb(t.muted)).child(w[25]));
        if let Some(e) = app
            .review
            .error
            .as_ref()
            .or_else(|| job.and_then(|j| j.error.as_ref()))
            .or(app.review.cache_error.as_ref())
        {
            p = p.child(div().text_color(rgb(t.accent)).child(e.clone()));
        }
        if !replay.on_mainline() {
            p = p.child(crate::advanced_ui::words(app.settings.language)[20]);
        }
        if let Some(job) = job {
            p = p
                .child(job.engine.clone())
                .child(completed_ranges(&job.points[..=job.limit]));
            if replay.on_mainline() {
                p = p.child(self.review_curve(job, replay.cursor, cx));
                if let Some(m) = replay.cursor.checked_sub(1).and_then(|i| job.moves.get(i)) {
                    p = p
                        .child(format!(
                            "{} P{} {} ({}) · {}",
                            w[16],
                            m.ply,
                            m.san,
                            m.uci,
                            w[crate::review_ui::quality_index(m.quality)]
                        ))
                        .child(format!(
                            "{}: {} · d{}/{}",
                            w[17],
                            m.recommended_san.as_deref().unwrap_or("—"),
                            number(m.depths.0),
                            number(m.depths.1)
                        ))
                        .child(format!(
                            "{} → {} · Δ{} · {}",
                            crate::analysis_board::score_label(m.before),
                            crate::analysis_board::score_label(m.after),
                            m.loss
                                .map(|v| format!("{v:.3}"))
                                .unwrap_or_else(|| "—".into()),
                            evidence(m, &w)
                        ));
                }
            }
            // Every point remains addressable, including terminal or unscored evidence.
            for (i, point) in job.points[..=job.limit].iter().enumerate() {
                let Some(point) = point else {
                    continue;
                };
                p = p
                    .child(self.button(
                        ("review-point", i),
                        format!(
                                "P{} {} · d{}",
                                i,
                                crate::analysis_board::score_label(point.score),
                                point
                                    .depth
                                    .map(|d| d.to_string())
                                    .unwrap_or_else(|| "—".into())
                            ),
                        Command::Analysis(AnalysisAction::Review(R::Jump(i))),
                        false,
                        true,
                        cx,
                    ))
                    .child(div().text_color(rgb(t.muted)).child(format!(
                        "{} · {}ms / {}ms · {}",
                        point.best_san.as_deref().unwrap_or("—"),
                        point.elapsed_ms,
                        number(point.reported_ms),
                        if point.terminal.is_some() { w[11] } else { "" }
                    )));
            }
        }
        p.into_any_element()
    }

    fn review_curve(
        &self,
        job: &crate::game_review::Job,
        cursor: usize,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let samples: Vec<_> = job.points[..=job.limit]
            .iter()
            .map(|p| p.as_ref().and_then(crate::review_chart::value))
            .collect();
        let total = job.game.moves.len();
        let t = Tokens::new(self.adapter.app.settings.theme);
        let bounds = std::rc::Rc::new(std::cell::Cell::new(Bounds::<Pixels>::default()));
        let layout = bounds.clone();
        div()
            .id("review-curve")
            .h(px(138.))
            .w_full()
            .flex_none()
            .child(
                canvas(
                    move |b, _, _| {
                        layout.set(b);
                    },
                    move |b, _, window, _| {
                        let r = (
                            f32::from(b.origin.x) + 5.,
                            f32::from(b.origin.y) + 5.,
                            f32::from(b.size.width) - 10.,
                            f32::from(b.size.height) - 10.,
                        );
                        let draw =
                            |a: (f32, f32), z: (f32, f32), color: u32, window: &mut Window| {
                                let mut path = PathBuilder::stroke(px(1.5));
                                path.move_to(point(px(a.0), px(a.1)));
                                path.line_to(point(px(z.0), px(z.1)));
                                if let Ok(path) = path.build() {
                                    window.paint_path(path, rgb(color));
                                }
                            };
                        draw(
                            (r.0, r.1 + r.3 / 2.),
                            (r.0 + r.2, r.1 + r.3 / 2.),
                            t.muted,
                            window,
                        );
                        let mut prev = None;
                        for (i, sample) in samples.iter().enumerate() {
                            let Some((value, mate)) = sample else {
                                prev = None;
                                continue;
                            };
                            let xy = crate::review_chart::point(r, total, i, *value);
                            if let Some(p) = prev {
                                draw(p, xy, t.accent, window);
                            }
                            let side = if *mate { 6. } else { 4. };
                            window.paint_quad(fill(
                                Bounds::new(
                                    point(px(xy.0 - side / 2.), px(xy.1 - side / 2.)),
                                    size(px(side), px(side)),
                                ),
                                rgb(t.accent),
                            ));
                            prev = Some(xy);
                        }
                        let x = crate::review_chart::point(r, total, cursor, 0.).0;
                        draw((x, r.1), (x, r.1 + r.3), t.text, window);
                    },
                )
                .size_full(),
            )
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseDownEvent, window, cx| {
                    let b = bounds.get();
                    let r = (
                        f32::from(b.origin.x) + 5.,
                        f32::from(b.origin.y) + 5.,
                        f32::from(b.size.width) - 10.,
                        f32::from(b.size.height) - 10.,
                    );
                    if let Some(j) = this.adapter.app.review.job.as_ref()
                        && this
                            .adapter
                            .app
                            .records
                            .replay
                            .as_ref()
                            .is_some_and(|r| r.identity == j.game_key)
                        && let Some(i) = crate::review_chart::hit(
                            j,
                            r,
                            (f32::from(event.position.x), f32::from(event.position.y)),
                        )
                    {
                        this.command(
                            Command::Analysis(AnalysisAction::Review(R::Jump(i))),
                            window,
                            cx,
                        );
                    }
                }),
            )
            .into_any_element()
    }
}

fn number(n: Option<impl std::fmt::Display>) -> String {
    n.map(|n| n.to_string()).unwrap_or_else(|| "—".into())
}
fn evidence(m: &crate::review_scoring::MoveReview, w: &[&str; 29]) -> String {
    use crate::review_scoring::Reason;
    match m.reason {
        Reason::LowDepth => format!("d<10 · {}", w[28]),
        Reason::DepthGap => format!("Δd>6 · {}", w[28]),
        Reason::Mate => format!("Mate · {}", w[23]),
        Reason::NonExact => format!(">= / <= · {}", w[28]),
        _ => if m.reliable { w[25] } else { w[28] }.into(),
    }
}

fn completed_ranges(points: &[Option<crate::game_review::Point>]) -> String {
    let mut out = Vec::new();
    let mut first = None;
    for i in 0..=points.len() {
        if i < points.len() && points[i].is_some() {
            first.get_or_insert(i);
        } else if let Some(start) = first.take() {
            out.push(if start == i - 1 {
                format!("P{start}")
            } else {
                format!("P{start}…P{}", i - 1)
            });
        }
    }
    out.join(" · ")
}
