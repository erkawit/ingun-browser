//! The other IngUn apps on this computer, and the files each of them can take over from the browser.

use crate::platform;
use std::path::Path;

pub struct Addon {
    /// Also the last part of the app's identifier on macOS and Android, after `com.ingun.`.
    pub id: &'static str,
    /// The key its installer makes for uninstalling, which names the folder it is in (Windows).
    #[cfg_attr(not(windows), allow(dead_code))]
    pub key: &'static str,
    #[cfg_attr(not(windows), allow(dead_code))]
    pub exe: &'static str,
}

pub const ALL: [Addon; 5] = [
    Addon { id: "antivirus", key: "IngUn Antivirus_is1", exe: "IngUnAntivirus.exe" },
    Addon { id: "explorer", key: "{6E1E2B57-3C0C-4E0B-9C53-1A6E0F2D7A41}_is1", exe: "IngUnExplorer.exe" },
    Addon { id: "compress", key: "{2F0B6C1E-8D3A-4B57-9E43-7C51D0A9E6B2}_is1", exe: "IngUnCompress.exe" },
    Addon { id: "media", key: "{199D62D2-1FC2-4553-AC06-5BADB55EDD5D}_is1", exe: "IngUnMedia.exe" },
    Addon { id: "downloader", key: "{A3D5B0F4-6E0C-4C1B-8B57-2F9D61C7E48A}_is1", exe: "IngUnDownloader.exe" },
];

/// What IngUn Compress unpacks.
const ARCHIVES: &[&str] = &["ingun", "zip", "7z", "rar", "tar", "gz", "tgz", "bz2", "tbz2", "xz", "txz", "zst"];
/// What IngUn Media plays, without endings that are more often something else, such as .ts and .ps.
const MEDIA: &[&str] = &[
    "3g2", "3gp", "asf", "avi", "divx", "f4v", "flv", "m2ts", "m4v", "mkv", "mov", "mp4", "mpeg", "mpg", "mts", "mxf", "ogm", "ogv", "rm", "rmvb",
    "vob", "webm", "wmv", "aac", "ac3", "aif", "aiff", "alac", "amr", "ape", "caf", "dsf", "dts", "flac", "m4a", "m4b", "mka", "mp2", "mp3", "oga",
    "ogg", "opus", "wav", "weba", "wma", "wv", "m3u", "m3u8", "pls",
];

/// IngUn Downloader, which has a setting of its own instead of the switch of the others.
pub fn downloader() -> Option<std::path::PathBuf> {
    ALL.iter().find(|a| a.id == "downloader").and_then(platform::addon)
}

fn has_ending(name: &str, endings: &[&str]) -> bool {
    name.rsplit_once('.').is_some_and(|(stem, ending)| !stem.is_empty() && endings.contains(&ending.to_ascii_lowercase().as_str()))
}

/// The apps that are installed and that the user did not turn off.
pub fn ready(off: &[String]) -> Vec<&'static str> {
    ALL.iter().filter(|a| !off.iter().any(|o| o == a.id) && platform::addon(a).is_some()).map(|a| a.id).collect()
}

/// What the installed apps can do with a file: "scan", "extract", "play" or "compress".
pub fn tasks(name: &str, ready: &[&str]) -> Vec<&'static str> {
    let has = |id| ready.contains(&id);
    let mut tasks = Vec::new();
    if has("antivirus") {
        tasks.push("scan");
    }
    if has("media") && has_ending(name, MEDIA) {
        tasks.push("play");
    }
    if has("compress") {
        tasks.push(if has_ending(name, ARCHIVES) { "extract" } else { "compress" });
    }
    tasks
}

/// Whether IngUn Media can play an address. Its Mac version only takes files.
pub fn plays(url: &str) -> bool {
    !cfg!(target_os = "macos") && is_media(url)
}

/// Whether an address leads straight to music or a video.
pub fn is_media(url: &str) -> bool {
    url::Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https") && has_ending(u.path().rsplit('/').next().unwrap_or_default(), MEDIA))
}

/// Hands a file, folder or address to the app for this task. False when the app is off, missing or does not start.
pub fn run(task: &str, target: &str, off: &[String]) -> bool {
    let id = match task {
        "scan" => "antivirus",
        "show" => "explorer",
        "play" => "media",
        "extract" | "compress" => "compress",
        _ => return false,
    };
    if off.iter().any(|o| o == id) {
        return false;
    }
    let Some(app) = ALL.iter().find(|a| a.id == id).and_then(platform::addon) else { return false };
    let option = match task {
        "scan" => Some("--scan"),
        "compress" => Some("--compress"),
        _ => None,
    };
    platform::open_with(&app, option, target).inspect_err(|e| eprintln!("could not start {}: {e}", app.display())).is_ok()
}

/// Shows where a file is, in IngUn Explorer when it is there.
pub fn reveal(path: &Path, off: &[String]) {
    // It opens the folder of the file, so it also helps when the file is gone.
    let shown = path.parent().filter(|f| f.is_dir()).is_some_and(|f| run("show", &f.to_string_lossy(), off));
    if !shown {
        platform::reveal(path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_file_goes_to_the_app_that_fits() {
        let all = ["antivirus", "explorer", "compress", "media"];
        assert_eq!(tasks("photos.ZIP", &all), ["scan", "extract"]);
        assert_eq!(tasks("backup.tar.gz", &all), ["scan", "extract"]);
        assert_eq!(tasks("song.mp3", &all), ["scan", "play", "compress"]);
        assert_eq!(tasks("report.docx", &all), ["scan", "compress"]);
        assert_eq!(tasks("app.ts", &["media"]), [""; 0]);
        assert_eq!(tasks(".mp3", &["media"]), [""; 0]);
        assert_eq!(tasks("song.mp3", &["explorer"]), [""; 0]);
    }

    #[test]
    #[cfg(not(target_os = "macos"))]
    fn only_addresses_of_media_are_played() {
        assert!(plays("https://example.com/live/index.m3u8?token=1"));
        assert!(plays("http://example.com/a%20b.MP4"));
        assert!(!plays("https://example.com/watch?v=a.mp4"));
        assert!(!plays("https://example.mp4"));
        assert!(!plays("file:///C:/a.mp4"));
        assert!(!plays("ingun:home"));
    }

    #[test]
    fn an_app_that_is_off_is_not_started() {
        assert!(!run("play", "/a.mp3", &["media".into()]));
        assert!(!run("format", "/a.mp3", &[]));
    }
}
