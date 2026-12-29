#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
fn main() -> eframe::Result {
    #[cfg(feature = "visual-test")]
    std::panic::set_hook(Box::new(|error| {
        let _ = std::fs::write(
            "qa-panic.log",
            format!("{error}\n{}", std::backtrace::Backtrace::force_capture()),
        );
    }));
    ytmusic_rust_native::run(false)
}
