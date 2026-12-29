fn main() {
    let manifest = tauri_build::AppManifest::new().commands(&[
        "toggle_mini",
        "live_frame",
        "record_listen",
        "sharing",
        "show_updates",
        "check_release",
        "install_release",
        "discord_status",
        "discord_activity",
        "show_discord",
        "set_discord_sharing",
    ]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("build manifest");
}
