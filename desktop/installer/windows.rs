//! Runs the Inno Setup program without its own window.

use super::{Choice, Msg, Proxy};
use std::{
    fs::{self, File},
    io::{Read, Write},
    os::windows::fs::OpenOptionsExt,
    path::{Path, PathBuf},
    process::Command,
    time::Duration,
};
use tao::{
    platform::windows::{WindowBuilderExtWindows, WindowExtWindows},
    window::{Window, WindowBuilder},
};
use windows::{
    Win32::{
        Foundation::HWND,
        Graphics::Dwm::{DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_ROUND, DwmSetWindowAttribute},
        System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
    },
    core::{HSTRING, w},
};

static PAYLOAD: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/payload.exe"));
const PROGRAM: &str = "IngUnBrowser.exe";

/// Where the app is, if it is installed for this user or for everyone.
fn place(root: HKEY) -> Option<PathBuf> {
    let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F0E0E7C-6C0B-4E57-9C51-6E1F7B1B5A11}_is1");
    let mut text = [0_u16; 1024];
    let mut size = size_of_val(&text) as u32;
    let read = unsafe { RegGetValueW(root, key, w!("InstallLocation"), RRF_RT_REG_SZ, None, Some(text.as_mut_ptr().cast()), Some(&mut size)) };
    let end = text.iter().position(|c| *c == 0)?;
    let path = PathBuf::from(String::from_utf16_lossy(&text[..end]).trim_end_matches('\\'));
    (read.is_ok() && path.join(PROGRAM).exists()).then_some(path)
}

pub fn installed() -> bool {
    place(HKEY_CURRENT_USER).or_else(|| place(HKEY_LOCAL_MACHINE)).is_some()
}

pub fn everyone() -> bool {
    place(HKEY_CURRENT_USER).is_none() && place(HKEY_LOCAL_MACHINE).is_some()
}

pub fn folder(everyone: bool) -> PathBuf {
    let base = |name: &str, or: &str| std::env::var_os(name).map_or_else(|| PathBuf::from(or), PathBuf::from);
    place(if everyone { HKEY_LOCAL_MACHINE } else { HKEY_CURRENT_USER }).unwrap_or_else(|| {
        if everyone { base("ProgramFiles", r"C:\Program Files").join("IngUn Browser") } else { base("LOCALAPPDATA", r"C:\").join(r"Programs\IngUn Browser") }
    })
}

pub fn language() -> String {
    String::new()
}

/// A new folder with a name nobody can know beforehand.
pub fn work_folder() -> PathBuf {
    let mut random = [0_u8; 12];
    let _ = getrandom::fill(&mut random);
    let name: String = random.iter().map(|b| format!("{b:02x}")).collect();
    let folder = std::env::temp_dir().join(format!("ingun-setup-{name}"));
    let _ = fs::create_dir_all(&folder);
    folder
}

/// Unpacks the setup program and keeps others from changing it until it has ended.
fn unpack(work: &Path) -> std::io::Result<(PathBuf, File)> {
    let path = work.join("setup.exe");
    File::create_new(&path)?.write_all(PAYLOAD)?;
    const READ_ONLY_FOR_OTHERS: u32 = 1;
    let mut held = File::options().read(true).share_mode(READ_ONLY_FOR_OTHERS).open(&path)?;
    let mut bytes = Vec::new();
    held.read_to_end(&mut bytes)?;
    if bytes == PAYLOAD { Ok((path, held)) } else { Err(std::io::Error::other("the setup program was changed")) }
}

/// Scripts that install with options, and computers without WebView2, get the setup program itself.
pub fn without_window() -> Option<i32> {
    let arguments: Vec<_> = std::env::args_os().skip(1).collect();
    if arguments.is_empty() && wry::webview_version().is_ok() {
        return None;
    }
    let work = work_folder();
    // The app asks for this when it updates itself. It opens again even if nothing could be installed.
    if arguments.first().is_some_and(|a| a == "--update") {
        let code = unpack(&work).and_then(|(path, _held)| {
            Command::new(path).args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/FORCECLOSEAPPLICATIONS", "/NORESTARTAPPLICATIONS"]).args(&arguments[1..]).status()
        });
        open();
        let _ = fs::remove_dir_all(work);
        return Some(code.map_or(1, |s| s.code().unwrap_or(1)));
    }
    let code = unpack(&work).and_then(|(path, _held)| Command::new(path).args(arguments).status()).map_or(1, |s| s.code().unwrap_or(1));
    let _ = fs::remove_dir_all(work);
    Some(code)
}

pub fn shape(builder: WindowBuilder) -> WindowBuilder {
    builder.with_decorations(false).with_undecorated_shadow(true)
}

/// Rounds the corners on Windows 11 and puts the window in the middle of the screen.
pub fn finish(window: &Window) {
    let round = DWMWCP_ROUND;
    let _ = unsafe { DwmSetWindowAttribute(HWND(window.hwnd() as *mut _), DWMWA_WINDOW_CORNER_PREFERENCE, (&raw const round).cast(), size_of_val(&round) as u32) };
    if let Some(screen) = window.current_monitor() {
        let (room, size, at) = (screen.size(), window.outer_size(), screen.position());
        let middle = |room: u32, size: u32| (room as i32 - size as i32).max(0) / 2;
        window.set_outer_position(tao::dpi::PhysicalPosition::new(at.x + middle(room.width, size.width), at.y + middle(room.height, size.height)));
    }
}

pub fn pick_folder(window: &Window) -> Option<PathBuf> {
    // Its own folder inside the chosen one, because uninstalling empties it.
    rfd::FileDialog::new().set_parent(window).pick_folder().map(|f| if f.ends_with("IngUn Browser") { f } else { f.join("IngUn Browser") })
}

pub fn install(choice: &Choice, work: &Path, proxy: &Proxy) -> Result<(), String> {
    let text = |e: std::io::Error| e.to_string();
    let _ = fs::remove_file(work.join("setup.exe"));
    let (setup, _held) = unpack(work).map_err(text)?;
    let progress = work.join("progress");
    let mut command = Command::new(&setup);
    command.args(["/VERYSILENT", "/SUPPRESSMSGBOXES", "/NORESTART", "/CLOSEAPPLICATIONS", "/NORESTARTAPPLICATIONS"]);
    command.arg(if choice.everyone { "/ALLUSERS" } else { "/CURRENTUSER" });
    command.arg(if choice.desktop { "/TASKS=desktopicon" } else { "/TASKS=" });
    let quoted = |name: &str, path: &Path| {
        let mut argument = HSTRING::from(format!("/{name}=")).to_os_string();
        argument.push(path);
        argument
    };
    command.arg(quoted("PROGRESS", &progress));
    if let Some(folder) = &choice.folder {
        command.arg(quoted("DIR", folder));
    }
    let mut process = command.spawn().map_err(text)?;
    loop {
        if let Some(status) = process.try_wait().map_err(text)? {
            return if status.success() { Ok(()) } else { Err(format!("the setup program ended with {status}")) };
        }
        if let Some(percent) = fs::read_to_string(&progress).ok().and_then(|t| t.trim().parse().ok()) {
            let _ = proxy.send_event(Msg::Progress(percent));
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

pub fn open() {
    if let Some(folder) = place(HKEY_CURRENT_USER).or_else(|| place(HKEY_LOCAL_MACHINE)) {
        let _ = Command::new(folder.join(PROGRAM)).spawn();
    }
}
