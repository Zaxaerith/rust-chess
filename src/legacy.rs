//! Legacy minifb window adapter. Shared application behavior lives in app.rs.
use super::*;
use crate::render::Renderer;
use minifb::{MouseButton, MouseMode, Window, WindowOptions};

#[cfg(target_os = "windows")]
fn resize_native_window(window: &Window, client_width: u32, client_height: u32) {
    use winapi::shared::windef::{HWND, RECT};
    use winapi::um::winuser::{
        AdjustWindowRectEx, GWL_EXSTYLE, GWL_STYLE, GetWindowLongW, SWP_NOACTIVATE, SWP_NOMOVE,
        SWP_NOZORDER, SetWindowPos,
    };

    let hwnd = window.get_window_handle() as HWND;
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        let ex_style = GetWindowLongW(hwnd, GWL_EXSTYLE) as u32;
        let mut rect = RECT {
            left: 0,
            top: 0,
            right: client_width as i32,
            bottom: client_height as i32,
        };
        if AdjustWindowRectEx(&mut rect, style, 0, ex_style) != 0 {
            SetWindowPos(
                hwnd,
                std::ptr::null_mut(),
                0,
                0,
                rect.right - rect.left,
                rect.bottom - rect.top,
                SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE,
            );
        }
    }
}

#[cfg(target_os = "windows")]
fn set_native_window_icons(window: &Window) {
    use winapi::shared::windef::{HICON, HWND};
    use winapi::um::libloaderapi::GetModuleHandleW;
    use winapi::um::winuser::{
        GetSystemMetrics, ICON_BIG, ICON_SMALL, IMAGE_ICON, LR_DEFAULTCOLOR, LoadImageW,
        MAKEINTRESOURCEW, SM_CXICON, SM_CXSMICON, SM_CYICON, SM_CYSMICON, SendMessageW, WM_SETICON,
    };

    let hwnd = window.get_window_handle() as HWND;
    unsafe {
        let module = GetModuleHandleW(std::ptr::null());
        let small = LoadImageW(
            module,
            MAKEINTRESOURCEW(1),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXSMICON),
            GetSystemMetrics(SM_CYSMICON),
            LR_DEFAULTCOLOR,
        ) as HICON;
        let big = LoadImageW(
            module,
            MAKEINTRESOURCEW(1),
            IMAGE_ICON,
            GetSystemMetrics(SM_CXICON),
            GetSystemMetrics(SM_CYICON),
            LR_DEFAULTCOLOR,
        ) as HICON;
        if !small.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_SMALL as usize, small as isize);
        }
        if !big.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG as usize, big as isize);
        }
    }
}

#[allow(deprecated)]
pub fn run() {
    #[cfg(target_os = "windows")]
    unsafe {
        winapi::um::winuser::SetProcessDPIAware();
    }

    let images = assets::PieceImages::load();
    let text = font::TextRenderer::load();
    let renderer = Renderer::new(&images, &text);
    let mut app = App::new();
    app.init_persistence();

    let (win_w, win_h) = (
        app.settings.resolution.0 as usize,
        app.settings.resolution.1 as usize,
    );
    let options = WindowOptions {
        resize: true,
        ..Default::default()
    };
    let window_title = format!("{} · Rust", app.settings.language.text().title);
    let mut window = match Window::new(&window_title, win_w, win_h, options) {
        Ok(window) => window,
        Err(e) => {
            eprintln!("窗口创建失败: {e}");
            return;
        }
    };
    let (screen_w, screen_h) =
        display::desktop_resolution().unwrap_or((win_w as u32, win_h as u32));
    window.set_position(
        ((screen_w as isize - win_w as isize) / 2).max(0),
        ((screen_h as isize - win_h as isize) / 2).max(0),
    );
    set_native_window_icons(&window);
    app.records.owner = window.get_window_handle() as usize;
    let close_guard = match close_guard::CloseGuard::new(app.records.owner) {
        Ok(g) => g,
        Err(e) => {
            eprintln!("{e}");
            return;
        }
    };
    app.init_analysis();
    let characters = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
    window.set_input_callback(Box::new(CharacterInput(characters.clone())));

    let mut buffer = vec![0u32; win_w * win_h];
    let mut mouse_was_down = false;
    while window.is_open() && !app.exit_requested {
        if close_guard.take_request()
            && !app.defer_workspace_loss(advanced_app::Intent::Quit)
            && !app.defer_repertoire_loss(advanced_app::Intent::Quit)
            && !app.defer_replay_loss(advanced_app::Intent::Quit)
        {
            app.exit_requested = true;
            break;
        }
        let keys = window
            .get_keys_pressed(minifb::KeyRepeat::Yes)
            .into_iter()
            .filter_map(logical_key)
            .collect::<Vec<_>>();
        let chars = std::mem::take(&mut *characters.lock().expect("text event queue"));
        app.record_keys(
            &keys,
            &chars,
            window.is_key_down(minifb::Key::LeftCtrl) || window.is_key_down(minifb::Key::RightCtrl),
        );

        app.tick_clock();
        app.tick_replay_at(Instant::now());
        app.poll_ai();
        app.poll_hint();
        app.periodic_save();
        app.poll_analysis();
        app.poll_review();
        app.poll_library();
        app.poll_opening();
        app.poll_puzzles();
        app.poll_repertoire();
        let (mut cur_w, mut cur_h) = window.get_size();
        cur_w = cur_w.max(1);
        cur_h = cur_h.max(1);
        if buffer.len() != cur_w * cur_h {
            buffer.resize(cur_w * cur_h, 0);
        }
        let mouse = window.get_mouse_pos(MouseMode::Discard);
        let mouse_down = window.get_mouse_down(MouseButton::Left);
        let pressed = mouse_down && !mouse_was_down;
        let released = !mouse_down && mouse_was_down;
        mouse_was_down = mouse_down;
        if let Some((_, scroll_y)) = window.get_scroll_wheel() {
            app.handle_scroll(scroll_y);
        }
        let mut view = app.view_state(mouse, pressed, mouse_down, released);
        app.replay_view(&mut view);
        app.opening_view(&mut view);
        app.puzzle_view(&mut view);
        app.repertoire_view(&mut view);
        app.workspace_view(&mut view);
        if app.analysis.panel {
            view.settings.board.zen_mode = ZenMode::No;
            view.settings.board.immersive_mode = false;
        }
        let overlay = app.records.fen_input.is_some()
            || app.advanced_modal()
            || app.records.message.is_some()
            || app.records.resume_prompt
            || (app.screen == Screen::Repertoire && app.repertoire.modal());
        let overlay = overlay || (app.screen == Screen::PositionWorkspace && app.workspace.modal());
        if overlay {
            view.mouse_pressed = false;
            view.mouse_released = false;
        }
        let mut actions = renderer.render(&mut buffer, cur_w, cur_h, &view);
        let record_actions =
            records_ui::draw(&text, &mut buffer, (cur_w, cur_h), &app, mouse, pressed);
        if overlay || !record_actions.is_empty() {
            actions.clear();
        }
        actions.extend(record_actions.into_iter().map(UiAction::Record));
        let analysis_actions =
            analysis_ui::draw(&text, &mut buffer, (cur_w, cur_h), &app, mouse, pressed);
        let workspace_actions = position_ui::draw(
            &text,
            &images,
            &mut buffer,
            (cur_w, cur_h),
            &app,
            mouse,
            pressed,
        );
        if !workspace_actions.is_empty() {
            actions.clear();
        }
        if app.advanced_modal() && app.records.message.is_none() {
            actions.clear();
            actions.extend(
                advanced_ui::draw_modal(&text, &mut buffer, (cur_w, cur_h), &app, mouse, pressed)
                    .into_iter()
                    .map(UiAction::Record),
            );
        }
        if !overlay && analysis_ui::captures(&app, (cur_w, cur_h), mouse, pressed) {
            actions.clear();
        }
        if !overlay {
            for action in analysis_actions {
                app.handle_analysis_action(action);
            }
        }
        for action in actions {
            app.handle_action(action);
        }
        for action in workspace_actions {
            app.handle_record_action(records_ui::Action::Workspace(action));
        }

        if app.window_title_update_requested {
            let title = format!("{} · Rust", app.settings.language.text().title);
            window.set_title(&title);
            app.window_title_update_requested = false;
        }
        if let Some((width, height)) = app.window_resize_requested.take() {
            resize_native_window(&window, width, height);
        }

        let frame_rate = if app.screen == Screen::Menu {
            app.settings.fps.min(60)
        } else {
            app.settings.fps
        };
        window.limit_update_rate(Some(Duration::from_secs_f64(
            1.0 / frame_rate.max(1) as f64,
        )));
        window
            .update_with_buffer(&buffer, cur_w, cur_h)
            .expect("更新窗口失败");
    }
    if !app.opening.shutdown(Duration::from_millis(1000)) {
        eprintln!("Opening worker cleanup exceeded deadline");
    }
    app.finish_puzzle();
    if !app.puzzles.shutdown(Duration::from_millis(1500)) {
        eprintln!("Puzzle worker cleanup exceeded deadline");
    }
    app.tick_clock();
    if !app.repertoire.shutdown(Duration::from_millis(1000)) {
        eprintln!("Repertoire reference task cleanup exceeded deadline");
    }
    if let Err(e) = app.settle_repertoire() {
        eprintln!("Repertoire progress: {e}");
    }
    if !matches!(
        app.screen,
        Screen::Puzzle | Screen::Repertoire | Screen::PositionWorkspace
    ) {
        app.save_session();
    }
    app.cancel_review();
    app.save_review_cache(true);
    if !app.shutdown_analysis() {
        eprintln!("UCI cleanup did not complete within deadline");
    }
}

fn logical_key(key: minifb::Key) -> Option<Key> {
    Some(match key {
        minifb::Key::Escape => Key::Escape,
        minifb::Key::Enter => Key::Enter,
        minifb::Key::Left => Key::Left,
        minifb::Key::Right => Key::Right,
        minifb::Key::Home => Key::Home,
        minifb::Key::End => Key::End,
        minifb::Key::Backspace => Key::Backspace,
        minifb::Key::Delete => Key::Delete,
        minifb::Key::A => Key::A,
        minifb::Key::V => Key::V,
        _ => return None,
    })
}

struct CharacterInput(pub std::sync::Arc<std::sync::Mutex<Vec<char>>>);
impl minifb::InputCallback for CharacterInput {
    fn add_char(&mut self, c: u32) {
        if let Some(c) = char::from_u32(c)
            && let Ok(mut queue) = self.0.lock()
            && queue.len() < 512
        {
            queue.push(c);
        }
    }
}
