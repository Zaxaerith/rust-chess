use shakmaty::{Color, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PieceSet {
    Cburnett,
    Merida,
    Chessnut,
    RhosGfx,
    Fantasy,
}

impl PieceSet {
    pub const ALL: [PieceSet; 5] = [
        PieceSet::Cburnett,
        PieceSet::Merida,
        PieceSet::Chessnut,
        PieceSet::RhosGfx,
        PieceSet::Fantasy,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PieceSet::Cburnett => "CBurnett",
            PieceSet::Merida => "Merida",
            PieceSet::Chessnut => "Chessnut",
            PieceSet::RhosGfx => "RhosGFX",
            PieceSet::Fantasy => "Fantasy",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            PieceSet::Cburnett => "cburnett",
            PieceSet::Merida => "merida",
            PieceSet::Chessnut => "chessnut",
            PieceSet::RhosGfx => "rhosgfx",
            PieceSet::Fantasy => "fantasy",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        match key {
            "cburnett" => Some(PieceSet::Cburnett),
            "merida" => Some(PieceSet::Merida),
            "chessnut" => Some(PieceSet::Chessnut),
            "rhosgfx" => Some(PieceSet::RhosGfx),
            "fantasy" => Some(PieceSet::Fantasy),
            _ => None,
        }
    }

    #[cfg(test)]
    fn index(self) -> usize {
        match self {
            PieceSet::Cburnett => 0,
            PieceSet::Merida => 1,
            PieceSet::Chessnut => 2,
            PieceSet::RhosGfx => 3,
            PieceSet::Fantasy => 4,
        }
    }
}

macro_rules! piece_assets {
    ($prefix:literal) => {
        [
            ("wP", include_bytes!(concat!($prefix, "/wP.png")) as &[u8]),
            ("wN", include_bytes!(concat!($prefix, "/wN.png")) as &[u8]),
            ("wB", include_bytes!(concat!($prefix, "/wB.png")) as &[u8]),
            ("wR", include_bytes!(concat!($prefix, "/wR.png")) as &[u8]),
            ("wQ", include_bytes!(concat!($prefix, "/wQ.png")) as &[u8]),
            ("wK", include_bytes!(concat!($prefix, "/wK.png")) as &[u8]),
            ("bP", include_bytes!(concat!($prefix, "/bP.png")) as &[u8]),
            ("bN", include_bytes!(concat!($prefix, "/bN.png")) as &[u8]),
            ("bB", include_bytes!(concat!($prefix, "/bB.png")) as &[u8]),
            ("bR", include_bytes!(concat!($prefix, "/bR.png")) as &[u8]),
            ("bQ", include_bytes!(concat!($prefix, "/bQ.png")) as &[u8]),
            ("bK", include_bytes!(concat!($prefix, "/bK.png")) as &[u8]),
        ]
    };
}

const CBURNETT_ASSETS: [(&str, &[u8]); 12] = piece_assets!("../assets/pieces");
const MERIDA_ASSETS: [(&str, &[u8]); 12] = piece_assets!("../assets/pieces/merida");
const CHESSNUT_ASSETS: [(&str, &[u8]); 12] = piece_assets!("../assets/pieces/chessnut");
const RHOSGFX_ASSETS: [(&str, &[u8]); 12] = piece_assets!("../assets/pieces/rhosgfx");
const FANTASY_ASSETS: [(&str, &[u8]); 12] = piece_assets!("../assets/pieces/fantasy");
const MENU_GEAR: &[u8] = include_bytes!("../assets/menu-gear.png");
const MENU_KNIGHT: &[u8] = include_bytes!("../assets/menu-knight.png");
#[cfg(test)]
const MENU_KNIGHT_BUFFER: &[u8] = include_bytes!("../assets/menu-knight-buffer.png");

/// Original transparent PNGs, shared by the native frontend without rasterizing
/// through the legacy framebuffer or looking up files beside the executable.
pub(crate) fn native_piece_png(style: PieceSet, color: Color, role: Role) -> &'static [u8] {
    let pieces = match style {
        PieceSet::Cburnett => CBURNETT_ASSETS,
        PieceSet::Merida => MERIDA_ASSETS,
        PieceSet::Chessnut => CHESSNUT_ASSETS,
        PieceSet::RhosGfx => RHOSGFX_ASSETS,
        PieceSet::Fantasy => FANTASY_ASSETS,
    };
    let offset = if color == Color::White { 0 } else { 6 };
    let index = match role {
        Role::Pawn => 0,
        Role::Knight => 1,
        Role::Bishop => 2,
        Role::Rook => 3,
        Role::Queen => 4,
        Role::King => 5,
    };
    pieces[offset + index].1
}

pub(crate) fn native_brand_pngs() -> [&'static [u8]; 2] {
    [MENU_GEAR, MENU_KNIGHT]
}

#[cfg(test)]
#[path = "test_support/assets.rs"]
mod pixel_tests;
#[cfg(test)]
pub(crate) use pixel_tests::{
    PieceImages, blend_color, draw_arrow_down, draw_arrow_up, draw_ring, draw_scaled,
    draw_scaled_rotated, draw_scaled_tinted, fill_circle, fill_rect, fill_rect_alpha,
};
