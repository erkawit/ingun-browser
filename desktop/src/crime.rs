//! Sites known for scams, fraud and phishing. The list is made by `shared/crime.py`.
//!
//! With IngUn Antivirus, sites are also scanned for signs that no list is needed for: the address before it is opened, and
//! the page once it is there. All of that happens on this computer.
//!
//! Gambling sites are known by parts of their names and by what their pages say, unless the user turned that off.
//!
//! The list is searched where it lies in the program file, so only the few parts that a search touches use memory.

use crate::{
    address, antivirus, block,
    lookalike::{Page, Reason},
};
use serde::Deserialize;
use serde_json::{Value, json};
use std::{
    cell::{Cell, RefCell},
    collections::HashSet,
};
use url::{Host, Url};

const LIST: &[u8] = include_bytes!("../../shared/crime.bin");
/// Bytes of the hash that the list keeps.
const SIZE: usize = 5;

thread_local! {
    /// Whether to ask before gambling sites.
    static GAMBLING: Cell<bool> = const { Cell::new(true) };
    /// Sites the user chose to open anyway, until the app closes.
    static ALLOWED: RefCell<HashSet<String>> = RefCell::default();
}

fn mark(host: &str) -> [u8; SIZE] {
    let hash = host.bytes().fold(0xcbf2_9ce4_8422_2325_u64, |h, b| (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3));
    std::array::from_fn(|i| hash.to_be_bytes()[i])
}

/// Whether the host or a site it belongs to is on the list, or on that of IngUn Antivirus.
fn is_known(host: &str) -> bool {
    let mut marks = Vec::new();
    let mut rest = host.trim_end_matches('.');
    while let Some((_, parent)) = rest.split_once('.') {
        marks.push(mark(rest));
        rest = parent;
    }
    let list = LIST.as_chunks::<SIZE>().0;
    marks.iter().any(|m| list.binary_search(m).is_ok()) || antivirus::lists(&marks)
}

/// What is wrong with a site.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Why {
    /// It is on a list, and protection is strict or not.
    Listed(bool),
    Odd(Reason),
    Gambling,
}

impl Why {
    /// For the page that explains it.
    pub fn to_json(&self) -> Value {
        let word = |word: &str| json!({ "why": word });
        match self {
            Self::Listed(strict) => json!({ "why": "listed", "strict": strict }),
            // "name.*" stands for the name with any ending.
            Self::Odd(Reason::Fake(name, site)) => json!({ "why": "fake", "name": name, "site": site.replace(".*", ".com") }),
            Self::Odd(Reason::Command) => word("command"),
            Self::Odd(Reason::Open) => word("open"),
            Self::Odd(Reason::Plain) => word("plain"),
            Self::Odd(Reason::Number) => word("number"),
            Self::Gambling => word("gambling"),
        }
    }
}

/// What is wrong with an address, if the browser has to stop before it.
pub fn why(url: &str) -> Option<Why> {
    if !address::is_web(url) {
        return None;
    }
    let url = Url::parse(url).ok()?;
    let host = url.host_str()?;
    if ALLOWED.with_borrow(|a| a.contains(host)) {
        return None;
    }
    let rules = antivirus::rules();
    if matches!(url.host(), Some(Host::Domain(_))) && is_known(host) {
        return Some(Why::Listed(rules.is_some_and(|r| r.strict)));
    }
    let odd = rules.and_then(|r| r.name(host)).map(Why::Odd);
    odd.or_else(|| (GAMBLING.get() && block::is_gambling(host)).then_some(Why::Gambling))
}

pub fn stops(url: &str) -> bool {
    why(url).is_some()
}

/// Whether to stop a page or a frame that is about to go to an address. The engines of macOS and Linux do not say which
/// of them it is. Advertisements in frames often lead to gambling sites, which must not cost the user the page around them,
/// so there the browser waits until the page itself has arrived.
pub fn stops_on_the_way(url: &str) -> bool {
    why(url).is_some_and(|why| cfg!(windows) || why != Why::Gambling)
}

pub fn avoid_gambling(on: bool) {
    GAMBLING.set(on);
}

/// Whether open pages have to be looked at.
pub fn scans() -> bool {
    GAMBLING.get() || antivirus::rules().is_some()
}

/// Looks at what an open page says about itself. Gives its address and what is wrong with it.
pub fn scan(answer: &str) -> Option<(String, Why)> {
    #[derive(Deserialize)]
    struct Answer {
        url: String,
        #[serde(default)]
        gambling: bool,
        #[serde(flatten)]
        page: Page,
    }
    // The engines give the text that the script returned as JSON.
    let Answer { url, gambling, page } = serde_json::from_str(&serde_json::from_str::<String>(answer).ok()?).ok()?;
    let whole = Url::parse(&url).ok().filter(|_| address::is_web(&url))?;
    // The server of the end-to-end test has no name, and stands for a site somewhere else.
    let host = if cfg!(feature = "testing") && whole.path().starts_with("/scan-") { "shop.example" } else { whole.host_str()? };
    if whole.host_str().is_some_and(|h| ALLOWED.with_borrow(|a| a.contains(h))) {
        return None;
    }
    let odd = antivirus::rules().and_then(|r| r.page(host, whole.scheme() == "https", &page)).map(Why::Odd);
    let why = odd.or_else(|| (gambling && GAMBLING.get()).then_some(Why::Gambling))?;
    Some((url, why))
}

/// Lets a site through until the app closes. With strict protection there is no way past the lists.
pub fn allow(url: &str) {
    if why(url) == Some(Why::Listed(true)) {
        return;
    }
    if let Some(host) = Url::parse(url).ok().and_then(|u| u.host_str().map(str::to_owned)) {
        ALLOWED.with_borrow_mut(|a| a.insert(host));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_is_sorted() {
        let (marks, rest) = LIST.as_chunks::<SIZE>();
        assert!(rest.is_empty() && marks.len() > 100_000);
        assert!(marks.is_sorted_by(|a, b| a < b));
    }

    #[test]
    fn stops_at_listed_sites_only() {
        assert!(stops("https://crime.ingun.example/login?x=1"));
        assert!(stops("http://www.CRIME.ingun.example:8080/"));
        for fine in ["https://ingun.example/", "https://notcrime.ingun.example/", "https://www.google.com/", "https://github.com/", "https://www.kasikornbank.com/", "https://www.coj.go.th/", "https://10.0.0.1/", "ingun:home"] {
            assert!(!stops(fine), "{fine}");
        }
        assert_eq!(why("https://www.ufa168.example/"), Some(Why::Gambling));
        avoid_gambling(false);
        assert!(!stops("https://www.ufa168.example/"));
        avoid_gambling(true);
        allow("https://www.ufa168.example/");
        assert!(!stops("https://www.ufa168.example/a"));
        allow("https://crime.ingun.example/");
        assert!(!stops("https://crime.ingun.example/other"));
        assert!(stops("https://www.crime.ingun.example/"));
    }
}
