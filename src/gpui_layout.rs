//! Logical-pixel layout shared by native painting and pointer hit testing.
use shakmaty::Square;

pub(crate) const HEADER: f32 = 44.;
pub(crate) const FOOTER: f32 = 22.;
pub(crate) const MARGIN: f32 = 12.;
pub(crate) const PANEL_GAP: f32 = 16.;
pub(crate) const PANEL_WIDTH: f32 = 264.;
pub(crate) const PANEL_BREAKPOINT: f32 = 960.;
pub(crate) const PLAYER_HEIGHT: f32 = 28.;
pub(crate) const TOOLBAR_HEIGHT: f32 = 36.;
pub(crate) const TOOLBAR_GAP: f32 = 8.;

#[derive(Clone, Copy, Debug)]
pub(crate) struct WorkspaceGeometry {
    pub(crate) board: BoardGeometry,
    pub(crate) panel_left: Option<f32>,
}

impl WorkspaceGeometry {
    pub(crate) fn new(width: f32, height: f32, show_panel: bool) -> Self {
        let show_panel = show_panel && width >= PANEL_BREAKPOINT;
        let panel_space = if show_panel {
            PANEL_WIDTH + PANEL_GAP
        } else {
            0.
        };
        let available_width = (width - MARGIN * 2. - panel_space).max(0.);
        let available_height = (height
            - HEADER
            - FOOTER
            - MARGIN * 2.
            - PLAYER_HEIGHT * 2.
            - TOOLBAR_HEIGHT
            - TOOLBAR_GAP)
            .max(0.);
        // Whole logical pixels per square keep grid edges and hit testing aligned.
        let side = (available_width.min(available_height) / 8.).floor() * 8.;
        let left = (width - side - panel_space) / 2.;
        let top = HEADER + MARGIN + PLAYER_HEIGHT + (available_height - side) / 2.;
        Self {
            board: BoardGeometry {
                left,
                top,
                side,
                compact: !show_panel,
            },
            panel_left: show_panel.then_some(left + side + PANEL_GAP),
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct BoardGeometry {
    pub(crate) left: f32,
    pub(crate) top: f32,
    pub(crate) side: f32,
    pub(crate) compact: bool,
}

impl BoardGeometry {
    #[cfg(test)]
    pub(crate) fn for_viewport(width: f32, height: f32) -> Self {
        Self::for_workspace(width, height, true)
    }

    pub(crate) fn for_workspace(width: f32, height: f32, show_panel: bool) -> Self {
        WorkspaceGeometry::new(width, height, show_panel).board
    }

    pub(crate) fn square_at(&self, x: f32, y: f32, flipped: bool) -> Option<Square> {
        if !x.is_finite() || !y.is_finite() || self.side <= 0. {
            return None;
        }
        let x = x - self.left;
        let y = y - self.top;
        if x < 0. || y < 0. || x >= self.side || y >= self.side {
            return None;
        }
        let file = (x * 8. / self.side).floor() as u32;
        let rank = (y * 8. / self.side).floor() as u32;
        Some(Square::new(if flipped {
            rank * 8 + (7 - file)
        } else {
            (7 - rank) * 8 + file
        }))
    }

    pub(crate) fn square_center(&self, square: Square, flipped: bool) -> (f32, f32) {
        let index = u32::from(square);
        let (file, rank) = if flipped {
            (7 - index % 8, index / 8)
        } else {
            (index % 8, 7 - index / 8)
        };
        let unit = self.side / 8.;
        (
            self.left + (file as f32 + 0.5) * unit,
            self.top + (rank as f32 + 0.5) * unit,
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn board_and_notation_form_one_centered_group_without_dead_space() {
        let layout = WorkspaceGeometry::new(1280., 720., true);
        let board = layout.board;
        let panel_left = layout.panel_left.unwrap();
        assert_eq!(board.side, 528.);
        assert_eq!(panel_left - (board.left + board.side), 16.);
        assert_eq!(board.left, 1280. - panel_left - PANEL_WIDTH);
        let collapsed = WorkspaceGeometry::new(1280., 720., false);
        assert!(collapsed.board.side >= board.side);
        assert_eq!(collapsed.board.left, (1280. - collapsed.board.side) / 2.);
        assert!(collapsed.panel_left.is_none());
    }

    #[test]
    fn players_board_and_toolbar_fit_resizable_windows_and_panel_breakpoint() {
        for width in [640., 800., 959., 960., 1280., 1600., 1920.] {
            for height in [480., 600., 720., 1080.] {
                for show_panel in [false, true] {
                    let layout = WorkspaceGeometry::new(width, height, show_panel);
                    let b = layout.board;
                    assert!(b.side >= 288. && b.side % 8. == 0.);
                    assert!(b.left >= MARGIN && b.left + b.side <= width - MARGIN);
                    assert!(b.top - PLAYER_HEIGHT >= HEADER + MARGIN);
                    assert!(
                        b.top + b.side + PLAYER_HEIGHT + TOOLBAR_GAP + TOOLBAR_HEIGHT
                            <= height - FOOTER - MARGIN
                    );
                    assert_eq!(
                        layout.panel_left.is_some(),
                        show_panel && width >= PANEL_BREAKPOINT
                    );
                    if let Some(left) = layout.panel_left {
                        assert_eq!(left - b.left - b.side, PANEL_GAP);
                        assert!(left + PANEL_WIDTH <= width - MARGIN);
                    }
                }
            }
        }
        assert_eq!(WorkspaceGeometry::new(640., 480., true).board.side, 288.);
    }
}
