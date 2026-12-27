//! Whether a site only pretends to be a known one, or a page asks for something in a way that honest pages do not.
//! This catches sites that no list knows yet. The names come from `intel/web.json` of IngUn Antivirus.
//!
//! The same file is in IngUn Browser and in IngUn Antivirus, and `Lookalike.java` in both decides the same way.
//! `lookalike.json` has the cases that all of them are tested with. Nothing here goes online.

use serde::Deserialize;

/// A site that others pretend to be.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Brand {
    pub name: String,
    /// What its addresses are known by.
    pub words: Vec<String>,
    /// What the titles of its own pages begin with.
    pub titles: Vec<String>,
    /// Its real sites. `name.*` stands for the name with any ending.
    pub sites: Vec<String>,
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Rules {
    pub strict: bool,
    pub brands: Vec<Brand>,
    /// Words that deceivers add to a name, such as "login".
    pub lures: Vec<String>,
    /// Where anybody can have a site under a name of their choice.
    pub hosts: Vec<String>,
    /// Endings that cost next to nothing and are mostly used for deceit.
    pub endings: Vec<String>,
    /// Services that show other sites, or carry their names for good reasons.
    pub fine: Vec<String>,
}

/// What a page says about itself, from `page.js` of the browser.
#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct Page {
    pub title: String,
    /// It has a field for a password that can be seen.
    pub password: bool,
    /// The same for the number of a card.
    pub card: bool,
    /// It tells the visitor to paste a command into the system.
    pub command: bool,
}

/// Why a site is stopped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reason {
    /// It pretends to be this one. The second text is the real address.
    Fake(String, String),
    /// It wants the visitor to run a command.
    Command,
    /// It asks for a password or a card without encryption.
    Open,
    /// Strict: no encryption at all.
    Plain,
    /// Strict: only a number instead of a name.
    Number,
}

fn within(host: &str, site: &str) -> bool {
    host.strip_suffix(site).is_some_and(|rest| rest.is_empty() || rest.ends_with('.'))
}

/// The part of a name that somebody registered, and what comes before it.
fn split<'a>(host: &'a str, rules: &Rules) -> (&'a str, &'a str, bool) {
    let suffix = rules.hosts.iter().find(|h| host.len() > h.len() && within(host, h));
    let ending = suffix.map_or_else(
        || {
            let last = host.rsplit('.').next().unwrap_or_default();
            let before = host.rsplit('.').nth(1).unwrap_or_default();
            let double = last.len() == 2 && matches!(before, "co" | "com" | "net" | "org" | "ac" | "go" | "or" | "in" | "mi" | "gov" | "edu" | "ne" | "gob" | "gouv");
            if double { last.len() + before.len() + 1 } else { last.len() }
        },
        String::len,
    );
    let rest = host[..host.len() - ending].trim_end_matches('.');
    let start = rest.rfind('.').map_or(0, |dot| dot + 1);
    (&rest[start..], &rest[..start.saturating_sub(1)], suffix.is_some())
}

/// Letters that look like those of plain English.
const TWINS: &[(&str, char)] = &[
    ("аàáâãäåāăąɑα", 'a'), ("ьƅЬ", 'b'), ("сçćčϲ", 'c'), ("ԁďđ", 'd'), ("еèéêëēĕėęěҽ", 'e'), ("ƒ", 'f'), ("ɡĝğġģ", 'g'), ("һĥħ", 'h'),
    ("іìíîïīĭįıι1", 'i'), ("јĵ", 'j'), ("кķκ", 'k'), ("ӏĺļľŀłl", 'l'), ("мṃ", 'm'), ("пñńņňո", 'n'), ("оòóôõöøōŏőοσօ0", 'o'), ("рρþ", 'p'), ("ԛ", 'q'),
    ("гŕŗř", 'r'), ("ѕśŝşšș5", 's'), ("тţťŧτț", 't'), ("υùúûüũūŭůűųս", 'u'), ("ѵν", 'v'), ("ԝŵω", 'w'), ("хχ", 'x'), ("уýÿŷγ", 'y'), ("ᴢźżž", 'z'),
];

/// How a name looks at a glance. "l", "i" and "1" are one letter there.
fn glance(name: &str) -> String {
    let plain: String = name.chars().filter(|c| *c != '-').map(|c| TWINS.iter().find(|(all, _)| all.contains(c)).map_or(c, |(_, plain)| *plain)).collect();
    plain.replace("rn", "m").replace("vv", "w").replace('l', "i")
}

/// Whether one letter was changed, left out, doubled or swapped with the next.
fn is_slip(name: &str, word: &str) -> bool {
    let (a, b): (Vec<char>, Vec<char>) = (name.chars().collect(), word.chars().collect());
    let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let (a, b) = (&a[same..], &b[same..]);
    match (a.len(), b.len()) {
        (0, 0) => false,
        (x, y) if x == y => a[1..] == b[1..] || x > 1 && a[0] == b[1] && a[1] == b[0] && a[2..] == b[2..],
        (x, y) if x == y + 1 => a[1..] == *b,
        (x, y) if x + 1 == y => *a == b[1..],
        _ => false,
    }
}

impl Rules {
    fn is_real(&self, brand: &Brand, host: &str) -> bool {
        self.is_one(&brand.sites, host)
    }

    fn is_one(&self, sites: &[String], host: &str) -> bool {
        let own = split(host, self).0;
        sites.iter().any(|s| s.strip_suffix(".*").map_or_else(|| within(host, s), |name| own == name))
    }

    /// Whether a name puts a known word to use for deceit.
    fn borrows(&self, label: &str, word: &str, any: bool) -> bool {
        // "login", "24", "login24"
        let lure = |part: &str| {
            let word = part.trim_matches(|c: char| c.is_ascii_digit());
            !part.is_empty() && word.is_empty() || self.lures.iter().any(|l| l == word)
        };
        let parts: Vec<&str> = label.split('-').collect();
        if parts.contains(&word) && parts.len() > 1 {
            return any || word.len() > 7 && parts.last() == Some(&word) || parts.iter().any(|p| lure(p));
        }
        // Without a hyphen only longer words count, because short ones are part of many others.
        let joined = |rest: Option<&str>| rest.is_some_and(|r| r.len() > 1 && (any && word.len() > 5 || lure(r.trim_matches('-'))));
        word.len() > 4 && (joined(label.strip_prefix(word)) || joined(label.strip_suffix(word)))
    }

    /// Looks at the name of a site before it is opened.
    pub fn name(&self, host: &str) -> Option<Reason> {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        if let Ok(ip) = host.parse::<std::net::Ipv4Addr>() {
            return (self.strict && !is_near(ip)).then_some(Reason::Number);
        }
        if !host.contains('.') || self.is_one(&self.fine, &host) || self.brands.iter().any(|b| self.is_real(b, &host)) {
            return None;
        }
        let (shown, _) = idna::domain_to_unicode(&host);
        let (own, before, free) = split(&shown, self);
        let cheap = self.endings.iter().any(|e| shown.rsplit('.').next() == Some(e));
        let look = glance(own);
        let school = shown.split('.').rev().nth(1) == Some("ac");
        self.brands.iter().find(|brand| {
            // A whole real address at the front, such as "bank.com.example.top" or "bank.com-example.top".
            let front = !school && brand.sites.iter().filter(|s| s.contains('.') && !s.ends_with('*')).any(|site| {
                shown.match_indices(site.as_str()).any(|(at, _)| {
                    let rest = &shown[at + site.len()..];
                    (at == 0 || shown[..at].ends_with(['.', '-'])) && (rest.starts_with('-') || rest.starts_with('.') && rest.len() > 4)
                })
            });
            front || brand.words.iter().any(|word| {
                let twin = own != word && word.len() > 4 && look.len().abs_diff(word.len()) < 3 && look == glance(word);
                let same = own == word && word.len() > 4 && (self.strict || cheap || free);
                let slip = self.strict && word.len() > 7 && is_slip(own, word);
                twin || same || slip || self.borrows(own, word, self.strict && (cheap || free || word.len() > 7))
                    || (self.strict || cheap) && before.split('.').any(|label| self.borrows(label, word, false) || cheap && word.len() > 4 && label == word)
            })
        }).map(|brand| self.fake(brand))
    }

    fn fake(&self, brand: &Brand) -> Reason {
        Reason::Fake(brand.name.clone(), brand.sites.first().cloned().unwrap_or_default())
    }

    /// Looks at a page that is open.
    pub fn page(&self, host: &str, encrypted: bool, page: &Page) -> Option<Reason> {
        let host = host.trim_end_matches('.').to_ascii_lowercase();
        let near = !host.contains('.') || [".local", ".localhost", ".lan", ".home", ".internal", ".home.arpa"].iter().any(|e| host.ends_with(e)) || host.parse().is_ok_and(is_near) || host.starts_with('[');
        if near {
            return None;
        }
        if page.command {
            return Some(Reason::Command);
        }
        let asks = page.password || page.card;
        if asks && !self.is_one(&self.fine, &host) && !self.brands.iter().any(|b| self.is_real(b, &host)) {
            let title = page.title.trim().to_lowercase();
            let (_, _, free) = split(&host, self);
            let odd = self.strict || free || host.parse::<std::net::Ipv4Addr>().is_ok() || self.endings.iter().any(|e| host.rsplit('.').next() == Some(e));
            let named = |brand: &&Brand| {
                brand.titles.iter().any(|name| title.strip_prefix(name.as_str()).is_some_and(|rest| rest.is_empty() || odd && !rest.starts_with(char::is_alphanumeric)))
                    || odd && brand.titles.iter().any(|name| title.strip_suffix(name.as_str()).is_some_and(|rest| rest.trim_end().ends_with(['-', '|', '–', '·', ':'])))
            };
            if let Some(brand) = self.brands.iter().find(named) {
                return Some(self.fake(brand));
            }
        }
        match encrypted {
            true => None,
            false if asks => Some(Reason::Open),
            false => self.strict.then_some(Reason::Plain),
        }
    }
}

/// Addresses of the own network, such as that of a router.
fn is_near(ip: std::net::Ipv4Addr) -> bool {
    ip.is_private() || ip.is_loopback() || ip.is_link_local() || ip.is_unspecified()
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;

    fn word(reason: Option<Reason>) -> String {
        match reason {
            None => String::new(),
            Some(Reason::Fake(_, site)) => site,
            Some(Reason::Command) => "command".into(),
            Some(Reason::Open) => "open".into(),
            Some(Reason::Plain) => "plain".into(),
            Some(Reason::Number) => "number".into(),
        }
    }

    #[test]
    fn decides_as_agreed() {
        let cases: Value = serde_json::from_str(include_str!("../../shared/lookalike.json")).unwrap();
        let mut rules: Rules = serde_json::from_value(cases["rules"].clone()).unwrap();
        let text = |case: &Value, i: usize| case[i].as_str().unwrap().to_owned();
        for case in cases["names"].as_array().unwrap() {
            rules.strict = text(case, 0) == "strict";
            assert_eq!(word(rules.name(&text(case, 1))), text(case, 2), "{case}");
        }
        for case in cases["pages"].as_array().unwrap() {
            rules.strict = text(case, 0) == "strict";
            let (scheme, host) = (text(case, 1).split("://").next().unwrap().to_owned(), text(case, 1).split("://").nth(1).unwrap().to_owned());
            let has = |what: &str| case[2] == what;
            let page = Page { title: text(case, 3), password: has("password"), card: has("card"), command: has("command") };
            assert_eq!(word(rules.page(&host, scheme == "https", &page)), text(case, 4), "{case}");
        }
    }
}
