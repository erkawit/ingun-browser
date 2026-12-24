//! The account: passwords and keys, encrypted in one file that never leaves this computer by itself.
//!
//! A random key encrypts the contents. Each way to unlock (the password, the recovery code, the
//! device) keeps its own encrypted copy of that key, so any of them opens the account and a password
//! change does not touch the contents. A backup is the same kind of file with bookmarks and settings
//! added. It opens with the password or the recovery code on any computer or phone. Android reads and
//! writes the same format in `Vault.java`.

use crate::store::{Bookmark, Settings, now};
use aes_gcm::{
    Aes256Gcm, Nonce,
    aead::{Aead, KeyInit, Payload},
};
use argon2::{Algorithm, Argon2, Params, Version};
use base64::{Engine, prelude::BASE64_STANDARD as BASE64};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs, io,
    path::{Path, PathBuf},
};
use zeroize::{Zeroize, Zeroizing};

pub const PASSWORD: &str = "password";
pub const RECOVERY: &str = "recovery";
pub const DEVICE: &str = "device";

/// 64 MiB for a moment per try, which makes guessing slow even with special hardware.
const MEMORY_KIB: u32 = if cfg!(test) { 64 } else { 64 * 1024 };
const ROUNDS: u32 = 3;
const DATA: &str = "ingun-data:1";
/// Without the letters that are easily misread.
const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";

pub type Key = Zeroizing<[u8; 32]>;

#[derive(Debug, PartialEq)]
pub enum Error {
    /// The password or code is wrong, or someone changed the file.
    Wrong,
    /// Not an account file, or one from a newer version.
    Format,
    System(String),
}

#[derive(Clone, Serialize, Deserialize)]
struct Slot {
    salt: String,
    m: u32,
    t: u32,
    p: u32,
    key: String,
}

/// What is on disk. Only the name can be read without unlocking.
#[derive(Clone, Serialize, Deserialize)]
pub struct Sealed {
    v: u32,
    pub name: String,
    keys: BTreeMap<String, Slot>,
    data: String,
}

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Entry {
    pub id: u64,
    /// login or key
    pub kind: String,
    /// The origin of a login, such as https://github.com. The name of a key.
    pub site: String,
    pub user: String,
    pub secret: String,
    pub note: String,
    pub changed: u64,
}

#[derive(Default, Serialize, Deserialize)]
pub struct Contents {
    #[serde(default)]
    pub entries: Vec<Entry>,
    /// Sites whose passwords the user does not want to save.
    #[serde(default)]
    pub never: Vec<String>,
    /// Only in backups.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub bookmarks: Vec<Bookmark>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub settings: Option<Settings>,
}

impl Drop for Contents {
    fn drop(&mut self) {
        self.entries.iter_mut().for_each(|e| e.secret.zeroize());
    }
}

fn random<const N: usize>() -> Result<[u8; N], Error> {
    let mut bytes = [0; N];
    getrandom::fill(&mut bytes).map_err(|e| Error::System(e.to_string()))?;
    Ok(bytes)
}

/// The result is the nonce followed by the encrypted text. `purpose` keeps parts from being swapped.
fn encrypt(key: &[u8; 32], purpose: &str, text: &[u8]) -> Result<String, Error> {
    let nonce = random::<12>()?;
    let cipher = Aes256Gcm::new(key.into());
    let sealed = cipher.encrypt(&Nonce::from(nonce), Payload { msg: text, aad: purpose.as_bytes() }).map_err(|_| Error::Format)?;
    Ok(BASE64.encode([&nonce[..], &sealed].concat()))
}

fn decrypt(key: &[u8; 32], purpose: &str, text: &str) -> Result<Zeroizing<Vec<u8>>, Error> {
    let bytes = BASE64.decode(text).map_err(|_| Error::Format)?;
    let (nonce, sealed) = bytes.split_first_chunk::<12>().ok_or(Error::Format)?;
    let cipher = Aes256Gcm::new(key.into());
    cipher.decrypt(&Nonce::from(*nonce), Payload { msg: sealed, aad: purpose.as_bytes() }).map(Zeroizing::new).map_err(|_| Error::Wrong)
}

impl Slot {
    fn stretch(&self, secret: &[u8]) -> Result<Key, Error> {
        // A changed file must not be able to use up the memory or hang the app.
        if self.m > 512 * 1024 || self.t > 20 || self.p > 8 {
            return Err(Error::Format);
        }
        let salt = BASE64.decode(&self.salt).map_err(|_| Error::Format)?;
        let params = Params::new(self.m, self.t, self.p, Some(32)).map_err(|_| Error::Format)?;
        let mut key = Key::default();
        Argon2::new(Algorithm::Argon2id, Version::V0x13, params).hash_password_into(secret, &salt, &mut key[..]).map_err(|_| Error::Format)?;
        Ok(key)
    }

    fn new(name: &str, secret: &[u8], key: &Key) -> Result<Self, Error> {
        let mut slot = Self { salt: BASE64.encode(random::<16>()?), m: MEMORY_KIB, t: ROUNDS, p: 1, key: String::new() };
        slot.key = encrypt(&*slot.stretch(secret)?, &format!("ingun-key:{name}"), &key[..])?;
        Ok(slot)
    }

    fn open(&self, name: &str, secret: &[u8]) -> Result<Key, Error> {
        let bytes = decrypt(&*self.stretch(secret)?, &format!("ingun-key:{name}"), &self.key)?;
        Ok(Zeroizing::new(bytes[..].try_into().map_err(|_| Error::Format)?))
    }
}

/// 160 random bits, which nobody can guess, in groups that are easy to copy by hand.
pub fn new_code() -> Result<Zeroizing<String>, Error> {
    let bytes = Zeroizing::new(random::<32>()?);
    let letters: Vec<char> = bytes.iter().map(|b| char::from(ALPHABET[usize::from(b % 32)])).collect();
    Ok(Zeroizing::new(letters.chunks(4).map(|c| c.iter().collect::<String>()).collect::<Vec<_>>().join("-")))
}

fn plain_code(code: &str) -> Zeroizing<String> {
    let letters = code.chars().filter(char::is_ascii_alphanumeric).map(|c| match c.to_ascii_uppercase() {
        'O' => '0',
        'I' | 'L' => '1',
        c => c,
    });
    Zeroizing::new(letters.collect())
}

impl Sealed {
    pub fn create(name: &str, password: &str, code: &str, contents: &Contents) -> Result<(Self, Key), Error> {
        let key = Zeroizing::new(random::<32>()?);
        let mut sealed = Self { v: 1, name: name.into(), keys: BTreeMap::new(), data: String::new() };
        sealed.set_secret(PASSWORD, password, &key)?;
        sealed.set_secret(RECOVERY, code, &key)?;
        sealed.seal(&key, contents)?;
        Ok((sealed, key))
    }

    /// Replaces the password, the recovery code or the device's secret.
    pub fn set_secret(&mut self, slot: &str, secret: &str, key: &Key) -> Result<(), Error> {
        let secret = if slot == RECOVERY { plain_code(secret) } else { Zeroizing::new(secret.to_owned()) };
        self.keys.insert(slot.into(), Slot::new(slot, secret.as_bytes(), key)?);
        Ok(())
    }

        pub fn remove_secret(&mut self, slot: &str) {
        self.keys.remove(slot);
    }

    /// Takes over one way to unlock from a copy of this account.
    pub fn copy_secret(&mut self, slot: &str, from: &Self) {
        if let Some(found) = from.keys.get(slot) {
            self.keys.insert(slot.into(), found.clone());
        }
    }

    pub fn has_secret(&self, slot: &str) -> bool {
        self.keys.contains_key(slot)
    }

    pub fn open(&self, slot: &str, secret: &str) -> Result<(Key, Contents), Error> {
        let secret = if slot == RECOVERY { plain_code(secret) } else { Zeroizing::new(secret.to_owned()) };
        let key = self.keys.get(slot).ok_or(Error::Wrong)?.open(slot, secret.as_bytes())?;
        let contents = serde_json::from_slice(&decrypt(&key, DATA, &self.data)?).map_err(|_| Error::Format)?;
        Ok((key, contents))
    }

    pub fn seal(&mut self, key: &Key, contents: &Contents) -> Result<(), Error> {
        let text = Zeroizing::new(serde_json::to_vec(contents).map_err(|_| Error::Format)?);
        self.data = encrypt(key, DATA, &text)?;
        Ok(())
    }

    /// The same account with other contents, for a backup. The device's secret stays here.
    pub fn backup(&self, key: &Key, contents: &Contents) -> Result<Self, Error> {
        let mut copy = self.clone();
        copy.keys.remove(DEVICE);
        copy.seal(key, contents)?;
        Ok(copy)
    }

    pub fn read(path: &Path) -> Result<Self, Error> {
        if fs::metadata(path).map_err(|e| Error::System(e.to_string()))?.len() > 50 << 20 {
            return Err(Error::Format);
        }
        Self::parse(&fs::read(path).map_err(|e| Error::System(e.to_string()))?)
    }

    pub fn parse(text: &[u8]) -> Result<Self, Error> {
        serde_json::from_slice::<Self>(text).ok().filter(|s| s.v == 1).ok_or(Error::Format)
    }

    /// Replaces the file in one step, so a crash leaves either the old or the new one.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        use io::Write;
        let temp = PathBuf::from(format!("{}.tmp", path.display()));
        let mut options = fs::OpenOptions::new();
        options.write(true).create(true).truncate(true);
        #[cfg(unix)]
        std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
        let mut file = options.open(&temp)?;
        file.write_all(&serde_json::to_vec(self)?)?;
        file.sync_all()?;
        drop(file);
        fs::rename(temp, path)
    }
}

/// The part of an address that decides which logins fit: scheme, host and port.
pub fn origin(url: &str) -> Option<String> {
    let url = url::Url::parse(url).ok()?;
    matches!(url.scheme(), "http" | "https").then(|| url.origin().ascii_serialization())
}

/// Whether a saved login may be offered on a page. Only `www.` may differ.
pub fn fits(saved: &str, page: &str) -> bool {
    let bare = |origin: &str| origin.replacen("://www.", "://", 1);
    bare(saved) == bare(page)
}

impl Contents {
    pub fn logins<'a>(&'a self, page: &'a str) -> impl Iterator<Item = &'a Entry> {
        self.entries.iter().filter(move |e| e.kind == "login" && fits(&e.site, page))
    }

    pub fn has(&self, entry: &Entry) -> bool {
        self.logins(&entry.site).any(|e| e.user == entry.user && e.secret == entry.secret)
    }

    /// Adds an entry, or changes the one with the same id or, for a login, the same site and user.
    pub fn put(&mut self, mut entry: Entry) {
        entry.changed = now();
        let same = |e: &&mut Entry| {
            if entry.id != 0 { e.id == entry.id } else { entry.kind == "login" && e.kind == "login" && e.user == entry.user && fits(&e.site, &entry.site) }
        };
        if let Some(old) = self.entries.iter_mut().find(same) {
            entry.id = old.id;
            old.secret.zeroize();
            *old = entry;
        } else {
            entry.id = self.entries.iter().map(|e| e.id).max().unwrap_or(0) + 1;
            self.entries.push(entry);
        }
    }
}

/// Reads the password files that Chrome, Edge, Firefox, Safari and most managers export.
pub fn read_csv(text: &str) -> Vec<Entry> {
    let mut rows = csv_rows(text.trim_start_matches('\u{feff}')).into_iter();
    let Some(head) = rows.next() else { return Vec::new() };
    let head: Vec<String> = head.iter().map(|h| h.trim().to_lowercase()).collect();
    let column = |names: &[&str]| names.iter().find_map(|n| head.iter().position(|h| h == n));
    let url = column(&["url", "login_uri", "website", "origin", "login url"]);
    let user = column(&["username", "login_username", "user", "email", "login name"]);
    let secret = column(&["password", "login_password"]);
    let note = column(&["note", "notes"]);
    let (Some(url), Some(secret)) = (url, secret) else { return Vec::new() };
    rows.filter_map(|mut row| {
        let mut take = |column: Option<usize>| column.and_then(|c| row.get_mut(c)).map(std::mem::take).unwrap_or_default();
        let entry = Entry {
            kind: "login".into(),
            site: origin(&take(Some(url)))?,
            user: take(user),
            secret: take(Some(secret)),
            note: take(note),
            ..Entry::default()
        };
        (!entry.secret.is_empty()).then_some(entry)
    })
    .collect()
}

fn csv_rows(text: &str) -> Vec<Vec<String>> {
    let (mut rows, mut row, mut field, mut quoted) = (Vec::new(), Vec::new(), String::new(), false);
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '"' if quoted && chars.peek() == Some(&'"') => {
                chars.next();
                field.push('"');
            }
            '"' => quoted = !quoted,
            ',' if !quoted => row.push(std::mem::take(&mut field)),
            '\r' if !quoted => {}
            '\n' if !quoted => {
                row.push(std::mem::take(&mut field));
                rows.push(std::mem::take(&mut row));
            }
            c => field.push(c),
        }
    }
    if !field.is_empty() || !row.is_empty() {
        row.push(field);
        rows.push(row);
    }
    rows
}

#[cfg(test)]
mod tests {
    use super::*;

    fn login(site: &str, user: &str, secret: &str) -> Entry {
        Entry { kind: "login".into(), site: site.into(), user: user.into(), secret: secret.into(), ..Entry::default() }
    }

    #[test]
    fn password_and_code_open_the_account_and_nothing_else_does() {
        let mut contents = Contents::default();
        contents.put(login("https://github.com", "แมว", "s3cret-value"));
        let code = new_code().unwrap();
        assert_eq!(code.len(), 39);
        let (sealed, key) = Sealed::create("PlayCH", "correct horse", &code, &contents).unwrap();
        let text = serde_json::to_string(&sealed).unwrap();
        assert!(!text.contains("s3cret") && !text.contains("github"), "the file must not show what is inside");
        let sealed: Sealed = serde_json::from_str(&text).unwrap();
        assert_eq!(sealed.open(PASSWORD, "correct horse").unwrap().1.entries[0].secret, "s3cret-value");
        assert_eq!(sealed.open(RECOVERY, &code.to_lowercase().replace('-', " ")).unwrap().1.entries.len(), 1);
        assert_eq!(sealed.open(PASSWORD, "wrong horse").err(), Some(Error::Wrong));
        assert_eq!(sealed.open(RECOVERY, "correct horse").err(), Some(Error::Wrong));

        // A backup taken before a password change still opens with the old password.
        let mut changed = sealed.clone();
        changed.set_secret(PASSWORD, "new password", &key).unwrap();
        assert!(changed.open(PASSWORD, "correct horse").is_err());
        assert!(changed.open(PASSWORD, "new password").is_ok() && changed.open(RECOVERY, &code).is_ok());
        assert!(sealed.open(PASSWORD, "correct horse").is_ok());
    }

    #[test]
    fn changed_files_are_refused() {
        let (sealed, _) = Sealed::create("a", "password", "CODE", &Contents::default()).unwrap();
        let mut data = BASE64.decode(&sealed.data).unwrap();
        *data.last_mut().unwrap() ^= 1;
        assert_eq!(Sealed { data: BASE64.encode(data), ..sealed.clone() }.open(PASSWORD, "password").err(), Some(Error::Wrong));
        let mut swapped = sealed.clone();
        let slot = swapped.keys[PASSWORD].clone();
        swapped.keys.insert(RECOVERY.into(), slot);
        assert!(swapped.open(RECOVERY, "PASSWORD").is_err());
        let mut heavy = sealed;
        heavy.keys.get_mut(PASSWORD).unwrap().m = u32::MAX;
        assert_eq!(heavy.open(PASSWORD, "password").err(), Some(Error::Format));
    }

    #[test]
    fn logins_only_fit_their_own_site() {
        let page = origin("https://github.com/login?x=1").unwrap();
        assert!(fits("https://github.com", &page) && fits("https://www.github.com", &page));
        for other in ["http://github.com", "https://gist.github.com", "https://github.com:8443", "https://github.com.evil.example", "https://evilgithub.com"] {
            assert!(!fits(other, &page), "{other}");
        }
        assert_eq!(origin("file:///etc/passwd"), None);
        let mut contents = Contents::default();
        contents.put(login("https://github.com", "a", "1"));
        contents.put(login("https://github.com", "a", "2"));
        contents.put(login("https://github.com", "b", "3"));
        assert_eq!(contents.logins(&page).map(|e| e.secret.as_str()).collect::<Vec<_>>(), ["2", "3"]);
    }

    #[test]
    fn csv_files_of_other_browsers() {
        let chrome = "\u{feff}name,url,username,password,note\r\nGitHub,https://github.com/login,me,\"a,\"\"b\"\"\",\"two\nlines\"\r\nempty,https://a.example,me,,\r\n";
        let found = read_csv(chrome);
        assert_eq!(found.len(), 1);
        assert_eq!((found[0].site.as_str(), found[0].secret.as_str(), found[0].note.as_str()), ("https://github.com", "a,\"b\"", "two\nlines"));
        assert_eq!(read_csv("\"url\",\"username\",\"password\",\"httpRealm\"\n\"https://b.example\",\"u\",\"p\",\"\"")[0].user, "u");
        assert_eq!(read_csv("Title,URL,Username,Password,Notes,OTPAuth\nB,https://b.example/,u,p,,")[0].secret, "p");
        assert!(read_csv("not,a,password file\n1,2,3").is_empty());
    }

    /// Android's `VaultTest` opens this same text, so both sides keep to one format.
    #[test]
    fn known_file_opens() {
        let sealed: Sealed = serde_json::from_str(include_str!("../../shared/vault-sample.json")).unwrap();
        let (_, contents) = sealed.open(PASSWORD, "sample รหัสผ่าน").unwrap();
        assert_eq!(contents.entries[0].secret, "ความลับ-1");
        assert!(sealed.open(RECOVERY, "0123-4567-89ab-cdef-ghjk-mnpq-rstv-wxyz").is_ok());
    }

    /// Makes the file above: cargo test sample -- --ignored
    #[test]
    #[ignore]
    fn write_sample() {
        let mut contents = Contents::default();
        contents.put(login("https://sample.example", "แมว", "ความลับ-1"));
        let (sealed, _) = Sealed::create("ตัวอย่าง", "sample รหัสผ่าน", "0123-4567-89AB-CDEF-GHJK-MNPQ-RSTV-WXYZ", &contents).unwrap();
        sealed.write(Path::new("../shared/vault-sample.json")).unwrap();
    }
}
