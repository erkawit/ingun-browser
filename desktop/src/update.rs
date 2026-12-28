//! New versions of the app: what the latest one is, fetching it, and putting it in place.
//!
//! The system's own curl does the transfers, so an update costs no memory while none is under way.
//! The list of versions and the files come from the project's releases over HTTPS, and a file only
//! runs when its size and SHA-256 are those in the list.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, Read},
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    sync::Mutex,
    time::Duration,
};

const VERSION: &str = env!("CARGO_PKG_VERSION");
const RELEASES: &str = "https://github.com/erkawit/ingun-browser/releases";
/// No update is larger than this, whatever the list says.
const LARGEST: u64 = 200 << 20;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Asset {
    pub name: String,
    pub size: u64,
    pub sha256: String,
}

/// The latest release, as `package/update.py` describes it.
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Release {
    pub version: String,
    /// The oldest version without a known security problem. Older ones have to update.
    pub safe: String,
    pub date: String,
    /// What changed, by language and part of the app.
    pub notes: Value,
    pub files: HashMap<String, Asset>,
}

fn number(version: &str) -> Option<[u32; 3]> {
    let parts: Vec<u32> = version.split('.').map(|p| p.parse().ok()).collect::<Option<_>>()?;
    parts.try_into().ok()
}

fn older(a: &str, b: &str) -> bool {
    matches!((number(a), number(b)), (Some(a), Some(b)) if a < b)
}

impl Release {
    pub fn is_new(&self) -> bool {
        older(VERSION, &self.version)
    }

    /// This version has a security problem that the release fixes.
    pub fn is_urgent(&self) -> bool {
        self.is_new() && older(VERSION, &self.safe)
    }

    /// The file for this computer, if its description makes sense.
    pub fn asset(&self) -> Option<&Asset> {
        let plain = |n: &str| !n.is_empty() && !n.starts_with('.') && n.bytes().all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b));
        self.files.get(system::kind()).filter(|a| plain(&a.name) && (1..=LARGEST).contains(&a.size) && a.sha256.len() == 64)
    }
}

/// Where the releases are. Tests bring their own.
fn base() -> Option<String> {
    if cfg!(feature = "testing") { std::env::var("INGUN_UPDATES").ok() } else { Some(RELEASES.into()) }
}

pub fn enabled() -> bool {
    base().is_some()
}

/// The page where people can get the files themselves.
pub fn page() -> String {
    format!("{RELEASES}/latest")
}

fn curl(url: &str, to: &Path, most: u64) -> Command {
    let mut command = Command::new(system::curl());
    // -q comes first and keeps a configuration file of the user out of this.
    command.args(["-q", "--fail", "--silent", "--location", "--max-redirs", "5", "--connect-timeout", "20", "--speed-limit", "500", "--speed-time", "60"]);
    if !cfg!(feature = "testing") {
        command.args(["--proto", "=https", "--proto-redir", "=https", "--tlsv1.2"]);
    }
    command.args(["--user-agent", "IngUn-Browser", "--max-filesize", &most.to_string(), "--output"]).arg(to).arg(url);
    command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    system::quietly(&mut command);
    command
}

/// Asks for the latest release. Blocks.
pub fn check(folder: &Path) -> io::Result<Release> {
    let base = base().ok_or_else(|| io::Error::other("no place to ask"))?;
    fs::create_dir_all(folder)?;
    let list = folder.join("latest.json");
    let got = curl(&format!("{base}/latest/download/update.json"), &list, 1 << 20).status()?;
    let text = fs::read(&list);
    let _ = fs::remove_file(&list);
    if !got.success() {
        return Err(io::Error::other(format!("curl ended with {got}")));
    }
    Ok(serde_json::from_slice(&text?)?)
}

/// The transfer under way, which must not outlive the app.
static TRANSFER: Mutex<Option<Child>> = Mutex::new(None);

pub fn stop() {
    if let Some(mut child) = TRANSFER.lock().ok().and_then(|mut t| t.take()) {
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// Fetches the file of a release and keeps it for later. Blocks, and says how many bytes there are.
pub fn load(folder: &Path, release: &Release, mut say: impl FnMut(u64)) -> io::Result<()> {
    let (Some(base), Some(asset)) = (base(), release.asset()) else { return Err(io::Error::other("no file for this system")) };
    clear(folder);
    fs::create_dir_all(folder)?;
    let part = folder.join("part");
    // The version is in the address, so a release made meanwhile cannot be mixed up with this one.
    let url = format!("{base}/download/v{}/{}", release.version, asset.name);
    stop();
    if let Ok(mut transfer) = TRANSFER.lock() {
        *transfer = Some(curl(&url, &part, asset.size).spawn()?);
    }
    let ended = loop {
        let state = TRANSFER.lock().ok().and_then(|mut t| t.as_mut().map(Child::try_wait));
        match state.ok_or_else(|| io::Error::other("stopped"))?? {
            Some(status) => break status,
            None => say(part.metadata().map_or(0, |m| m.len())),
        }
        std::thread::sleep(Duration::from_millis(250));
    };
    if !ended.success() {
        return Err(io::Error::other(format!("curl ended with {ended}")));
    }
    verify(&mut File::open(&part)?, asset)?;
    fs::rename(&part, folder.join(&asset.name))?;
    // Written last: the release counts as loaded once this is there.
    fs::write(folder.join("release.json"), serde_json::to_vec(release)?)
}

fn verify(file: &mut File, asset: &Asset) -> io::Result<()> {
    let mut hash = Sha256::new();
    let (mut size, mut block) = (0, vec![0; 64 * 1024]);
    while size <= asset.size {
        let read = file.read(&mut block)?;
        if read == 0 {
            break;
        }
        size += read as u64;
        hash.update(&block[..read]);
    }
    let hash: String = hash.finalize().iter().map(|b| format!("{b:02x}")).collect();
    if size == asset.size && hash.eq_ignore_ascii_case(&asset.sha256) { Ok(()) } else { Err(io::Error::other("the file is not the one in the list")) }
}

/// The release that was loaded before and still waits to be installed.
pub fn waiting(folder: &Path) -> Option<Release> {
    system::tidy();
    let release: Release = serde_json::from_slice(&fs::read(folder.join("release.json")).ok()?).ok()?;
    let there = release.is_new() && release.asset().is_some_and(|a| folder.join(&a.name).metadata().is_ok_and(|m| m.len() == a.size));
    if !there {
        clear(folder);
    }
    there.then_some(release)
}

/// The folder holds nothing but updates.
pub fn clear(folder: &Path) {
    let _ = fs::remove_dir_all(folder);
}

/// What to do once the app has ended.
pub type Next = Option<Command>;

/// Puts a loaded release in place, or gets everything ready for that. Blocks.
pub fn install(folder: &Path, release: &Release) -> io::Result<Next> {
    let asset = release.asset().ok_or_else(|| io::Error::other("no file for this system"))?;
    let path = folder.join(&asset.name);
    let mut held = system::hold(&path)?;
    if let Err(e) = verify(&mut held, asset) {
        // Windows deletes no file that is still open.
        drop(held);
        clear(folder);
        return Err(e);
    }
    system::install(&path, held, asset)
}

/// A new version waits for the one that started it to end.
pub fn wait_for_old() {
    if let Some(id) = std::env::args().find_map(|a| a.strip_prefix("--after=")?.parse().ok()) {
        system::wait(id);
    }
}

#[cfg(windows)]
mod system {
    use super::*;
    use std::os::windows::{fs::OpenOptionsExt, process::CommandExt};
    use windows::{
        Win32::{
            Foundation::CloseHandle,
            System::{
                Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW},
                Threading::{CREATE_NO_WINDOW, OpenProcess, PROCESS_SYNCHRONIZE, WaitForSingleObject},
            },
        },
        core::w,
    };

    /// The folder of an installation, as the installer noted it.
    fn installed(root: HKEY) -> Option<PathBuf> {
        let key = w!(r"Software\Microsoft\Windows\CurrentVersion\Uninstall\{6F0E0E7C-6C0B-4E57-9C51-6E1F7B1B5A11}_is1");
        let mut text = [0_u16; 1024];
        let mut size = size_of_val(&text) as u32;
        let read = unsafe { RegGetValueW(root, key, w!("InstallLocation"), RRF_RT_REG_SZ, None, Some(text.as_mut_ptr().cast()), Some(&mut size)) };
        let end = text.iter().position(|c| *c == 0)?;
        read.is_ok().then(|| PathBuf::from(String::from_utf16_lossy(&text[..end])))
    }

    /// Whether the running app is the one installed there.
    fn is_ours(root: HKEY) -> bool {
        let own = std::env::current_exe().ok().and_then(|p| p.parent()?.canonicalize().ok());
        own.is_some() && installed(root).and_then(|p| p.canonicalize().ok()) == own
    }

    pub fn kind() -> &'static str {
        if is_ours(HKEY_CURRENT_USER) || is_ours(HKEY_LOCAL_MACHINE) { "windows" } else { "windows-portable" }
    }

    pub fn curl() -> PathBuf {
        // Never the folder of the app or PATH, where another program could wait under this name.
        PathBuf::from(std::env::var_os("SystemRoot").unwrap_or_else(|| r"C:\Windows".into())).join(r"System32\curl.exe")
    }

    pub fn quietly(command: &mut Command) {
        command.creation_flags(CREATE_NO_WINDOW.0);
    }

    /// Opens a file and keeps others from changing it.
    pub fn hold(path: &Path) -> io::Result<File> {
        const READ_ONLY_FOR_OTHERS: u32 = 1;
        File::options().read(true).share_mode(READ_ONLY_FOR_OTHERS).open(path)
    }

    pub fn install(path: &Path, held: File, _asset: &Asset) -> io::Result<Next> {
        if kind() == "windows" {
            // It closes this app, installs without a window and opens the new version.
            Command::new(path).arg("--update").arg(if is_ours(HKEY_CURRENT_USER) { "/CURRENTUSER" } else { "/ALLUSERS" }).spawn()?;
            return Ok(None);
        }
        // A running program cannot be written to, but it can be moved out of the way.
        let own = std::env::current_exe()?;
        let (new, old) = (own.with_extension("new"), own.with_extension("old"));
        fs::copy(path, &new)?;
        drop(held);
        let _ = fs::remove_file(&old);
        fs::rename(&own, &old)?;
        if let Err(e) = fs::rename(&new, &own) {
            let _ = fs::rename(&old, &own);
            return Err(e);
        }
        let mut next = Command::new(own);
        next.arg(format!("--after={}", std::process::id()));
        Ok(Some(next))
    }

    pub fn tidy() {
        if let Ok(own) = std::env::current_exe() {
            let _ = fs::remove_file(own.with_extension("old"));
        }
    }

    pub fn wait(id: u32) {
        unsafe {
            if let Ok(process) = OpenProcess(PROCESS_SYNCHRONIZE, false, id) {
                WaitForSingleObject(process, 15_000);
                let _ = CloseHandle(process);
            }
        }
    }
}

#[cfg(target_os = "macos")]
mod system {
    use super::*;

    pub fn kind() -> &'static str {
        "macos"
    }

    pub fn curl() -> PathBuf {
        "/usr/bin/curl".into()
    }

    pub fn quietly(_: &mut Command) {}

    pub fn hold(path: &Path) -> io::Result<File> {
        File::open(path)
    }

    fn run(command: &mut Command) -> io::Result<()> {
        let status = command.stdout(Stdio::null()).stderr(Stdio::null()).status()?;
        if status.success() { Ok(()) } else { Err(io::Error::other(format!("{command:?} ended with {status}"))) }
    }

    /// Lets go of the disk image however the work ends.
    struct Mounted(PathBuf);

    impl Drop for Mounted {
        fn drop(&mut self) {
            let _ = run(Command::new("/usr/bin/hdiutil").args(["detach", "-force"]).arg(&self.0));
        }
    }

    pub fn install(path: &Path, _held: File, _asset: &Asset) -> io::Result<Next> {
        let own = std::env::current_exe()?;
        let app = own.ancestors().nth(3).filter(|p| p.extension().is_some_and(|e| e == "app")).ok_or_else(|| io::Error::other("not in an app bundle"))?;
        let folder = app.parent().ok_or_else(|| io::Error::other("no folder"))?;
        let mount = path.with_extension("mounted");
        fs::create_dir_all(&mount)?;
        run(Command::new("/usr/bin/hdiutil").args(["attach", "-nobrowse", "-readonly", "-noautoopen", "-mountpoint"]).arg(&mount).arg(path))?;
        let mounted = Mounted(mount);
        // The new app is complete before it takes the place of the old one.
        let (new, old) = (folder.join(".new IngUn Browser.app"), folder.join(".old IngUn Browser.app"));
        for left in [&new, &old] {
            if left.exists() {
                fs::remove_dir_all(left)?;
            }
        }
        let source = mounted.0.join("Install IngUn Browser.app/Contents/Resources/IngUn Browser.app");
        let copied = run(Command::new("/usr/bin/ditto").arg(source).arg(&new)).and_then(|()| run(Command::new("/usr/bin/codesign").args(["--verify", "--strict"]).arg(&new)));
        if let Err(e) = copied {
            let _ = fs::remove_dir_all(&new);
            return Err(e);
        }
        fs::rename(app, &old)?;
        if let Err(e) = fs::rename(&new, app) {
            let _ = fs::rename(&old, app);
            return Err(e);
        }
        let _ = fs::remove_dir_all(old);
        let mut next = Command::new("/bin/sh");
        next.args(["-c", "while kill -0 $0 2>/dev/null; do sleep 0.2; done; exec /usr/bin/open \"$1\""]).arg(std::process::id().to_string()).arg(app);
        Ok(Some(next))
    }

    pub fn tidy() {}

    pub fn wait(_: u32) {}
}

/// A package is installed by the system's package manager, which asks for the password. The app from the archive replaces its own file.
#[cfg(target_os = "linux")]
mod system {
    use super::*;
    use std::{sync::LazyLock, time::Instant};

    /// The packages have a file next to the app that names their format.
    static FORMAT: LazyLock<String> = LazyLock::new(|| {
        let near = std::env::current_exe().ok().and_then(|own| fs::read_to_string(own.with_file_name("format")).ok());
        near.map(|f| f.trim().to_owned()).filter(|f| f == "deb" || f == "rpm").unwrap_or_else(|| "tar".into())
    });
    static KIND: LazyLock<String> = LazyLock::new(|| format!("linux-{}-{}", *FORMAT, std::env::consts::ARCH));

    pub fn kind() -> &'static str {
        &KIND
    }

    pub fn curl() -> PathBuf {
        "/usr/bin/curl".into()
    }

    pub fn quietly(_: &mut Command) {}

    pub fn hold(path: &Path) -> io::Result<File> {
        File::open(path)
    }

    fn run(command: &mut Command) -> io::Result<()> {
        let status = command.stdin(Stdio::null()).stdout(Stdio::null()).status()?;
        if status.success() { Ok(()) } else { Err(io::Error::other(format!("{command:?} ended with {status}"))) }
    }

    pub fn install(path: &Path, _held: File, asset: &Asset) -> io::Result<Next> {
        // Asked for first: once the file is replaced, the system gives another name.
        let own = std::env::current_exe()?;
        if *FORMAT == "tar" {
            let new = own.with_extension("new");
            let folder = path.with_extension("unpacked");
            let _ = fs::remove_dir_all(&folder);
            fs::create_dir_all(&folder)?;
            // The archive also has the menu entry and the icon, which stay as they are.
            let done = run(Command::new("tar").arg("-xzf").arg(path).arg("-C").arg(&folder).arg("ingun-browser/ingun-browser"))
                .and_then(|()| fs::copy(folder.join("ingun-browser/ingun-browser"), &new))
                .and_then(|_| fs::rename(&new, &own));
            let _ = fs::remove_dir_all(&folder);
            done.inspect_err(|_| drop(fs::remove_file(&new)))?;
        } else {
            // The helper runs as root. It makes a copy that only root can change and compares that with the sum.
            run(Command::new("pkexec").arg(own.with_file_name("update")).arg(path).arg(&asset.sha256))?;
        }
        let mut next = Command::new(own);
        next.arg(format!("--after={}", std::process::id()));
        Ok(Some(next))
    }

    pub fn tidy() {}

    pub fn wait(id: u32) {
        let (place, start) = (PathBuf::from(format!("/proc/{id}")), Instant::now());
        while place.exists() && start.elapsed() < Duration::from_secs(15) {
            std::thread::sleep(Duration::from_millis(100));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn release(version: &str, safe: &str) -> Release {
        Release { version: version.into(), safe: safe.into(), ..Release::default() }
    }

    #[test]
    fn versions_are_compared_by_number() {
        assert!(older("0.9.0", "0.10.0") && older("0.3.2", "1.0.0"));
        assert!(!older("1.0.0", "1.0.0") && !older("1.0.1", "1.0.0"));
        assert!(!older("0.3.2", "newest") && !older("0.3.2", "9.9") && !older("0.3.2", ""));
    }

    #[test]
    fn only_a_version_with_a_known_hole_must_update() {
        assert!(!release(VERSION, VERSION).is_new());
        assert!(release("99.0.0", VERSION).is_new() && !release("99.0.0", VERSION).is_urgent());
        assert!(release("99.0.1", "99.0.0").is_urgent());
        assert!(!release("0.0.1", "99.0.0").is_urgent(), "there must be something to update to");
    }

    #[test]
    fn a_file_name_cannot_leave_the_folder() {
        let with = |name: &str| {
            let asset = Asset { name: name.into(), size: 5, sha256: "0".repeat(64) };
            Release { files: [(system::kind().to_owned(), asset)].into(), ..Release::default() }.asset().is_some()
        };
        assert!(with("IngUn-Browser-Setup-x64.exe"));
        assert!(!with("../setup.exe") && !with(r"a\b.exe") && !with("") && !with("..") && !with("a b"));
    }

    #[test]
    fn a_changed_file_is_refused() {
        let path = std::env::temp_dir().join(format!("ingun-update-{}", std::process::id()));
        fs::write(&path, "hello").unwrap();
        let mut asset = Asset { name: "a".into(), size: 5, sha256: "2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824".into() };
        assert!(verify(&mut File::open(&path).unwrap(), &asset).is_ok());
        fs::write(&path, "hellO").unwrap();
        assert!(verify(&mut File::open(&path).unwrap(), &asset).is_err());
        fs::write(&path, "hello!").unwrap();
        assert!(verify(&mut File::open(&path).unwrap(), &asset).is_err());
        asset.sha256.clear();
        assert!(verify(&mut File::open(&path).unwrap(), &asset).is_err());
        let _ = fs::remove_file(path);
    }

    #[test]
    fn the_notes_belong_to_this_version() {
        let release: Release = serde_json::from_str(include_str!("../package/release.json")).unwrap();
        assert_eq!(release.version, VERSION);
        assert!(!older(&release.version, &release.safe));
        for lang in ["th", "en"] {
            assert!(release.notes[lang].as_array().is_some_and(|parts| !parts.is_empty()));
        }
    }
}
