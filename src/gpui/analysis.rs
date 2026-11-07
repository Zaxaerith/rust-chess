//! Shared, read-only projection of the existing controller reports and cached SAN.
use super::*;

// PGN replacement resets business panel flags while the native tab is retained.
// Keep this binding outside Render, and cancel a hidden manual search only.
pub(super) fn sync_replay_panels(app: &mut crate::App, tab: ReplayTab) {
    let review = tab == ReplayTab::Review;
    let visible = review || tab == ReplayTab::Analysis;
    if !visible && app.analysis.panel && !app.review.owns_engine() {
        app.cancel_analysis();
    }
    app.review.panel = review;
    app.analysis.panel = visible;
}

impl Studio {
    pub(super) fn analysis_panel(&self, cx: &mut Context<Self>) -> AnyElement {
        let app = &self.adapter.app;
        let a = &app.analysis;
        let w = crate::analysis_ui::words(app.settings.language);
        let t = Tokens::new(app.settings.theme);
        let owner = app.review.owns_engine();
        let branch = app.screen == Screen::Replay
            && app
                .records
                .replay
                .as_ref()
                .is_some_and(|r| !r.on_mainline());
        let enabled = a.controller.is_some();
        let status = w[match a.report.status {
            crate::uci::Status::Off => 13,
            crate::uci::Status::Starting => 14,
            crate::uci::Status::Ready => 15,
            crate::uci::Status::Searching => 16,
            crate::uci::Status::Complete => 17,
            crate::uci::Status::Stopped => 18,
            crate::uci::Status::Failed => 19,
        }];
        let mut p = div()
            .id("uci-panel")
            .flex()
            .flex_col()
            .gap_2()
            .min_w_0()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(w[0]))
            .child(format!("{} · {}", status, a.report.name))
            .child(
                div()
                    .text_color(rgb(t.muted))
                    .child(a.config.path.display().to_string()),
            );
        let mut tools = div().flex().flex_wrap().gap_1();
        for (id, label, action, can) in [
            (0, w[1], AnalysisAction::Choose, !owner),
            (
                1,
                if enabled { w[3] } else { w[2] },
                if enabled {
                    AnalysisAction::Disable
                } else {
                    AnalysisAction::Enable
                },
                true,
            ),
            (
                2,
                w[4],
                AnalysisAction::Analyze,
                enabled
                    && !owner
                    && !branch
                    && !matches!(
                        a.report.status,
                        crate::uci::Status::Starting | crate::uci::Status::Failed
                    ),
            ),
            (3, w[5], AnalysisAction::Stop, enabled && !owner),
        ] {
            tools = tools.child(self.button(
                ("uci-tool", id as usize),
                label,
                Command::Analysis(action),
                false,
                can,
                cx,
            ));
        }
        p = p.child(tools);
        let mut options = div().flex().flex_wrap().gap_1();
        for (id, label, action) in [
            (
                0,
                format!("{} {} ms", w[6], a.config.movetime),
                AnalysisAction::Time,
            ),
            (
                1,
                format!("{} {}", w[7], a.config.threads),
                AnalysisAction::Threads,
            ),
            (
                2,
                format!("{} {} MB", w[8], a.config.hash),
                AnalysisAction::Hash,
            ),
            (
                3,
                format!("MultiPV {}", a.config.multipv),
                AnalysisAction::MultiPV,
            ),
        ] {
            options = options.child(self.button(
                ("uci-option", id as usize),
                label,
                Command::Analysis(action),
                false,
                !owner,
                cx,
            ));
        }
        p = p.child(options);
        if owner {
            p = p.child(crate::review_ui::words(app.settings.language)[9]);
        }
        if branch {
            p = p.child(crate::advanced_ui::words(app.settings.language)[21]);
        }
        p = p
            .child(format!(
                "{} {} · {} {}",
                w[9],
                crate::analysis_board::score_label(a.report.info.score),
                w[10],
                a.report
                    .info
                    .depth
                    .map(|d| d.to_string())
                    .unwrap_or_else(|| "—".into())
            ))
            .child(format!(
                "{}: {}",
                w[11],
                a.report.best.as_deref().unwrap_or("—")
            ));
        for (i, line) in a.report.lines.iter().enumerate() {
            if let Some(line) = line {
                let san = a.variations[i]
                    .as_ref()
                    .map(|v| v.san.clone())
                    .unwrap_or_default();
                p = p.child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_1()
                        .child(self.button(
                            ("uci-line", i),
                            format!(
                                    "#{} {} · d{}",
                                    i + 1,
                                    crate::analysis_board::score_label(line.score),
                                    line.depth
                                        .map(|v| v.to_string())
                                        .unwrap_or_else(|| "—".into())
                                ),
                            Command::Analysis(AnalysisAction::Select(i)),
                            a.selected_line == i,
                            true,
                            cx,
                        ))
                        .child(div().text_color(rgb(t.muted)).child(san)),
                );
            }
        }
        for warning in &a.report.warnings {
            p = p.child(div().text_color(rgb(t.accent)).child(warning.clone()));
        }
        if let Some(e) = a.error.as_ref().or(a.report.error.as_ref()) {
            p = p.child(div().text_color(rgb(t.accent)).child(e.clone()));
        }
        p.into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::{ReplayTab, sync_replay_panels};
    use crate::native_adapter::NativeAdapter;

    #[test]
    fn replacing_pgn_rebinds_retained_review_and_uci_tabs() {
        let mut a = NativeAdapter::new(true);
        a.app.import_annotated_bytes(b"1. e4 e5 *").unwrap();
        sync_replay_panels(&mut a.app, ReplayTab::Review);
        a.app.import_annotated_bytes(b"1. d4 d5 *").unwrap();
        assert!(!a.app.review.panel);
        sync_replay_panels(&mut a.app, ReplayTab::Review);
        assert!(a.app.review.panel && a.app.analysis.panel);
        sync_replay_panels(&mut a.app, ReplayTab::Analysis);
        assert!(!a.app.review.panel && a.app.analysis.panel);
        sync_replay_panels(&mut a.app, ReplayTab::Notes);
        assert!(!a.app.review.panel && !a.app.analysis.panel);
    }
}
