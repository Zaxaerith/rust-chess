//! Native presentation. Rules, clocks, workers and archives belong to shared App.
use std::{sync::Arc, time::Duration};

use crate::{
    assets::{self, PieceSet},
    gpui_layout::{
        BoardGeometry, FOOTER, HEADER, MARGIN, PANEL_BREAKPOINT, PANEL_WIDTH, PLAYER_HEIGHT,
        TOOLBAR_GAP, TOOLBAR_HEIGHT, WorkspaceGeometry,
    },
    i18n::Language,
    native_adapter::{Decision, Intent, Modal, NativeAdapter},
    theme::{BoardStyle, Theme},
    ui_model::{PreferenceItem, Screen, UiAction, ViewState},
};
use gpui_kit::base::FocusTrapElement;
use gpui_kit::component::{Disableable, IconName};
use gpui_kit::{
    component::button::{Button, ButtonVariants},
    prelude::*,
    *,
};
use shakmaty::{Color, Piece, Position, Role, Square};

const RADIUS: f32 = 4.;
const BUTTON_HEIGHT: f32 = 30.;
const TEXT_SIZE: f32 = 13.;

fn apply_theme(selected: Theme, cx: &mut App) {
    let t = Tokens::new(selected);
    gpui_kit::component::theme::Theme::update(cx, |theme| {
        theme.mode = if matches!(selected, Theme::LightPlus | Theme::QuietLight) {
            gpui_kit::component::theme::ThemeMode::Light
        } else {
            gpui_kit::component::theme::ThemeMode::Dark
        };
        theme.font_family = "Microsoft YaHei UI".into();
        theme.font_size = px(TEXT_SIZE);
        theme.radius = px(RADIUS);
        theme.shadow = false;
        let c = &mut theme.colors;
        c.background = rgb(t.bg).into();
        c.foreground = rgb(t.text).into();
        c.border = rgb(t.border).into();
        c.ring = rgb(t.accent).into();
        c.button = rgb(t.raised).into();
        c.button_foreground = rgb(t.text).into();
        c.button_hover = rgb(t.hover).into();
        c.button_active = rgb(t.surface).into();
        c.primary = rgb(t.accent).into();
        c.primary_hover = rgb(mix_rgb(t.accent, t.text, 0.15)).into();
        c.primary_active = rgb(mix_rgb(t.accent, t.bg, 0.15)).into();
        let linear = |value: u32| {
            let value = value as f32 / 255.;
            if value <= 0.04045 {
                value / 12.92
            } else {
                ((value + 0.055) / 1.055).powf(2.4)
            }
        };
        let luminance = 0.2126 * linear((t.accent >> 16) & 255)
            + 0.7152 * linear((t.accent >> 8) & 255)
            + 0.0722 * linear(t.accent & 255);
        c.primary_foreground = rgb(if luminance > 0.179 {
            0x000000
        } else {
            0xffffff
        })
        .into();
        c.button_primary = c.primary;
        c.button_primary_hover = c.primary_hover;
        c.button_primary_active = c.primary_active;
        c.button_primary_foreground = c.primary_foreground;
        c.secondary = c.button;
        c.secondary_hover = c.button_hover;
        c.secondary_active = c.button_active;
        c.secondary_foreground = c.button_foreground;
        c.button_secondary = c.secondary;
        c.button_secondary_hover = c.secondary_hover;
        c.button_secondary_active = c.secondary_active;
        c.button_secondary_foreground = c.secondary_foreground;
    });
}

struct Tokens {
    bg: u32,
    surface: u32,
    raised: u32,
    hover: u32,
    border: u32,
    text: u32,
    muted: u32,
    accent: u32,
}
impl Tokens {
    fn new(theme: Theme) -> Self {
        let p = theme.palette();
        if theme == Theme::DarkPlus {
            Self {
                bg: 0x202020,
                surface: 0x272727,
                raised: 0x323232,
                hover: 0x3b3b3b,
                border: 0x404040,
                text: 0xe5e4e0,
                muted: 0xa7a6a1,
                accent: 0xd89c54,
            }
        } else {
            Self {
                bg: p.bg,
                surface: p.panel,
                raised: p.button,
                hover: p.button_hover,
                border: p.border,
                text: p.text,
                muted: p.muted,
                accent: p.accent,
            }
        }
    }
}

fn mix_rgb(a: u32, b: u32, weight: f32) -> u32 {
    [16, 8, 0].into_iter().fold(0, |color, shift| {
        let channel =
            ((a >> shift) & 255) as f32 * (1. - weight) + ((b >> shift) & 255) as f32 * weight;
        color | (channel.round() as u32) << shift
    })
}

#[derive(Clone, Copy)]
enum Command {
    Intent(Intent),
    Action(UiAction),
    Continue,
    Resume,
    Later,
    Decide(Decision),
    Flip,
    Panel,
}

fn command_allowed(adapter: &NativeAdapter, command: Command) -> bool {
    if adapter.modal.is_some() {
        return matches!(
            command,
            Command::Resume | Command::Later | Command::Decide(_)
        );
    }
    if adapter.app.promotion.is_some() || adapter.app.pending_move.is_some() {
        return matches!(
            command,
            Command::Action(UiAction::Promote(_) | UiAction::ConfirmMove | UiAction::CancelMove)
        );
    }
    true
}

struct Images {
    pieces: Vec<Arc<Image>>,
    brand: [Arc<Image>; 2],
}
impl Images {
    fn new() -> Self {
        let mut pieces = Vec::with_capacity(60);
        for set in PieceSet::ALL {
            for color in [Color::White, Color::Black] {
                for role in [
                    Role::Pawn,
                    Role::Knight,
                    Role::Bishop,
                    Role::Rook,
                    Role::Queen,
                    Role::King,
                ] {
                    pieces.push(Arc::new(Image::from_bytes(
                        ImageFormat::Png,
                        assets::native_piece_png(set, color, role).to_vec(),
                    )));
                }
            }
        }
        Self {
            pieces,
            brand: assets::native_brand_pngs()
                .map(|b| Arc::new(Image::from_bytes(ImageFormat::Png, b.to_vec()))),
        }
    }
    fn piece(&self, set: PieceSet, piece: Piece) -> Arc<Image> {
        let style = PieceSet::ALL.iter().position(|s| *s == set).unwrap_or(0);
        let color = if piece.color == Color::White { 0 } else { 6 };
        let role = match piece.role {
            Role::Pawn => 0,
            Role::Knight => 1,
            Role::Bishop => 2,
            Role::Rook => 3,
            Role::Queen => 4,
            Role::King => 5,
        };
        self.pieces[style * 12 + color + role].clone()
    }
}

struct Studio {
    adapter: NativeAdapter,
    images: Images,
    focus: FocusHandle,
    dialog_focus: FocusHandle,
    had_dialog: bool,
    _ticker: Task<()>,
    flipped: bool,
    panel: bool,
    pointer: Point<Pixels>,
    drag_anchor: Option<Point<Pixels>>,
    error: Option<String>,
}
impl Studio {
    fn new(poc: bool, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let weak = cx.weak_entity();
        window.on_window_should_close(cx, move |_, cx| {
            weak.update(cx, |this, cx| {
                this.adapter.request(Intent::Close);
                cx.notify();
                this.adapter.close_ready
            })
            .unwrap_or(false)
        });
        let ticker = cx.spawn_in(window, async move |this, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(16))
                    .await;
                if this
                    .update_in(cx, |this, window, cx| {
                        this.adapter.tick();
                        if this.adapter.close_ready {
                            window.remove_window();
                        } else if this.adapter.app.screen == Screen::Game {
                            cx.notify();
                        }
                    })
                    .is_err()
                {
                    break;
                }
            }
        });
        let focus = cx.focus_handle();
        let dialog_focus = cx.focus_handle();
        focus.focus(window, cx);
        let adapter = NativeAdapter::new(poc);
        apply_theme(adapter.app.settings.theme, cx);
        Self {
            adapter,
            images: Images::new(),
            focus,
            dialog_focus,
            had_dialog: false,
            _ticker: ticker,
            flipped: false,
            panel: true,
            pointer: Point::default(),
            drag_anchor: None,
            error: None,
        }
    }
    fn command(&mut self, command: Command, cx: &mut Context<Self>) {
        if !command_allowed(&self.adapter, command) {
            return;
        }
        self.drag_anchor = None;
        match command {
            Command::Intent(i) => self.adapter.request(i),
            Command::Action(a) => self.adapter.dispatch(a),
            Command::Continue => self.adapter.continue_game(),
            Command::Resume => {
                if let Err(e) = self.adapter.resume_saved() {
                    self.error = Some(e);
                }
            }
            Command::Later => self.adapter.later_resume(),
            Command::Decide(d) => self.adapter.resolve(d),
            Command::Flip => self.flipped = !self.flipped,
            Command::Panel => self.panel = !self.panel,
        }
        apply_theme(self.adapter.app.settings.theme, cx);
        cx.notify();
    }
    fn button(
        &self,
        id: impl Into<ElementId>,
        label: impl Into<SharedString>,
        command: Command,
        primary: bool,
        enabled: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let b = Button::new(id)
            .label(label)
            .rounded(px(RADIUS))
            .h(px(BUTTON_HEIGHT))
            .disabled(!enabled)
            .on_click(cx.listener(move |this, _, _, cx| this.command(command, cx)));
        if primary { b.primary() } else { b.secondary() }
    }
    fn brand(&self, side: f32) -> Div {
        div()
            .relative()
            .size(px(side))
            .flex_none()
            .child(
                img(self.images.brand[0].clone())
                    .absolute()
                    .inset_0()
                    .size_full()
                    .object_fit(ObjectFit::Contain)
                    .opacity(0.55),
            )
            .child(
                img(self.images.brand[1].clone())
                    .absolute()
                    .left(px(side * 0.15))
                    .top(px(side * 0.15))
                    .size(px(side * 0.7))
                    .object_fit(ObjectFit::Contain),
            )
    }
    fn tool_button(
        &self,
        id: &'static str,
        label: &'static str,
        icon: IconName,
        command: Command,
        icon_only: bool,
        cx: &mut Context<Self>,
    ) -> Button {
        let button = Button::new(id)
            .icon(icon)
            .tooltip(label)
            .accessibility_label(label)
            .rounded(px(RADIUS))
            .h(px(BUTTON_HEIGHT))
            .ghost()
            .on_click(cx.listener(move |this, _, _, cx| this.command(command, cx)));
        if icon_only {
            button.w(px(BUTTON_HEIGHT))
        } else {
            button.label(label)
        }
    }

    fn home(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = self.adapter.app.settings;
        let tr = s.language.text();
        let t = Tokens::new(s.theme);
        let has_game =
            self.adapter.app.records.has_game || self.adapter.app.records.resume.is_some();
        let mode = match s.mode {
            Some(Color::Black) => tr.play_white,
            Some(Color::White) => tr.play_black,
            None => tr.two_players,
        };
        let mut actions = div().flex().flex_wrap().gap_2();
        if has_game {
            actions = actions.child(
                self.button(
                    "continue",
                    crate::records_ui::label(s.language, crate::records_ui::Text::Resume),
                    Command::Continue,
                    true,
                    true,
                    cx,
                )
                .min_w(px(136.))
                .h(px(36.)),
            );
        }
        actions = actions.child(
            self.button(
                "start",
                if has_game { tr.new_game } else { tr.start_game },
                Command::Intent(Intent::Start),
                !has_game,
                true,
                cx,
            )
            .min_w(px(136.))
            .h(px(36.)),
        );
        div()
            .id("home-scroll")
            .size_full()
            .overflow_y_scroll()
            .p_6()
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .child(
                div()
                    .w(px(500.))
                    .max_w_full()
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap_4()
                            .child(self.brand(72.))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .child(
                                        div()
                                            .text_size(px(30.))
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .child("Rust Chess"),
                                    )
                                    .child(div().mt_1().text_color(rgb(t.muted)).child(mode)),
                            ),
                    )
                    .child(div().mt_6().child(actions)),
            )
            .into_any_element()
    }
    fn board(&self, side: f32, view: &ViewState, cx: &mut Context<Self>) -> AnyElement {
        let flipped = self.flipped ^ self.adapter.flipped();
        let p = view.settings.theme.palette();
        let (light, dark) = view.settings.board_style.squares(&p);
        let cell = side / 8.;
        let dragging = self.is_dragging();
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
                    .cursor_pointer()
                    .hover(|d| d.bg(rgb(color).opacity(0.82)))
                    .when(view.selected == Some(sq), |d| {
                        d.border_3()
                            .border_color(rgb(Tokens::new(view.settings.theme).accent))
                    })
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, event: &MouseDownEvent, _, cx| {
                            if this.adapter.modal.is_none() {
                                this.pointer = event.position;
                                this.drag_anchor = Some(event.position);
                                this.adapter.dispatch(UiAction::PointerDown(sq));
                                cx.notify();
                            }
                        }),
                    );
                if last {
                    tile = tile.child(div().absolute().inset_0().bg(rgba(0xe7ce5338)));
                }
                if let Some(piece) = view.pos.board().piece_at(sq) {
                    let moving = view
                        .animations
                        .iter()
                        .any(|a| a.to == sq && a.progress < 1.);
                    if !(moving || dragging && view.dragging_from == Some(sq)) {
                        tile = tile.child(
                            img(self.images.piece(view.settings.piece_set, piece))
                                .size(px(cell * 0.91))
                                .object_fit(ObjectFit::Contain),
                        );
                    }
                }
                if view.settings.board.piece_destinations && view.legal_targets.contains(&sq) {
                    tile = tile.child(
                        div()
                            .absolute()
                            .size(px(cell * 0.21))
                            .rounded_full()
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
    fn is_dragging(&self) -> bool {
        self.drag_anchor.is_some_and(|a| {
            f32::from(self.pointer.x - a.x).abs() + f32::from(self.pointer.y - a.y).abs() > 5.
        })
    }
    fn player(&self, color: Color, view: &ViewState, side: f32) -> Div {
        let t = Tokens::new(view.settings.theme);
        let tr = view.settings.language.text();
        let active = view.result.is_none() && view.pos.turn() == color;
        let remaining = if color == Color::White {
            view.white_clock
        } else {
            view.black_clock
        };
        let clock = if view.settings.board.chess_clock_enabled {
            format!(
                "{:02}:{:02}",
                remaining.as_secs() / 60,
                remaining.as_secs() % 60
            )
        } else {
            "—".into()
        };
        let side_name = if color == Color::White {
            tr.white
        } else {
            tr.black
        };
        let name = self
            .adapter
            .app
            .records
            .metadata
            .tags
            .get(if color == Color::White {
                "White"
            } else {
                "Black"
            })
            .filter(|name| !name.is_empty() && name.as_str() != "?")
            .map(|name| format!("{side_name} · {name}"))
            .unwrap_or_else(|| side_name.into());
        div()
            .w(px(side))
            .h(px(PLAYER_HEIGHT))
            .flex_none()
            .flex()
            .items_center()
            .gap_2()
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .overflow_hidden()
                    .whitespace_nowrap()
                    .text_color(rgb(if active { t.text } else { t.muted }))
                    .child(name),
            )
            .child(
                div()
                    .flex_none()
                    .h(px(24.))
                    .px_2()
                    .rounded(px(2.))
                    .flex()
                    .items_center()
                    .bg(rgb(if active { t.raised } else { t.bg }))
                    .font_family("Consolas")
                    .text_size(px(20.))
                    .line_height(relative(1.))
                    .child(clock),
            )
    }

    fn game(&self, width: f32, height: f32, cx: &mut Context<Self>) -> AnyElement {
        let view = self.adapter.view();
        let t = Tokens::new(view.settings.theme);
        let tr = view.settings.language.text();
        let layout = WorkspaceGeometry::new(width, height, self.panel);
        let geometry = layout.board;
        let side = geometry.side;
        let top = if self.flipped ^ self.adapter.flipped() {
            Color::White
        } else {
            Color::Black
        };
        let icons_only = side < 400.;
        let mut toolbar = div()
            .w_full()
            .h(px(TOOLBAR_HEIGHT))
            .mt(px(TOOLBAR_GAP))
            .flex()
            .items_center()
            .gap_1()
            .child(
                self.tool_button(
                    "undo",
                    tr.undo,
                    IconName::Undo2,
                    Command::Action(UiAction::Undo),
                    icons_only,
                    cx,
                )
                .disabled(
                    view.history_sans.is_empty()
                        || view.settings.board.takebacks == crate::preferences::AccessPolicy::Never,
                ),
            )
            .child(self.tool_button(
                "flip",
                crate::position_ui::words(view.settings.language)[9],
                IconName::RotateCw,
                Command::Flip,
                icons_only,
                cx,
            ))
            .child(div().flex_1());
        if width >= PANEL_BREAKPOINT {
            toolbar = toolbar.child(
                self.tool_button(
                    "panel-toggle",
                    tr.moves,
                    IconName::PanelRight,
                    Command::Panel,
                    true,
                    cx,
                )
                .when(self.panel, |button| button.secondary()),
            );
        }
        toolbar = toolbar.child(
            self.button(
                "new",
                tr.new_game,
                Command::Intent(Intent::New),
                false,
                true,
                cx,
            )
            .ghost(),
        );
        let center = div()
            .absolute()
            .left(px(geometry.left))
            .top(px(geometry.top - HEADER - PLAYER_HEIGHT))
            .w(px(side))
            .flex()
            .flex_col()
            .child(self.player(top, &view, side))
            .child(self.board(side, &view, cx))
            .child(self.player(!top, &view, side))
            .child(toolbar);
        let mut content = div().size_full().relative().child(center);
        if let Some(left) = layout.panel_left {
            let mut moves = div()
                .id("moves")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .flex()
                .flex_col();
            for (i, pair) in view.history_sans.chunks(2).enumerate() {
                let cell = |text: String, last: bool| {
                    div()
                        .flex_1()
                        .min_w_0()
                        .h(px(26.))
                        .px_2()
                        .flex()
                        .items_center()
                        .when(last, |d| d.bg(rgb(t.raised)).text_color(rgb(t.accent)))
                        .child(text)
                };
                moves = moves.child(
                    div()
                        .h(px(26.))
                        .flex_none()
                        .flex()
                        .items_center()
                        .child(
                            div()
                                .w(px(28.))
                                .flex_none()
                                .text_color(rgb(t.muted))
                                .child(format!("{}.", i + 1)),
                        )
                        .child(cell(pair[0].clone(), i * 2 + 1 == view.history_sans.len()))
                        .child(cell(
                            pair.get(1).cloned().unwrap_or_default(),
                            i * 2 + 2 == view.history_sans.len(),
                        )),
                );
            }
            if view.history_sans.is_empty() {
                moves = moves.child(
                    div()
                        .pt_2()
                        .text_color(rgb(t.muted))
                        .child(session_words(view.settings.language).0),
                );
            }
            content = content.child(
                div()
                    .absolute()
                    .left(px(left))
                    .top(px(geometry.top - HEADER - PLAYER_HEIGHT))
                    .w(px(PANEL_WIDTH))
                    .h(px(side + PLAYER_HEIGHT * 2.))
                    .flex()
                    .flex_col()
                    .min_h_0()
                    .child(
                        div()
                            .h(px(PLAYER_HEIGHT))
                            .flex_none()
                            .flex()
                            .items_center()
                            .font_weight(FontWeight::SEMIBOLD)
                            .child(tr.moves),
                    )
                    .child(
                        div()
                            .text_color(rgb(t.muted))
                            .pb_3()
                            .child(crate::ui_model::status_text(&view)),
                    )
                    .child(
                        div()
                            .h(px(26.))
                            .flex_none()
                            .flex()
                            .items_center()
                            .border_b_1()
                            .border_color(rgb(t.border))
                            .text_size(px(11.))
                            .text_color(rgb(t.muted))
                            .child(div().w(px(28.)).child("#"))
                            .child(div().flex_1().px_2().child(tr.white))
                            .child(div().flex_1().px_2().child(tr.black)),
                    )
                    .child(moves),
            );
        }
        content.into_any_element()
    }

    fn settings(&self, cx: &mut Context<Self>) -> AnyElement {
        let s = self.adapter.app.settings;
        let tr = s.language.text();
        let t = Tokens::new(s.theme);
        let section = |name: &'static str, choices: Vec<AnyElement>| {
            div()
                .py_2()
                .child(div().mb_2().text_color(rgb(t.muted)).child(name))
                .child(div().flex().flex_wrap().gap_2().children(choices))
        };
        let mut form = div()
            .w_full()
            .max_w(px(880.))
            .flex()
            .flex_col()
            .gap_2()
            .child(div().mb_3().text_size(px(24.)).child(tr.settings));
        form = form.child(section(
            tr.mode,
            [
                (tr.two_players, None),
                (tr.play_white, Some(Color::Black)),
                (tr.play_black, Some(Color::White)),
            ]
            .into_iter()
            .enumerate()
            .map(|(i, (name, mode))| {
                self.button(
                    ("mode", i),
                    name,
                    Command::Action(UiAction::Mode(mode)),
                    s.mode == mode,
                    true,
                    cx,
                )
                .outline()
                .into_any_element()
            })
            .collect(),
        ));
        form = form.child(section(
            tr.difficulty,
            [tr.beginner, tr.easy, tr.medium, tr.hard, tr.master]
                .into_iter()
                .enumerate()
                .map(|(i, name)| {
                    self.button(
                        ("depth", i),
                        name,
                        Command::Action(UiAction::SetDifficulty(i as u32 + 1)),
                        s.ai_depth == i as u32 + 1,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        form = form.child(section(
            tr.theme,
            Theme::ALL
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("theme", i),
                        v.label(),
                        Command::Action(UiAction::SetTheme(v)),
                        s.theme == v,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        form = form.child(section(
            tr.board_skin,
            BoardStyle::ALL
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("board", i),
                        v.label(),
                        Command::Action(UiAction::SetPreference(PreferenceItem::BoardStyle, i)),
                        s.board_style == v,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        form = form.child(section(
            tr.piece_skin,
            PieceSet::ALL
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("pieces", i),
                        v.label(),
                        Command::Action(UiAction::SetPreference(PreferenceItem::PieceSet, i)),
                        s.piece_set == v,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        form = form.child(section(
            tr.language,
            Language::ALL
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("language", i),
                        v.native_name(),
                        Command::Action(UiAction::SetLanguage(v)),
                        s.language == v,
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        let labels = if is_chinese(s.language) {
            ["棋钟", "坐标", "合法落点", "走棋动画", "走棋确认", "预走棋"]
        } else {
            [
                "Chess clock",
                "Coordinates",
                "Legal targets",
                "Move animation",
                "Confirm move",
                "Premoves",
            ]
        };
        let values = [
            s.board.chess_clock_enabled,
            s.board.coordinates,
            s.board.piece_destinations,
            s.board.piece_animation,
            s.board.move_confirmation,
            s.board.premoves,
        ];
        let items = [
            PreferenceItem::ChessClockEnabled,
            PreferenceItem::Coordinates,
            PreferenceItem::PieceDestinations,
            PreferenceItem::PieceAnimation,
            PreferenceItem::MoveConfirmation,
            PreferenceItem::Premoves,
        ];
        form = form.child(section(
            if is_chinese(s.language) {
                "对局与显示"
            } else {
                "Game & display"
            },
            items
                .into_iter()
                .enumerate()
                .map(|(i, v)| {
                    self.button(
                        ("preference", i),
                        format!("{} · {}", labels[i], if values[i] { "✓" } else { "—" }),
                        Command::Action(UiAction::SetPreference(v, usize::from(!values[i]))),
                        values[i],
                        true,
                        cx,
                    )
                    .outline()
                    .into_any_element()
                })
                .collect(),
        ));
        div()
            .id("settings-scroll")
            .size_full()
            .overflow_y_scroll()
            .p_6()
            .flex()
            .flex_col()
            .items_center()
            .child(form)
            .into_any_element()
    }
    fn dialog(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let s = self.adapter.app.settings;
        let tr = s.language.text();
        let t = Tokens::new(s.theme);
        let zh = is_chinese(s.language);
        let title: String;
        let mut detail = String::new();
        let mut buttons = Vec::new();
        if let Some(modal) = self.adapter.modal {
            match modal {
                Modal::Resume => {
                    title = crate::records_ui::label(s.language, crate::records_ui::Text::Resume)
                        .into();
                    detail=if zh{"检测到未完成的对局。恢复原有棋局，或明确放弃后开始新局。"}else{"An unfinished game is available. Restore it or explicitly discard it before starting a new game."}.into();
                    buttons.push(
                        self.button(
                            "resume",
                            crate::records_ui::label(s.language, crate::records_ui::Text::Resume),
                            Command::Resume,
                            true,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                    buttons.push(
                        self.button(
                            "discard-resume",
                            tr.new_game,
                            Command::Decide(Decision::Discard),
                            false,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                    buttons.push(
                        self.button(
                            "later",
                            crate::records_ui::label(s.language, crate::records_ui::Text::Later),
                            Command::Later,
                            false,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                }
                Modal::Confirm(_) => {
                    title = if zh {
                        "保存当前对局？"
                    } else {
                        "Save the current game?"
                    }
                    .into();
                    detail=if zh{"保存成功后继续；放弃将明确丢弃当前未保存状态；取消则留在当前窗口。"}else{"Continue after saving, explicitly discard unsaved changes, or cancel to stay here."}.into();
                    buttons.push(
                        self.button(
                            "save",
                            if zh {
                                "保存并继续"
                            } else {
                                "Save and continue"
                            },
                            Command::Decide(Decision::Save),
                            true,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                    buttons.push(
                        self.button(
                            "discard",
                            if zh { "放弃" } else { "Discard" },
                            Command::Decide(Decision::Discard),
                            false,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                    buttons.push(
                        self.button(
                            "cancel",
                            crate::records_ui::label(s.language, crate::records_ui::Text::Cancel),
                            Command::Decide(Decision::Cancel),
                            false,
                            true,
                            cx,
                        )
                        .into_any_element(),
                    );
                }
            }
        } else if self.adapter.app.promotion.is_some() {
            title = tr.promotion.into();
            for (i, (role, name)) in [
                (Role::Queen, tr.queen),
                (Role::Rook, tr.rook),
                (Role::Bishop, tr.bishop),
                (Role::Knight, tr.knight),
            ]
            .into_iter()
            .enumerate()
            {
                buttons.push(
                    self.button(
                        ("promote", i),
                        name,
                        Command::Action(UiAction::Promote(role)),
                        true,
                        true,
                        cx,
                    )
                    .into_any_element(),
                );
            }
        } else if self.adapter.app.pending_move.is_some() {
            title = if zh { "确认走棋" } else { "Confirm move" }.into();
            buttons.push(
                self.button(
                    "confirm-move",
                    if zh { "确认" } else { "Confirm" },
                    Command::Action(UiAction::ConfirmMove),
                    true,
                    true,
                    cx,
                )
                .into_any_element(),
            );
            buttons.push(
                self.button(
                    "cancel-move",
                    crate::records_ui::label(s.language, crate::records_ui::Text::Cancel),
                    Command::Action(UiAction::CancelMove),
                    false,
                    true,
                    cx,
                )
                .into_any_element(),
            );
        } else {
            return None;
        }
        if let Some(error) = self
            .adapter
            .app
            .records
            .save_error
            .as_ref()
            .or(self.error.as_ref())
        {
            detail.push_str(&format!("\n{error}"));
        }
        Some(
            div()
                .absolute()
                .inset_0()
                .bg(rgba(0x000000a0))
                .flex()
                .items_center()
                .justify_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .id("studio-modal-card")
                        .tab_stop(false)
                        .w(px(500.))
                        .max_w_full()
                        .m_4()
                        .p_6()
                        .rounded(px(RADIUS))
                        .bg(rgb(t.surface))
                        .border_1()
                        .border_color(rgb(t.border))
                        .flex()
                        .flex_col()
                        .gap_4()
                        .child(div().text_xl().child(title))
                        .child(div().text_sm().text_color(rgb(t.muted)).child(detail))
                        .child(div().flex().flex_wrap().gap_2().children(buttons))
                        .focus_trap("studio-modal", &self.dialog_focus),
                )
                .into_any_element(),
        )
    }
}
fn session_words(language: Language) -> (&'static str, &'static str) {
    match language {
        Language::Chinese => ("暂无着法", "临时对局 · 不保存"),
        Language::TraditionalChinese => ("尚無著法", "臨時對局 · 不儲存"),
        Language::English => ("No moves yet", "Temporary game · not saved"),
        Language::French => ("Aucun coup", "Partie temporaire · non enregistrée"),
        Language::Spanish => ("Aún no hay jugadas", "Partida temporal · sin guardar"),
        Language::Latin => ("Nulli motus", "Ludus temporarius · non servatur"),
        Language::Japanese => ("まだ指し手がありません", "一時対局 · 保存されません"),
        Language::Korean => ("아직 수가 없습니다", "임시 대국 · 저장 안 됨"),
        Language::German => ("Noch keine Züge", "Temporäre Partie · nicht gespeichert"),
        Language::Italian => ("Nessuna mossa", "Partita temporanea · non salvata"),
        Language::Russian => ("Ходов пока нет", "Временная партия · без сохранения"),
    }
}

fn is_chinese(language: Language) -> bool {
    matches!(language, Language::Chinese | Language::TraditionalChinese)
}

impl Render for Studio {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let size = window.viewport_size();
        let width = f32::from(size.width);
        let height = f32::from(size.height);
        let s = self.adapter.app.settings;
        let tr = s.language.text();
        let t = Tokens::new(s.theme);
        let screen = self.adapter.app.screen;
        let dialog_active = self.adapter.modal.is_some()
            || self.adapter.app.promotion.is_some()
            || self.adapter.app.pending_move.is_some();
        if dialog_active != self.had_dialog {
            if dialog_active {
                self.dialog_focus.focus(window, cx);
            } else {
                self.focus.focus(window, cx);
            }
            self.had_dialog = dialog_active;
        }
        let mut header = div()
            .h(px(HEADER))
            .w_full()
            .flex_none()
            .px(px(MARGIN))
            .flex()
            .items_center()
            .gap_2();
        if screen != Screen::Menu {
            header = header
                .child(self.brand(24.))
                .child(div().font_weight(FontWeight::SEMIBOLD).child("Rust Chess"));
        }
        header = header.child(div().flex_1());
        if screen != Screen::Menu {
            header = header.child(
                self.button(
                    "home-nav",
                    tr.menu,
                    Command::Intent(Intent::Menu),
                    false,
                    true,
                    cx,
                )
                .ghost(),
            );
        }
        if screen == Screen::Settings && self.adapter.app.records.has_game {
            header = header.child(
                self.button(
                    "game-nav",
                    crate::records_ui::label(s.language, crate::records_ui::Text::Resume),
                    Command::Continue,
                    false,
                    true,
                    cx,
                )
                .ghost(),
            );
        }
        if screen != Screen::Settings {
            header = header.child(self.tool_button(
                "settings-nav",
                tr.settings,
                IconName::Settings,
                Command::Intent(Intent::Settings),
                false,
                cx,
            ));
        }
        let body = match screen {
            Screen::Game => self.game(width, height, cx),
            Screen::Settings => self.settings(cx),
            _ => self.home(cx),
        };
        let message = self
            .adapter
            .app
            .records
            .save_error
            .as_ref()
            .or(self.error.as_ref())
            .or(self.adapter.app.records.message.as_ref())
            .cloned()
            .unwrap_or_else(|| {
                let mut text = if screen == Screen::Game
                    && BoardGeometry::for_workspace(width, height, self.panel).compact
                {
                    crate::ui_model::status_text(&self.adapter.view())
                } else {
                    String::new()
                };
                if self.adapter.poc {
                    if !text.is_empty() {
                        text.push_str(" · ");
                    }
                    text.push_str(session_words(s.language).1);
                }
                text
            });
        let mut root = div()
            .relative()
            .size_full()
            .flex()
            .flex_col()
            .bg(rgb(t.bg))
            .text_color(rgb(t.text))
            .font_family("Microsoft YaHei UI")
            .text_size(px(TEXT_SIZE))
            .track_focus(&self.focus)
            .on_mouse_move(cx.listener(|this, event: &MouseMoveEvent, _, cx| {
                if this.drag_anchor.is_some() {
                    this.pointer = event.position;
                    cx.notify();
                }
            }))
            .on_mouse_up(
                MouseButton::Left,
                cx.listener(move |this, event: &MouseUpEvent, _, cx| {
                    if this.drag_anchor.take().is_some() {
                        let geometry = BoardGeometry::for_workspace(width, height, this.panel);
                        let target = geometry.square_at(
                            f32::from(event.position.x),
                            f32::from(event.position.y),
                            this.flipped ^ this.adapter.flipped(),
                        );
                        this.adapter.dispatch(UiAction::PointerUp(target));
                        cx.notify();
                    }
                }),
            )
            .on_mouse_up_out(
                MouseButton::Left,
                cx.listener(|this, _, _, cx| {
                    if this.drag_anchor.take().is_some() {
                        this.adapter.dispatch(UiAction::PointerUp(None));
                        cx.notify();
                    }
                }),
            )
            .on_key_down(cx.listener(|this, event: &KeyDownEvent, _, cx| {
                if event.keystroke.key == "escape" {
                    if this.adapter.modal.is_some() {
                        this.command(Command::Decide(Decision::Cancel), cx);
                    } else if this.adapter.app.pending_move.is_some() {
                        this.command(Command::Action(UiAction::CancelMove), cx);
                    }
                } else if event.keystroke.modifiers.control
                    && event.keystroke.key == "z"
                    && this.adapter.app.screen == Screen::Game
                    && this.adapter.modal.is_none()
                    && this.adapter.app.promotion.is_none()
                    && this.adapter.app.pending_move.is_none()
                {
                    this.command(Command::Action(UiAction::Undo), cx);
                }
            }))
            .child(header)
            .child(div().flex_1().min_h_0().min_w_0().child(body))
            .child(
                div()
                    .h(px(FOOTER))
                    .flex_none()
                    .px(px(MARGIN))
                    .flex()
                    .items_center()
                    .text_size(px(12.))
                    .text_color(rgb(t.muted))
                    .child(message),
            );
        if let Some(dialog) = self.dialog(cx) {
            root = root.child(dialog);
        }
        if self.adapter.modal.is_none()
            && self.is_dragging()
            && let Some(from) = self.adapter.app.dragging_from
            && let Some(piece) = self.adapter.app.pos.board().piece_at(from)
        {
            let side = BoardGeometry::for_workspace(width, height, self.panel).side / 8.;
            root = root.child(
                div()
                    .absolute()
                    .left(self.pointer.x - px(side / 2.))
                    .top(self.pointer.y - px(side / 2.))
                    .size(px(side))
                    .child(
                        img(self.images.piece(s.piece_set, piece))
                            .size_full()
                            .object_fit(ObjectFit::Contain),
                    ),
            );
        }
        root
    }
}

/// Interactive entry point, deliberately never invoked by automated tests.
pub fn run(poc: bool) {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(move |cx| {
            gpui_kit::init(cx);
            gpui_kit::component::theme::Theme::update(cx, |theme| {
                theme.font_family = "Microsoft YaHei UI".into();
                theme.font_size = px(TEXT_SIZE);
            });
            cx.on_window_closed(|cx, _| {
                if cx.windows().is_empty() {
                    cx.quit();
                }
            })
            .detach();
            gpui_kit::open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                        None,
                        size(px(1280.), px(720.)),
                        cx,
                    ))),
                    window_min_size: Some(size(px(640.), px(480.))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("Rust Chess".into()),
                        ..Default::default()
                    }),
                    ..Default::default()
                },
                cx,
                |window, cx| cx.new(|cx| Studio::new(poc, window, cx)),
            )
            .expect("GPUI window initialization failed");
            cx.activate(true);
        });
}

#[cfg(test)]
mod tests {
    use super::{Command, command_allowed};
    use crate::{
        native_adapter::{Decision, Intent, NativeAdapter},
        ui_model::UiAction,
    };
    use shakmaty::{Role, Square};

    #[test]
    fn lifecycle_modal_blocks_background_keyboard_commands() {
        let mut adapter = NativeAdapter::new(true);
        adapter.request(Intent::Start);
        adapter.request(Intent::Close);
        for command in [
            Command::Flip,
            Command::Panel,
            Command::Continue,
            Command::Intent(Intent::Settings),
            Command::Action(UiAction::Undo),
        ] {
            assert!(!command_allowed(&adapter, command));
        }
        assert!(command_allowed(&adapter, Command::Decide(Decision::Cancel)));
        adapter.resolve(Decision::Cancel);
        assert!(command_allowed(&adapter, Command::Action(UiAction::Undo)));
    }

    #[test]
    fn promotion_and_confirmation_only_accept_their_own_commands() {
        let mut adapter = NativeAdapter::new(true);
        adapter.request(Intent::Start);
        adapter
            .app
            .import_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1")
            .unwrap();
        adapter.app.settings.board.move_confirmation = true;
        adapter.dispatch(UiAction::PointerDown(Square::A7));
        adapter.dispatch(UiAction::PointerUp(Some(Square::A8)));
        assert!(adapter.app.promotion.is_some());
        assert!(!command_allowed(&adapter, Command::Action(UiAction::Undo)));
        assert!(!command_allowed(&adapter, Command::Intent(Intent::Menu)));
        assert!(command_allowed(
            &adapter,
            Command::Action(UiAction::Promote(Role::Rook))
        ));
        adapter.dispatch(UiAction::Promote(Role::Rook));
        assert!(adapter.app.pending_move.is_some());
        assert!(!command_allowed(&adapter, Command::Continue));
        assert!(command_allowed(
            &adapter,
            Command::Action(UiAction::ConfirmMove)
        ));
    }
}
