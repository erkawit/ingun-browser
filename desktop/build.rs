use std::{env, fs, path::Path};

fn main() {
    println!("cargo:rerun-if-changed=../assets");
    // The window icon is stored raw so that the app needs no image decoder.
    let icon = image::open("../assets/icon-256.png").expect("icon").resize_exact(64, 64, image::imageops::FilterType::Lanczos3);
    let out = Path::new(&env::var("OUT_DIR").unwrap()).join("icon.rgba");
    fs::write(out, icon.to_rgba8().as_raw()).expect("writing the icon");

    // Made by package/pdfium.py. Without it the build has no PDF viewer of its own, as on macOS.
    println!("cargo:rustc-check-cfg=cfg(has_pdfium)");
    let os = env::var("CARGO_CFG_TARGET_OS").unwrap_or_default();
    let packed = Path::new("vendor").join(format!("pdfium-{os}.z"));
    println!("cargo:rerun-if-changed=vendor");
    if let Ok(facts) = fs::read_to_string(packed.with_extension("txt")) {
        let (version, _) = facts.trim().split_once(' ').expect("version and size");
        println!("cargo:rustc-cfg=has_pdfium\ncargo:rustc-env=PDFIUM_VERSION={version}");
        fs::copy(packed, Path::new(&env::var("OUT_DIR").unwrap()).join("pdfium.z")).expect("copying PDFium");
    } else if (os == "windows" || os == "linux") && env::var("PROFILE").as_deref() == Ok("release") {
        panic!("run python package/pdfium.py first; a release needs the PDF viewer");
    }

    // The setup program that the installer's window runs.
    println!("cargo:rerun-if-env-changed=INGUN_PAYLOAD");
    if env::var_os("CARGO_FEATURE_INSTALLER").is_some() && os == "windows" {
        let payload = env::var("INGUN_PAYLOAD").map(|path| fs::read(path).expect("INGUN_PAYLOAD")).unwrap_or_default();
        fs::write(Path::new(&env::var("OUT_DIR").unwrap()).join("payload.exe"), payload).expect("copying the setup program");
    }

    let windows_target = env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows");
    if windows_target && cfg!(windows) {
        let mut res = winresource::WindowsResource::new();
        res.set_icon("../assets/icon.ico");
        res.set("ProductName", "IngUn Browser");
        res.set("FileDescription", if env::var_os("CARGO_FEATURE_INSTALLER").is_some() { "IngUn Browser Setup" } else { "IngUn Browser" });
        res.set_manifest_file("app.manifest");
        res.compile().expect("embedding Windows resources");
    }
}
