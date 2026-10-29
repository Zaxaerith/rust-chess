#![windows_subsystem = "windows"]

fn main() {
    let poc = std::env::args().any(|arg| arg == "--poc");
    chess_rust::gpui_frontend::run(poc);
}
