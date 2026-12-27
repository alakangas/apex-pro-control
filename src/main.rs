#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod device;
mod ui;
fn main() {
    if std::env::args().nth(1).as_deref() == Some("--detect") {
        let result = device::run(device::Request::Detect);
        println!("{result:?}");
        if result.is_err() {
            std::process::exit(1)
        }
        return;
    }
    ui::run()
}
