#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod diff;
mod search;
mod validate;

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Err(e) = app::run(args) {
        eprintln!("DBC_Editor 启动失败: {e}");
    }
}
