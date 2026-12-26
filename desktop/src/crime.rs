//! Sites known for scams, fraud and phishing. The list is made by `shared/crime.py`.
//!
//! It is searched where it lies in the program file, so only the few parts that a search touches use memory.

use crate::{address, antivirus};
use std::{cell::RefCell, collections::HashSet};
use url::{Host, Url};

const LIST: &[u8] = include_bytes!("../../shared/crime.bin");
/// Bytes of the hash that the list keeps.
const SIZE: usize = 5;

thread_local! {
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

/// Whether the browser has to stop before this address.
pub fn stops(url: &str) -> bool {
    if !address::is_web(url) {
        return false;
    }
    let Ok(url) = Url::parse(url) else { return false };
    let Some(Host::Domain(host)) = url.host() else { return false };
    is_known(host) && !ALLOWED.with_borrow(|a| a.contains(host))
}

pub fn allow(url: &str) {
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
        allow("https://crime.ingun.example/");
        assert!(!stops("https://crime.ingun.example/other"));
        assert!(stops("https://www.crime.ingun.example/"));
    }
}
