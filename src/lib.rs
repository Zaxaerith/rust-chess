//! Shared chess application, business modules, and frontend adapters.
mod advanced_app;
mod advanced_ui;
mod ai;
mod analysis;
mod analysis_board;
mod analysis_ui;
mod annotated_game;
mod assets;
#[cfg(test)]
#[path = "test_support/close_guard.rs"]
mod close_guard;
mod display;
mod fen;
#[cfg(test)]
#[path = "test_support/font.rs"]
mod font;
mod game;
mod game_record;
mod game_review;
mod i18n;
mod library;
mod library_app;
#[cfg(test)]
mod library_tests;
mod library_ui;
mod native_files;
mod opening_app;
mod opening_book;
mod opening_stats;
#[cfg(test)]
mod opening_tests;
mod opening_ui;
mod persistence;
mod pgn;
mod position_editor;
#[cfg(test)]
mod position_tests;
mod position_ui;
mod position_workspace;
mod preference_ui;
mod preferences;
mod puzzle_app;
mod puzzle_data;
mod puzzle_session;
mod puzzle_store;
#[cfg(test)]
mod puzzle_tests;
mod puzzle_ui;
mod records_app;
mod records_ui;
#[cfg(test)]
#[path = "test_support/render.rs"]
mod render;
mod repertoire;
mod repertoire_app;
mod repertoire_store;
#[cfg(test)]
mod repertoire_tests;
mod repertoire_train;
mod repertoire_ui;
mod replay;
mod review_app;
mod review_cache;
mod review_chart;
mod review_scoring;
mod review_ui;
mod settings;
mod theme;
mod uci;
mod uci_protocol;

#[cfg(test)]
mod advanced_app_tests;
#[cfg(test)]
mod advanced_replay_tests;
#[cfg(test)]
mod annotated_pgn_tests;
#[cfg(test)]
mod records_tests;
#[cfg(test)]
mod reliability_tests;
#[cfg(test)]
mod review_tests;
#[cfg(test)]
mod uci_tests;

pub mod gpui_frontend;
mod gpui_layout;
mod native_adapter;
mod ui_model;

// Keep App at crate scope while existing modules are progressively adapted.
include!("app.rs");

#[cfg(test)]
use render::Renderer;

#[cfg(all(test, target_os = "windows"))]
mod windows_resource_tests {
    use winapi::um::libloaderapi::GetModuleHandleW;
    use winapi::um::winuser::{IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW, MAKEINTRESOURCEW};

    #[test]
    fn embedded_window_icon_is_loadable() {
        unsafe {
            let module = GetModuleHandleW(std::ptr::null());
            let icon = LoadImageW(
                module,
                MAKEINTRESOURCEW(1),
                IMAGE_ICON,
                16,
                16,
                LR_DEFAULTCOLOR,
            );
            assert!(!icon.is_null());
        }
    }
}
