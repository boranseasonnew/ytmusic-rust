fn main() {
    #[cfg(windows)]
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=../icons/icon.ico");
        let mut res = tauri_winres::WindowsResource::new();
        res.set_icon("../icons/icon.ico")
            .set("ProductName", "Prism")
            .set("FileDescription", "Prism")
            .set("CompanyName", "boranseason")
            .set("ProductVersion", env!("CARGO_PKG_VERSION"));
        res.compile().expect("Could not embed Prism resources");
    }
}
