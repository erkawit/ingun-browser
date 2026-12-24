//! The ad and tracker list, in the forms the system engines need.

#[cfg(not(windows))]
use serde_json::{Value, json};

pub fn domains() -> impl Iterator<Item = &'static str> {
    let list = include_str!("../../shared/blocklist.txt").lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    // The end-to-end test needs a blocked address that its own server answers.
    list.chain(cfg!(feature = "testing").then_some("localhost"))
}

/// The parts of addresses that gambling sites use, for the script that hides their advertisements.
pub fn gambling_words() -> String {
    let lines = include_str!("../../shared/gambling.txt").lines().filter(|l| !l.starts_with("//"));
    lines.flat_map(str::split_whitespace).collect::<Vec<_>>().join(" ")
}

/// WebKit content rules. The engine applies them itself, so they cost no work in the app.
#[cfg(not(windows))]
pub fn webkit_rules(allowed_sites: &[String]) -> String {
    let mut rules: Vec<Value> = domains()
        .map(|d| {
            json!({
                "trigger": {
                    "url-filter": format!("^[a-z]+://([^/]+\\.)?{}[:/]", d.replace('.', "\\.")),
                    "load-type": ["third-party"],
                },
                "action": { "type": "block" },
            })
        })
        .collect();
    if !allowed_sites.is_empty() {
        let sites: Vec<String> = allowed_sites.iter().map(|s| format!("*{s}")).collect();
        rules.push(json!({
            "trigger": { "url-filter": ".*", "if-domain": sites },
            "action": { "type": "ignore-previous-rules" },
        }));
    }
    Value::from(rules).to_string()
}

/// Whether `host` is `domain` or one of its subdomains.
pub fn within(host: &str, domain: &str) -> bool {
    host.strip_suffix(domain).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

/// The decision for engines that ask the app about each matching request.
#[cfg_attr(not(windows), allow(dead_code))]
pub fn should_block(request_host: &str, page_host: &str, allowed_sites: &[String]) -> bool {
    if allowed_sites.iter().any(|s| within(page_host, s)) {
        return false;
    }
    domains().any(|d| within(request_host, d) && !within(page_host, d))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn matching() {
        assert!(should_block("stats.g.doubleclick.net", "news.example", &[]));
        assert!(should_block("doubleclick.net", "news.example", &[]));
        assert!(!should_block("notdoubleclick.net", "news.example", &[]));
        assert!(!should_block("www.taboola.com", "taboola.com", &[]));
        assert!(!should_block("doubleclick.net", "www.news.example", &["news.example".into()]));
    }

    #[test]
    fn gambling_words_are_clean() {
        let words = gambling_words();
        assert!(words.split(' ').count() > 80);
        assert!(words.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b" -^$#".contains(&b)));
    }

    #[test]
    fn list_is_clean() {
        let all: Vec<_> = domains().collect();
        let mut unique = all.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(all.len(), unique.len());
        assert!(all.iter().all(|d| (d.contains('.') || cfg!(feature = "testing")) && d.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'.' || b == b'-')));
    }
}
