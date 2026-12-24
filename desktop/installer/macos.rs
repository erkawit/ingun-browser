//! Copies the app out of this app's own folder.

use super::{Choice, Msg, Proxy};
use objc2_app_kit::NSRunningApplication;
use objc2_foundation::NSString;
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    sync::Mutex,
    time::Duration,
};
use tao::{
    platform::macos::WindowBuilderExtMacOS,
    window::{Window, WindowBuilder},
};

const APP: &str = "IngUn Browser.app";
static TARGET: Mutex<Option<PathBuf>> = Mutex::new(None);

fn own() -> PathBuf {
    dirs::home_dir().unwrap_or_default().join("Applications")
}

pub fn installed() -> bool {
    Path::new("/Applications").join(APP).exists() || own().join(APP).exists()
}

/// People without the rights for the shared folder get the app in a folder of their own.
pub fn everyone() -> bool {
    let shared = Path::new("/Applications");
    if own().join(APP).exists() && !shared.join(APP).exists() {
        return false;
    }
    let trial = shared.join(format!(".ingun-{}", std::process::id()));
    let writable = fs::create_dir(&trial).is_ok();
    let _ = fs::remove_dir(trial);
    writable
}

pub fn folder(everyone: bool) -> PathBuf {
    if everyone { "/Applications".into() } else { own() }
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
    builder.with_titlebar_transparent(true).with_title_hidden(true).with_fullsize_content_view(true)
}

pub fn finish(_window: &Window) {}

pub fn pick_folder(_window: &Window) -> Option<PathBuf> {
    None
}

/// Asks the running app to quit, and gives it time to save.
fn quit_running() -> bool {
    let name = NSString::from_str("com.erkawit.ingunbrowser");
    for i in 0..50 {
        let running = NSRunningApplication::runningApplicationsWithBundleIdentifier(&name);
        if running.is_empty() {
            return true;
        }
        if i == 0 {
            for app in &running {
                app.terminate();
            }
        }
        std::thread::sleep(Duration::from_millis(200));
    }
    false
}

pub fn install(choice: &Choice, _work: &Path, proxy: &Proxy) -> Result<(), String> {
    let text = |e: std::io::Error| e.to_string();
    let say = |percent| drop(proxy.send_event(Msg::Progress(percent)));
    let source = std::env::current_exe().map_err(text)?.parent().and_then(Path::parent).ok_or("no bundle")?.join("Resources").join(APP);
    let folder = folder(choice.everyone);
    fs::create_dir_all(&folder).map_err(text)?;
    say(10);
    if !quit_running() {
        return Err("the app is still running".into());
    }
    say(25);
    // The new app is complete before it takes the place of the old one.
    let (new, old, target) = (folder.join(format!(".new {APP}")), folder.join(format!(".old {APP}")), folder.join(APP));
    for left in [&new, &old] {
        if left.exists() {
            fs::remove_dir_all(left).map_err(text)?;
        }
    }
    let copied = Command::new("/usr/bin/ditto").arg(&source).arg(&new).status().map_err(text)?;
    if !copied.success() {
        let _ = fs::remove_dir_all(&new);
        return Err("the app could not be copied".into());
    }
    say(80);
    if target.exists() {
        fs::rename(&target, &old).map_err(text)?;
    }
    if let Err(e) = fs::rename(&new, &target) {
        let _ = fs::rename(&old, &target);
        return Err(e.to_string());
    }
    let _ = fs::remove_dir_all(old);
    if let Ok(mut place) = TARGET.lock() {
        *place = Some(target);
    }
    say(100);
    Ok(())
}

pub fn open() {
    if let Some(target) = TARGET.lock().ok().and_then(|t| t.clone()) {
        let _ = Command::new("/usr/bin/open").arg(target).spawn();
    }
}
