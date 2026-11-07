use super::*;
pub(super) fn apply_theme(selected: Theme, cx: &mut App) {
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

pub(super) struct Tokens {
    pub(super) bg: u32,
    pub(super) surface: u32,
    pub(super) raised: u32,
    pub(super) hover: u32,
    pub(super) border: u32,
    pub(super) text: u32,
    pub(super) muted: u32,
    pub(super) accent: u32,
}
impl Tokens {
    pub(super) fn new(theme: Theme) -> Self {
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
