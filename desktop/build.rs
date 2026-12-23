use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=../assets");
    // The window icon is stored raw so that the app needs no image decoder.
    let icon = image::open("../assets/icon-256.png").expect("icon").resize_exact(64, 64, image::imageops::FilterType::Lanczos3);
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("icon.rgba");
    fs::write(out, icon.to_rgba8().as_raw()).expect("writing the icon");

    let windows_target = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    if windows_target && cfg!(windows) {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        res.set("ProductName", "IngUn Browser");
        res.set("FileDescription", "IngUn Browser");
        res.set_manifest_file("app.manifest");
        res.compile().expect("embedding Windows resources");
    }
}
