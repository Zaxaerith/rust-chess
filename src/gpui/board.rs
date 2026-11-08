use super::*;

impl Studio {
    pub(super) fn board(&self, side: f32, view: &ViewState, cx: &mut Context<Self>) -> AnyElement {
        let flipped = if view.screen == Screen::PositionWorkspace {
            self.adapter.app.workspace.flipped
        } else {
            self.flipped ^ self.adapter.flipped()
        };
        let p = view.settings.theme.palette();
        let (light, dark) = view.settings.board_style.squares(&p);
        let cell = side / 8.;
        let dragging = self.is_dragging();
        let checked = if view.settings.board.board_highlights
            && view.board_override.is_none()
            && view.pos.is_check()
        {
            view.pos.board().king_of(view.pos.turn())
        } else {
            None
        };
        let mut board = div()
            .relative()
            .size(px(side))
            .flex_none()
            .flex()
            .flex_col();
        for row in 0..8u32 {
            let mut line = div().flex().h(px(cell)).w_full().flex_none();
            for col in 0..8u32 {
                let index = if flipped {
                    7 - col + 8 * row
                } else {
                    col + 8 * (7 - row)
                };
                let sq = Square::new(index);
                let color = if (row + col) % 2 == 0 { light } else { dark };
                let last = view.settings.board.board_highlights
                    && view.last_move.is_some_and(|(a, b)| a == sq || b == sq);
                let mut tile = div()
                    .id(("square", index as usize))
                    .relative()
                    .size(px(cell))
                    .flex_none()
                    .flex()
                    .items_center()
                    .justify_center()
                    .bg(rgb(color))
                    .when(checked == Some(sq), |d| {
                        d.border_3().border_color(rgb(p.check_ring))
                    })
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(color).opacity(0.82)))
                    .when(view.selected == Some(sq), |d| {
                        d.border_3()
                            .border_color(rgb(Tokens::new(view.settings.theme).accent))
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            if command_allowed(
                                &this.adapter,
                                Command::Action(UiAction::PointerDown(sq)),
                            ) && !matches!(
                                this.adapter.app.screen,
                                Screen::Replay | Screen::Opening
                            ) {
                                this.pointer = event.position;
                                this.drag_anchor = Some(event.position);
                                this.adapter.dispatch(UiAction::PointerDown(sq));
                                cx.notify();
                            }
                        }),
                    )
                    .on_mouse_up(
                        MouseButton::Left,
                        cx.listener(move |this, _, _, cx| {
                            if this.adapter.app.screen == Screen::PositionWorkspace
                                && this.drag_anchor.take().is_some()
                            {
                                this.adapter.dispatch(UiAction::PointerUp(Some(sq)));
                                cx.notify();
                            }
                        }),
                    );
                if last {
                    tile = tile.child(div().absolute().inset_0().bg(rgba(0xe7ce5338)));
                }
                let position_board = view
                    .board_override
                    .as_ref()
                    .unwrap_or_else(|| view.pos.board());
                if let Some(piece) = position_board.piece_at(sq) {
                    let moving = view
                        .animations
                        .iter()
                        .any(|a| a.to == sq && a.progress < 1.);
                    let dragging_from = if view.screen == Screen::PositionWorkspace {
                        self.adapter.app.workspace.dragging
                    } else {
                        view.dragging_from
                    };
                    if !(moving || dragging && dragging_from == Some(sq)) {
                        tile = tile.child(
                            img(self.images.piece(view.settings.piece_set, piece))
                                .size(px(cell * 0.91))
                                .object_fit(ObjectFit::Contain),
                        );
                    }
                }
                if view.settings.board.piece_destinations
                    && view.legal_targets.contains(&sq)
                    && view.settings.board.drag_target != crate::preferences::DragTarget::None
                {
                    tile = tile.child(
                        div()
                            .absolute()
                            .size(px(cell * 0.21))
                            .when(
                                view.settings.board.drag_target
                                    == crate::preferences::DragTarget::Circle,
                                |d| d.rounded_full(),
                            )
                            .bg(rgba(0x22222266)),
                    );
                }
                if view.settings.board.coordinates {
                    let ink = if (row + col) % 2 == 0 { dark } else { light };
                    if col == 0 {
                        tile = tile.child(
                            div()
                                .absolute()
                                .left(px(3.))
                                .top(px(1.))
                                .text_size(px(10.))
                                .text_color(rgb(ink))
                                .child(sq.rank().to_string()),
                        );
                    }
                    if row == 7 {
                        tile = tile.child(
                            div()
                                .absolute()
                                .right(px(3.))
                                .bottom(px(1.))
                                .text_size(px(10.))
                                .text_color(rgb(ink))
                                .child(sq.file().to_string()),
                        );
                    }
                }
                line = line.child(tile);
            }
            board = board.child(line);
        }
        if view.analysis.active {
            let fraction = crate::analysis_board::white_fraction(view.analysis.score) as f32;
            board = board.child(
                div()
                    .absolute()
                    .left(px(-12.))
                    .top(px(0.))
                    .w(px(8.))
                    .h(px(side))
                    .bg(rgb(0x222222))
                    .child(
                        div()
                            .absolute()
                            .left_0()
                            .right_0()
                            .bottom_0()
                            .h(px(side * fraction))
                            .bg(rgb(0xe8e5dc)),
                    ),
            );
            board = board.child(
                div()
                    .absolute()
                    .left(px(-20.))
                    .top(px(-18.))
                    .text_size(px(10.))
                    .text_color(rgb(Tokens::new(view.settings.theme).accent))
                    .child(crate::analysis_board::score_label(view.analysis.score)),
            );
        }
        if let Some((from, to)) = view.analysis.arrow.or_else(|| {
            if view.screen == Screen::Game {
                view.suggestion.as_ref().map(|(from, to, _)| (*from, *to))
            } else {
                None
            }
        }) {
            let local = BoardGeometry {
                left: 0.,
                top: 0.,
                side,
                compact: false,
            };
            let (fx, fy) = local.square_center(from, flipped);
            let (tx, ty) = local.square_center(to, flipped);
            for step in 0..=10 {
                let f = step as f32 / 10.;
                let dot = if step == 10 { 12. } else { 7. };
                board = board.child(
                    div()
                        .absolute()
                        .left(px(fx + (tx - fx) * f - dot / 2.))
                        .top(px(fy + (ty - fy) * f - dot / 2.))
                        .size(px(dot))
                        .rounded_full()
                        .bg(rgb(Tokens::new(view.settings.theme).accent).opacity(0.86)),
                );
            }
        }
        // Reuse the App's cached trajectories, including both castling pieces.
        for a in &view.animations {
            let local = BoardGeometry {
                left: -cell / 2.,
                top: -cell / 2.,
                side,
                compact: false,
            };
            let xy = |sq: Square| {
                let (x, y) = local.square_center(sq, flipped);
                (x / cell, y / cell)
            };
            let (fx, fy) = xy(a.from);
            let (tx, ty) = xy(a.to);
            board = board.child(
                div()
                    .absolute()
                    .left(px((fx + (tx - fx) * a.progress) * cell))
                    .top(px((fy + (ty - fy) * a.progress) * cell))
                    .size(px(cell))
                    .flex()
                    .items_center()
                    .justify_center()
                    .child(
                        img(self.images.piece(
                            view.settings.piece_set,
                            Piece {
                                color: a.color,
                                role: a.role,
                            },
                        ))
                        .size(px(cell * 0.91))
                        .object_fit(ObjectFit::Contain),
                    ),
            );
        }
        board.into_any_element()
    }
    pub(super) fn is_dragging(&self) -> bool {
        self.drag_anchor.is_some_and(|a| {
            f32::from(self.pointer.x - a.x).abs() + f32::from(self.pointer.y - a.y).abs() > 5.
        })
    }
}
