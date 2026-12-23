//! Regex-based entity extraction and type detection.

use regex::Regex;
use std::collections::HashSet;
use std::sync::OnceLock;

macro_rules! re {
    ($name:ident, $pat:expr) => {
        pub fn $name() -> &'static Regex {
            static R: OnceLock<Regex> = OnceLock::new();
            R.get_or_init(|| Regex::new($pat).unwrap())
        }
    };
}

re!(
    email_re,
    r"(?i)\b[a-z0-9][a-z0-9._%+-]{0,63}@[a-z0-9](?:[a-z0-9-]*[a-z0-9])?(?:\.[a-z0-9](?:[a-z0-9-]*[a-z0-9])?)*\.[a-z]{2,24}\b"
);
re!(
    ipv4_re,
    r"\b(?:(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\.){3}(?:25[0-5]|2[0-4]\d|1\d\d|[1-9]?\d)\b"
);
re!(ipv6_re, r"(?i)\b[0-9a-f]{0,4}(?::[0-9a-f]{0,4}){2,7}\b");
re!(url_re, r#"(?i)\bhttps?://[^\s"'<>()\[\]{}|\\^`]+"#);
re!(
    domain_re,
    r"(?i)\b(?:[a-z0-9](?:[a-z0-9-]{0,61}[a-z0-9])?\.)+[a-z]{2,24}\b"
);
re!(
    phone_re,
    r"\+\d{1,3}[\s.-]?\(?\d{1,4}\)?(?:[\s.-]?\d{2,5}){2,5}"
);
re!(
    hash_re,
    r"\b(?:[a-fA-F0-9]{64}|[a-fA-F0-9]{40}|[a-fA-F0-9]{32})\b"
);
re!(
    btc_re,
    r"\b(?:bc1[a-z0-9]{25,62}|[13][a-km-zA-HJ-NP-Z1-9]{25,34})\b"
);
re!(eth_re, r"\b0x[a-fA-F0-9]{40}\b");
re!(cve_re, r"(?i)\bCVE-\d{4}-\d{4,7}\b");
re!(hashtag_re, r"(?:^|\s)#([A-Za-z][A-Za-z0-9_]{1,50})");

const BAD_TLDS: &[&str] = &[
    "png", "jpg", "jpeg", "gif", "svg", "webp", "ico", "js", "css", "json", "xml", "php", "html",
    "htm", "asp", "aspx", "jsp", "txt", "pdf", "zip", "gz", "map", "woff", "woff2", "ttf", "eot",
    "mp4", "mp3", "exe", "dll", "py", "rs", "md", "yml", "yaml", "toml", "ini", "log", "csv",
    "min", "bmp", "tif", "tiff", "avif", "mov", "avi", "doc", "docx", "xls", "xlsx", "ppt", "tmp",
];

fn dedupe(v: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = HashSet::new();
    v.filter(|x| seen.insert(x.to_lowercase())).collect()
}

pub fn emails(t: &str) -> Vec<String> {
    dedupe(
        email_re()
            .find_iter(t)
            .map(|m| m.as_str().to_lowercase())
            .filter(|e| {
                let tld = e.rsplit('.').next().unwrap_or("");
                !BAD_TLDS.contains(&tld) && !e.contains("@2x") && !e.contains("@3x")
            }),
    )
}

pub fn ipv4s(t: &str) -> Vec<String> {
    dedupe(ipv4_re().find_iter(t).map(|m| m.as_str().to_string()))
}

pub fn ipv6s(t: &str) -> Vec<String> {
    dedupe(
        ipv6_re()
            .find_iter(t)
            .map(|m| m.as_str().to_string())
            .filter(|s| s.matches(':').count() >= 2 && s.len() >= 6)
            .filter(|s| s.parse::<std::net::Ipv6Addr>().is_ok()),
    )
}

pub fn urls(t: &str) -> Vec<String> {
    dedupe(url_re().find_iter(t).map(|m| {
        m.as_str()
            .trim_end_matches(['.', ',', ';', ':', '!', '?'])
            .to_string()
    }))
}

pub fn valid_domain(d: &str) -> bool {
    let d = d.trim_end_matches('.');
    if !d.contains('.') || d.len() > 253 {
        return false;
    }
    let tld = d.rsplit('.').next().unwrap_or("").to_lowercase();
    if BAD_TLDS.contains(&tld.as_str()) || tld.chars().any(|c| !c.is_ascii_alphabetic()) {
        return false;
    }
    !d.split('.').all(|l| l.chars().all(|c| c.is_ascii_digit()))
}

pub fn domains(t: &str) -> Vec<String> {
    dedupe(
        domain_re()
            .find_iter(t)
            .map(|m| m.as_str().to_lowercase())
            .filter(|d| valid_domain(d)),
    )
}

pub fn phones(t: &str) -> Vec<String> {
    dedupe(
        phone_re()
            .find_iter(t)
            .map(|m| m.as_str().trim().to_string())
            .filter(|p| {
                let n = p.chars().filter(|c| c.is_ascii_digit()).count();
                (8..=15).contains(&n)
            }),
    )
}

pub fn hashes(t: &str) -> Vec<String> {
    dedupe(hash_re().find_iter(t).map(|m| m.as_str().to_lowercase()))
}

pub fn wallets(t: &str) -> Vec<String> {
    let mut v: Vec<String> = btc_re()
        .find_iter(t)
        .map(|m| m.as_str().to_string())
        .collect();
    v.extend(eth_re().find_iter(t).map(|m| m.as_str().to_string()));
    dedupe(v.into_iter())
}

pub fn cves(t: &str) -> Vec<String> {
    dedupe(cve_re().find_iter(t).map(|m| m.as_str().to_uppercase()))
}

pub fn hashtags(t: &str) -> Vec<String> {
    dedupe(hashtag_re().captures_iter(t).map(|c| format!("#{}", &c[1])))
}

const MULTI_SUFFIX: &[&str] = &[
    "co.uk",
    "org.uk",
    "ac.uk",
    "gov.uk",
    "ltd.uk",
    "plc.uk",
    "me.uk",
    "com.au",
    "net.au",
    "org.au",
    "edu.au",
    "gov.au",
    "co.in",
    "net.in",
    "org.in",
    "gov.in",
    "ac.in",
    "co.jp",
    "ne.jp",
    "or.jp",
    "ac.jp",
    "co.nz",
    "org.nz",
    "com.br",
    "net.br",
    "org.br",
    "gov.br",
    "com.cn",
    "net.cn",
    "org.cn",
    "gov.cn",
    "com.mx",
    "gob.mx",
    "co.za",
    "org.za",
    "com.tr",
    "gov.tr",
    "com.sg",
    "edu.sg",
    "com.hk",
    "co.kr",
    "or.kr",
    "com.ar",
    "com.tw",
    "co.id",
    "com.my",
    "com.ph",
    "com.vn",
    "com.pk",
    "com.ng",
    "com.eg",
    "com.sa",
    "co.il",
    "org.il",
    "ac.il",
    "com.ua",
    "com.pl",
    "com.co",
    "com.pe",
    "com.ec",
    "com.bd",
    "com.np",
    "co.th",
    "in.th",
    "ac.th",
    "github.io",
    "gitlab.io",
    "herokuapp.com",
    "netlify.app",
    "vercel.app",
    "pages.dev",
    "blogspot.com",
    "azurewebsites.net",
    "cloudfront.net",
    "amazonaws.com",
];

/// The registrable domain ("eTLD+1") for a host name.
pub fn registrable(host: &str) -> String {
    let h = host.trim().trim_end_matches('.').to_lowercase();
    let labels: Vec<&str> = h.split('.').collect();
    if labels.len() <= 2 {
        return h;
    }
    let last2 = labels[labels.len() - 2..].join(".");
    if MULTI_SUFFIX.contains(&last2.as_str()) {
        labels[labels.len() - 3..].join(".")
    } else {
        last2
    }
}

/// Host name for entity types that carry one.
pub fn host_of(etype: &str, v: &str) -> String {
    let v = v.trim();
    if etype == "EmailAddress" {
        return v.rsplit('@').next().unwrap_or(v).to_lowercase();
    }
    if v.contains("://") {
        if let Ok(u) = reqwest::Url::parse(v) {
            if let Some(h) = u.host_str() {
                return h.to_lowercase();
            }
        }
    }
    let s = v.split('/').next().unwrap_or(v);
    let s = s.split(':').next().unwrap_or(s);
    s.trim_end_matches('.').to_lowercase()
}

/// Guess the entity type of a single value.
pub fn detect(v: &str) -> &'static str {
    let s = v.trim();
    let whole = |r: &Regex| {
        r.find(s)
            .map(|m| m.start() == 0 && m.end() == s.len())
            .unwrap_or(false)
    };
    if whole(url_re()) {
        "URL"
    } else if whole(email_re()) {
        "EmailAddress"
    } else if whole(ipv4_re()) {
        "IPv4"
    } else if s.contains(':') && s.parse::<std::net::Ipv6Addr>().is_ok() {
        "IPv6"
    } else if s.contains('/')
        && s.split('/')
            .next()
            .map(|a| a.parse::<std::net::IpAddr>().is_ok())
            .unwrap_or(false)
    {
        "Netblock"
    } else if s.to_uppercase().starts_with("AS")
        && s.len() > 2
        && s[2..].chars().all(|c| c.is_ascii_digit())
    {
        "AS"
    } else if whole(cve_re()) {
        "CVE"
    } else if whole(hash_re()) {
        "Hash"
    } else if whole(eth_re()) || whole(btc_re()) {
        "CryptoWallet"
    } else if whole(phone_re()) {
        "PhoneNumber"
    } else if s.starts_with('#') && s.len() > 1 && !s.contains(' ') {
        "Hashtag"
    } else if s.starts_with('@') && s.len() > 1 && !s.contains(' ') {
        "Alias"
    } else if whole(domain_re()) && valid_domain(s) {
        if registrable(s) == s.to_lowercase() {
            "Domain"
        } else {
            "DNSName"
        }
    } else {
        "Phrase"
    }
}

/// Extract every recognisable entity from free text.
pub fn extract_all(t: &str) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = vec![];
    let url_list = urls(t);
    let email_list = emails(t);
    for u in &url_list {
        out.push(("URL".into(), u.clone()));
    }
    for e in &email_list {
        out.push(("EmailAddress".into(), e.clone()));
    }
    for ip in ipv4s(t) {
        out.push(("IPv4".into(), ip));
    }
    for ip in ipv6s(t) {
        out.push(("IPv6".into(), ip));
    }
    for c in cves(t) {
        out.push(("CVE".into(), c));
    }
    for h in hashes(t) {
        out.push(("Hash".into(), h));
    }
    for w in wallets(t) {
        out.push(("CryptoWallet".into(), w));
    }
    for p in phones(t) {
        out.push(("PhoneNumber".into(), p));
    }
    for h in hashtags(t) {
        out.push(("Hashtag".into(), h));
    }
    let email_domains: HashSet<String> = email_list
        .iter()
        .map(|e| host_of("EmailAddress", e))
        .collect();
    for d in domains(t) {
        // skip pieces of emails we already captured
        if email_list.iter().any(|e| e.ends_with(&format!("@{d}"))) && !email_domains.is_empty() {
            continue;
        }
        let ty = if registrable(&d) == d {
            "Domain"
        } else {
            "DNSName"
        };
        out.push((ty.into(), d));
    }
    out
}

pub fn html_unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&#x27;", "'")
        .replace("&nbsp;", " ")
}

pub fn strip_tags(html: &str) -> String {
    static R: OnceLock<Regex> = OnceLock::new();
    static S: OnceLock<Regex> = OnceLock::new();
    let scripts =
        S.get_or_init(|| Regex::new(r"(?is)<(script|style)[^>]*>.*?</(script|style)>").unwrap());
    let tags = R.get_or_init(|| Regex::new(r"(?s)<[^>]+>").unwrap());
    let no_scripts = scripts.replace_all(html, " ");
    html_unescape(&tags.replace_all(&no_scripts, " "))
}

pub fn percent_decode(s: &str) -> String {
    let b = s.as_bytes();
    let mut out = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%' && i + 2 < b.len() {
            if let Ok(v) = u8::from_str_radix(&s[i + 1..i + 3], 16) {
                out.push(v);
                i += 3;
                continue;
            }
        }
        out.push(if b[i] == b'+' { b' ' } else { b[i] });
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_entity_types() {
        assert_eq!(detect("example.com"), "Domain");
        assert_eq!(detect("www.example.com"), "DNSName");
        assert_eq!(detect("bbc.co.uk"), "Domain");
        assert_eq!(detect("8.8.8.8"), "IPv4");
        assert_eq!(detect("2001:db8::1"), "IPv6");
        assert_eq!(detect("10.0.0.0/8"), "Netblock");
        assert_eq!(detect("AS13335"), "AS");
        assert_eq!(detect("someone@example.org"), "EmailAddress");
        assert_eq!(detect("https://example.com/a?b=c"), "URL");
        assert_eq!(detect("CVE-2021-44228"), "CVE");
        assert_eq!(detect("d41d8cd98f00b204e9800998ecf8427e"), "Hash");
        assert_eq!(detect("+91 98765 43210"), "PhoneNumber");
        assert_eq!(detect("#osint"), "Hashtag");
        assert_eq!(detect("@handle"), "Alias");
        assert_eq!(detect("just some words"), "Phrase");
    }

    #[test]
    fn registrable_domain_handles_multi_part_suffixes() {
        assert_eq!(registrable("a.b.example.com"), "example.com");
        assert_eq!(registrable("www.bbc.co.uk"), "bbc.co.uk");
        assert_eq!(registrable("user.github.io"), "user.github.io");
        assert_eq!(registrable("Example.COM."), "example.com");
    }

    #[test]
    fn host_of_various_entities() {
        assert_eq!(
            host_of("URL", "https://Sub.Example.com:8443/x"),
            "sub.example.com"
        );
        assert_eq!(host_of("EmailAddress", "a@Example.org"), "example.org");
        assert_eq!(
            host_of("Website", "www.example.com/path"),
            "www.example.com"
        );
        assert_eq!(host_of("DNSName", "ns1.example.com."), "ns1.example.com");
    }

    #[test]
    fn extracts_from_free_text() {
        let t =
            "Mail admin@example.org or visit https://example.net/x from 192.0.2.7 re CVE-2024-3094";
        let found = extract_all(t);
        let has = |ty: &str, v: &str| found.iter().any(|(a, b)| a == ty && b == v);
        assert!(has("EmailAddress", "admin@example.org"));
        assert!(has("URL", "https://example.net/x"));
        assert!(has("IPv4", "192.0.2.7"));
        assert!(has("CVE", "CVE-2024-3094"));
    }

    #[test]
    fn email_filter_skips_image_names() {
        assert!(emails("logo@2x.png icon@example.com").contains(&"icon@example.com".to_string()));
        assert!(!emails("logo@2x.png").iter().any(|e| e.contains("png")));
    }

    #[test]
    fn percent_decoding() {
        assert_eq!(percent_decode("a%20b+c%2Fd"), "a b c/d");
        assert_eq!(percent_decode("100%"), "100%");
    }
}
