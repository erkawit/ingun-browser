//! Shows the window during development. It installs nothing.

use super::{Choice, Msg, Proxy};
use std::path::{Path, PathBuf};
use tao::window::{Window, WindowBuilder};

pub fn installed() -> bool {
    false
}
pub fn everyone() -> bool {
    false
}
pub fn folder(_everyone: bool) -> PathBuf {
    "/opt/IngUn Browser".into()
}
pub fn language() -> String {
    String::new()
}
pub fn work_folder() -> PathBuf {
    std::env::temp_dir().join(format!("ingun-setup-{}", std::process::id()))
}
pub fn without_window() -> Option<i32> {
    None
}
pub fn shape(builder: WindowBuilder) -> WindowBuilder {
    builder.with_decorations(false)
}
pub fn finish(_window: &Window) {}
pub fn pick_folder(_window: &Window) -> Option<PathBuf> {
    None
}
pub fn install(choice: &Choice, _work: &Path, proxy: &Proxy) -> Result<(), String> {
    println!("everyone: {}, desktop: {}, folder: {:?}", choice.everyone, choice.desktop, choice.folder);
    for percent in (0..100).step_by(10) {
        let _ = proxy.send_event(Msg::Progress(percent));
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Ok(())
}
pub fn open() {}
