//! Website transforms: page content, fingerprints, robots.txt, archives.

use super::{enc, Ctx, Out, Page, Snap};
use crate::extract::{self, host_of, registrable};
use regex::Regex;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock};

type R = Result<Vec<Out>, String>;

fn target_url(e: &Snap) -> String {
    if e.etype == "URL" {
        e.value.trim().to_string()
    } else {
        let scheme = e.props.get("scheme").map(|s| s.as_str()).unwrap_or("https");
        format!("{}://{}/", scheme, host_of(&e.etype, &e.value))
    }
}

fn page(ctx: &Ctx, e: &Snap) -> Result<Arc<Page>, String> {
    let url = target_url(e);
    match ctx.page(&url) {
        Ok(p) => Ok(p),
        Err(er) if url.starts_with("https://") && e.etype != "URL" => ctx
            .page(&url.replacen("https://", "http://", 1))
            .map_err(|_| er),
        Err(er) => Err(er),
    }
}

/// Absolute http(s) URLs referenced by href/src attributes.
fn refs(p: &Page) -> Vec<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re =
        RE.get_or_init(|| Regex::new(r#"(?i)(?:href|src)\s*=\s*["']([^"'\s>]+)["']"#).unwrap());
    let base = reqwest::Url::parse(&p.url).ok();
    let mut seen = HashSet::new();
    let mut out = vec![];
    for c in re.captures_iter(&p.body) {
        let raw = extract::html_unescape(&c[1]);
        let abs = match &base {
            Some(b) => b.join(&raw).ok(),
            None => reqwest::Url::parse(&raw).ok(),
        };
        if let Some(mut u) = abs {
            if u.scheme() != "http" && u.scheme() != "https" {
                continue;
            }
            u.set_fragment(None);
            let s = u.to_string();
            if seen.insert(s.clone()) {
                out.push(s);
            }
        }
    }
    out
}

fn raw_attr_links(p: &Page, scheme: &str) -> Vec<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re =
        RE.get_or_init(|| Regex::new(r#"(?i)href\s*=\s*["'](mailto|tel):([^"'?>]+)"#).unwrap());
    re.captures_iter(&p.body)
        .filter(|c| c[1].eq_ignore_ascii_case(scheme))
        .map(|c| extract::percent_decode(c[2].trim()))
        .collect()
}

pub fn title(ctx: &Ctx, e: &Snap) -> R {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| Regex::new(r"(?is)<title[^>]*>(.*?)</title>").unwrap());
    let p = page(ctx, e)?;
    let t = re
        .captures(&p.body)
        .map(|c| extract::html_unescape(c[1].trim()))
        .unwrap_or_default();
    let hdr = |n: &str| {
        p.headers
            .iter()
            .find(|(k, _)| k.eq_ignore_ascii_case(n))
            .map(|(_, v)| v.clone())
            .unwrap_or_default()
    };
    let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ");
    Ok(vec![e
        .upd()
        .p("title", t)
        .p("http_status", p.status.to_string())
        .p("server", hdr("server"))
        .p("content_type", hdr("content-type"))
        .p("final_url", p.url.clone())])
}

pub fn headers(ctx: &Ctx, e: &Snap) -> R {
    let p = page(ctx, e)?;
    let mut o = e.upd();
    for (k, v) in &p.headers {
        o = o.p(&format!("hdr.{}", k), v.clone());
    }
    Ok(vec![o])
}

pub fn page_emails(ctx: &Ctx, e: &Snap) -> R {
    let p = page(ctx, e)?;
    let mut list = raw_attr_links(&p, "mailto");
    list.extend(extract::emails(&extract::html_unescape(&p.body)));
    let mut seen = HashSet::new();
    Ok(list
        .into_iter()
        .map(|m| m.trim().to_lowercase())
        .filter(|m| m.contains('@') && seen.insert(m.clone()))
        .map(|m| Out::new("EmailAddress", m, "Found on page"))
        .collect())
}

pub fn page_phones(ctx: &Ctx, e: &Snap) -> R {
    let p = page(ctx, e)?;
    let mut list = raw_attr_links(&p, "tel");
    list.extend(extract::phones(&extract::strip_tags(&p.body)));
    let mut seen = HashSet::new();
    Ok(list
        .into_iter()
        .filter(|t| {
            let digits: String = t.chars().filter(|c| c.is_ascii_digit()).collect();
            digits.len() >= 7 && seen.insert(digits)
        })
        .map(|t| Out::new("PhoneNumber", t, "Found on page"))
        .collect())
}

pub fn page_links(ctx: &Ctx, e: &Snap) -> R {
    let p = page(ctx, e)?;
    Ok(refs(&p)
        .into_iter()
        .filter(|u| !is_asset(u))
        .map(|u| Out::new("URL", u, "Links to"))
        .collect())
}

fn is_asset(u: &str) -> bool {
    let path = u.split('?').next().unwrap_or(u).to_lowercase();
    [
        ".png", ".jpg", ".jpeg", ".gif", ".svg", ".webp", ".ico", ".css", ".js", ".woff", ".woff2",
        ".ttf", ".map",
    ]
    .iter()
    .any(|x| path.ends_with(x))
}

pub fn page_domains(ctx: &Ctx, e: &Snap) -> R {
    let p = page(ctx, e)?;
    let own = registrable(&host_of("URL", &p.url));
    let mut seen = HashSet::new();
    let mut out = vec![];
    for u in refs(&p) {
        let h = host_of("URL", &u);
        let r = registrable(&h);
        if r.is_empty() || r == own || !r.contains('.') {
            continue;
        }
        if seen.insert(r.clone()) {
            out.push(Out::new("Domain", r, "Linked/loaded from page"));
        }
    }
    Ok(out)
}

pub fn social_platform(host: &str) -> Option<&'static str> {
    let h = host.trim_start_matches("www.").trim_start_matches("m.");
    let table: &[(&str, &str)] = &[
        ("twitter.com", "X/Twitter"),
        ("x.com", "X/Twitter"),
        ("facebook.com", "Facebook"),
        ("fb.com", "Facebook"),
        ("instagram.com", "Instagram"),
        ("linkedin.com", "LinkedIn"),
        ("youtube.com", "YouTube"),
        ("github.com", "GitHub"),
        ("gitlab.com", "GitLab"),
        ("tiktok.com", "TikTok"),
        ("t.me", "Telegram"),
        ("telegram.me", "Telegram"),
        ("reddit.com", "Reddit"),
        ("pinterest.com", "Pinterest"),
        ("medium.com", "Medium"),
        ("discord.gg", "Discord"),
        ("discord.com", "Discord"),
        ("threads.net", "Threads"),
        ("bsky.app", "Bluesky"),
        ("vk.com", "VK"),
        ("snapchat.com", "Snapchat"),
        ("twitch.tv", "Twitch"),
        ("mastodon.social", "Mastodon"),
        ("keybase.io", "Keybase"),
    ];
    table
        .iter()
        .find(|(d, _)| h == *d || h.ends_with(&format!(".{}", d)))
        .map(|(_, n)| *n)
}

pub fn page_socials(ctx: &Ctx, e: &Snap) -> R {
    let p = page(ctx, e)?;
    let mut out = vec![];
    let mut seen = HashSet::new();
    for u in refs(&p) {
        let Ok(url) = reqwest::Url::parse(&u) else {
            continue;
        };
        let Some(platform) = url.host_str().and_then(social_platform) else {
            continue;
        };
        let path = url.path().trim_matches('/');
        let low = u.to_lowercase();
        if path.is_empty()
            || [
                "share", "sharer", "intent", "login", "signup", "hashtag", "privacy", "terms",
                "help",
            ]
            .iter()
            .any(|x| low.contains(x))
        {
            continue;
        }
        let clean = format!("https://{}/{}", url.host_str().unwrap_or(""), path);
        if seen.insert(clean.to_lowercase()) {
            out.push(Out::new("SocialProfile", clean, platform).p("platform", platform));
        }
    }
    Ok(out)
}

pub fn page_tech(ctx: &Ctx, e: &Snap) -> R {
    let p = page(ctx, e)?;
    let body = p.body.to_lowercase();
    let mut out: Vec<Out> = vec![];
    for (k, v) in &p.headers {
        let k = k.to_lowercase();
        if k == "server" || k == "x-powered-by" || k == "x-generator" || k == "x-aspnet-version" {
            out.push(Out::new("Technology", v.clone(), format!("Header {}", k)));
        }
        if k == "cf-ray" {
            out.push(Out::new("Technology", "Cloudflare", "CDN"));
        }
        if k.starts_with("x-vercel") {
            out.push(Out::new("Technology", "Vercel", "Hosting"));
        }
        if k.starts_with("x-nf-") {
            out.push(Out::new("Technology", "Netlify", "Hosting"));
        }
        if k.starts_with("x-amz-") {
            out.push(Out::new("Technology", "Amazon Web Services", "Hosting"));
        }
        if k == "x-github-request-id" {
            out.push(Out::new("Technology", "GitHub Pages", "Hosting"));
        }
        if k == "x-shopify-stage" || k == "x-shopid" {
            out.push(Out::new("Technology", "Shopify", "Platform"));
        }
    }
    static GEN: OnceLock<Regex> = OnceLock::new();
    let gen = GEN.get_or_init(|| {
        Regex::new(r#"(?i)<meta[^>]+name=["']generator["'][^>]+content=["']([^"']+)["']"#).unwrap()
    });
    if let Some(c) = gen.captures(&p.body) {
        out.push(Out::new("Technology", c[1].trim(), "Generator"));
    }
    let sigs: &[(&str, &str)] = &[
        ("wp-content", "WordPress"),
        ("cdn.shopify.com", "Shopify"),
        ("__next_data__", "Next.js"),
        ("/_next/", "Next.js"),
        ("__nuxt", "Nuxt.js"),
        ("ng-version", "Angular"),
        ("data-reactroot", "React"),
        ("react-dom", "React"),
        ("data-v-", "Vue.js"),
        ("jquery", "jQuery"),
        ("bootstrap", "Bootstrap"),
        ("tailwind", "Tailwind CSS"),
        ("googletagmanager.com", "Google Tag Manager"),
        ("google-analytics.com", "Google Analytics"),
        ("gtag(", "Google Analytics"),
        ("connect.facebook.net", "Facebook Pixel"),
        ("hotjar", "Hotjar"),
        ("drupal", "Drupal"),
        ("joomla", "Joomla"),
        ("wixstatic.com", "Wix"),
        ("squarespace", "Squarespace"),
        ("ghost.io", "Ghost"),
        ("hubspot", "HubSpot"),
        ("cloudflare", "Cloudflare"),
        ("recaptcha", "Google reCAPTCHA"),
        ("hcaptcha", "hCaptcha"),
        ("stripe.com", "Stripe"),
        ("intercom", "Intercom"),
        ("zendesk", "Zendesk"),
        ("fonts.googleapis.com", "Google Fonts"),
        ("cdn.jsdelivr.net", "jsDelivr"),
        ("unpkg.com", "unpkg"),
        ("matomo", "Matomo"),
        ("plausible.io", "Plausible"),
        ("sentry", "Sentry"),
        ("magento", "Magento"),
        ("woocommerce", "WooCommerce"),
        ("laravel", "Laravel"),
        ("csrfmiddlewaretoken", "Django"),
        ("__viewstate", "ASP.NET"),
    ];
    for (needle, name) in sigs {
        if body.contains(needle) {
            out.push(Out::new("Technology", *name, "Fingerprint"));
        }
    }
    Ok(out)
}

pub fn page_trackers(ctx: &Ctx, e: &Snap) -> R {
    static RES: OnceLock<Vec<(Regex, &'static str)>> = OnceLock::new();
    let res = RES.get_or_init(|| {
        vec![
            (
                Regex::new(r"\bUA-\d{4,10}-\d{1,4}\b").unwrap(),
                "Google Analytics (UA)",
            ),
            (
                Regex::new(r"\bG-[A-Z0-9]{6,12}\b").unwrap(),
                "Google Analytics 4",
            ),
            (
                Regex::new(r"\bGTM-[A-Z0-9]{4,9}\b").unwrap(),
                "Google Tag Manager",
            ),
            (
                Regex::new(r"\bca-pub-\d{10,20}\b").unwrap(),
                "Google AdSense",
            ),
            (
                Regex::new(r#"fbq\(\s*['"]init['"]\s*,\s*['"](\d{8,20})['"]"#).unwrap(),
                "Facebook Pixel",
            ),
            (Regex::new(r"\bAW-\d{6,12}\b").unwrap(), "Google Ads"),
        ]
    });
    let p = page(ctx, e)?;
    let mut out = vec![];
    for (re, kind) in res {
        for c in re.captures_iter(&p.body) {
            let id = c
                .get(1)
                .unwrap_or_else(|| c.get(0).unwrap())
                .as_str()
                .to_string();
            out.push(Out::new("Phrase", id, "Tracking ID").p("tracker", *kind));
        }
    }
    Ok(out)
}

pub fn robots(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    let base = format!("https://{}", h);
    let t = ctx.text(&format!("{}/robots.txt", base), &[])?;
    let mut out = vec![];
    for line in t.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let v = v.trim();
        match k.trim().to_lowercase().as_str() {
            "disallow" | "allow" if !v.is_empty() && v != "/" => {
                let path = v.replace(['*', '$'], "");
                out.push(Out::new(
                    "URL",
                    format!("{}{}", base, path),
                    format!("robots.txt {}", k.trim().to_lowercase()),
                ));
            }
            "sitemap" => out.push(Out::new("URL", v, "Sitemap")),
            _ => {}
        }
    }
    Ok(out)
}

pub fn security_txt(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    let t = ctx
        .text(&format!("https://{}/.well-known/security.txt", h), &[])
        .or_else(|_| ctx.text(&format!("https://{}/security.txt", h), &[]))?;
    if t.trim_start().starts_with('<') {
        return Ok(vec![]); // HTML error page
    }
    let mut out = vec![];
    for line in t.lines() {
        let Some((k, v)) = line.split_once(':') else {
            continue;
        };
        let v = v.trim();
        let key = k.trim().to_lowercase();
        if key == "contact" {
            if let Some(m) = v.strip_prefix("mailto:") {
                out.push(Out::new(
                    "EmailAddress",
                    m.to_lowercase(),
                    "security.txt contact",
                ));
            } else if v.starts_with("http") {
                out.push(Out::new("URL", v, "security.txt contact"));
            } else if v.contains('@') {
                out.push(Out::new(
                    "EmailAddress",
                    v.to_lowercase(),
                    "security.txt contact",
                ));
            }
        } else if ["policy", "hiring", "acknowledgments", "encryption"].contains(&key.as_str())
            && v.starts_with("http")
        {
            out.push(Out::new("URL", v, format!("security.txt {}", key)));
        }
    }
    Ok(out)
}

pub fn wayback(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    let lim = ctx.s.result_limit.clamp(10, 2000);
    let url = format!(
        "https://web.archive.org/cdx/search/cdx?url={}/*&output=json&fl=original,timestamp&collapse=urlkey&limit={}",
        enc(&h),
        lim * 3
    );
    let v = ctx.json(&url, &[])?;
    let mut out = vec![];
    for row in v
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .skip(1)
    {
        let orig = row[0].as_str().unwrap_or("").to_string();
        let ts = row[1].as_str().unwrap_or("").to_string();
        if orig.is_empty() || is_asset(&orig) {
            continue;
        }
        // the archive's timestamps look like 20190312140506
        let seen = match (ts.get(..4), ts.get(4..6), ts.get(6..8)) {
            (Some(y), Some(m), Some(d)) => format!("archived {y}-{m}-{d}"),
            _ => String::new(),
        };
        out.push(
            Out::new("URL", orig, "Archived")
                .p("archived_at", ts)
                .dated(seen),
        );
    }
    Ok(out)
}
