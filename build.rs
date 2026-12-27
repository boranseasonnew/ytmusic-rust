fn main() {
    let manifest =
        tauri_build::AppManifest::new().commands(&["toggle_mini", "record_listen", "sharing"]);
    tauri_build::try_build(tauri_build::Attributes::new().app_manifest(manifest))
        .expect("build manifest");
}
