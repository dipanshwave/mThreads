//! Identity transforms: emails, usernames, social profiles, people, phones, organizations.

use super::dns::doh;
use super::{enc, Ctx, Out, Snap};
use crate::extract::host_of;
use serde_json::Value;
use sha2::{Digest, Sha256};
use std::collections::HashSet;
use std::sync::Mutex;

type R = Result<Vec<Out>, String>;

fn s(v: &Value) -> String {
    match v {
        Value::String(x) => x.clone(),
        Value::Null => String::new(),
        o => o.to_string(),
    }
}

// ---------------- Email ----------------

pub fn email_alias(_ctx: &Ctx, e: &Snap) -> R {
    let local = e
        .value
        .trim()
        .split('@')
        .next()
        .unwrap_or("")
        .to_lowercase();
    let local = local.split('+').next().unwrap_or(&local).to_string();
    if local.is_empty() {
        return Ok(vec![]);
    }
    Ok(vec![Out::new("Alias", local, "Local part")])
}

pub fn email_mxcheck(ctx: &Ctx, e: &Snap) -> R {
    let d = host_of("EmailAddress", &e.value);
    let mx: Vec<String> = doh(ctx, &d, "MX")?
        .into_iter()
        .filter(|(t, _)| *t == 15)
        .map(|(_, d)| d)
        .collect();
    Ok(vec![e
        .upd()
        .p(
            "mail_domain_accepts_mail",
            if mx.is_empty() {
                "no (no MX records)"
            } else {
                "yes"
            },
        )
        .p("mx", mx.join("; "))])
}

pub fn gravatar(ctx: &Ctx, e: &Snap) -> R {
    let mail = e.value.trim().to_lowercase();
    let hash = Sha256::digest(mail.as_bytes())
        .iter()
        .map(|b| format!("{:02x}", b))
        .collect::<String>();
    let (st, body) = ctx.get(&format!("https://gravatar.com/{}.json", hash), &[])?;
    if st == 404 {
        return Ok(vec![e.upd().p("gravatar", "no profile")]);
    }
    if st != 200 {
        return Err(format!("Gravatar HTTP {}", st));
    }
    let v: Value = serde_json::from_str(&body).map_err(|er| er.to_string())?;
    let p = &v["entry"][0];
    let mut out = vec![e
        .upd()
        .p("gravatar", format!("https://gravatar.com/{}", hash))];
    let name = s(&p["displayName"]);
    let full = s(&p["name"]["formatted"]);
    let person = if full.is_empty() { name.clone() } else { full };
    if !person.is_empty() {
        out.push(Out::new("Person", person, "Gravatar name").p("about", s(&p["aboutMe"])));
    }
    let user = s(&p["preferredUsername"]);
    if !user.is_empty() {
        out.push(Out::new("Alias", user, "Gravatar username"));
    }
    let loc = s(&p["currentLocation"]);
    if !loc.is_empty() {
        out.push(Out::new("Location", loc, "Gravatar location"));
    }
    for a in p["accounts"].as_array().cloned().unwrap_or_default() {
        let url = s(&a["url"]);
        if !url.is_empty() {
            let plat = s(&a["shortname"]);
            out.push(
                Out::new("SocialProfile", url, plat.clone())
                    .p("platform", plat)
                    .p("username", s(&a["username"])),
            );
        }
    }
    for u in p["urls"].as_array().cloned().unwrap_or_default() {
        let url = s(&u["value"]);
        if !url.is_empty() {
            out.push(Out::new("URL", url, "Gravatar link"));
        }
    }
    if let Some(ph) = p["photos"][0]["value"].as_str() {
        out.push(Out::new("Image", ph, "Avatar"));
    }
    Ok(out)
}

// ---------------- Username checks ----------------

enum Check {
    Status200,
    Contains(&'static str),
    JsonNonEmpty(&'static str),
    JsonNotNull,
}

struct Site {
    name: &'static str,
    check_url: &'static str,
    profile: &'static str,
    check: Check,
}

const SITES: &[Site] = &[
    Site {
        name: "GitHub",
        check_url: "https://api.github.com/users/{u}",
        profile: "https://github.com/{u}",
        check: Check::Status200,
    },
    Site {
        name: "GitLab",
        check_url: "https://gitlab.com/api/v4/users?username={u}",
        profile: "https://gitlab.com/{u}",
        check: Check::JsonNonEmpty(""),
    },
    Site {
        name: "Reddit",
        check_url: "https://www.reddit.com/user/{u}/about.json",
        profile: "https://www.reddit.com/user/{u}",
        check: Check::Contains("\"name\""),
    },
    Site {
        name: "Hacker News",
        check_url: "https://hacker-news.firebaseio.com/v0/user/{u}.json",
        profile: "https://news.ycombinator.com/user?id={u}",
        check: Check::JsonNotNull,
    },
    Site {
        name: "Keybase",
        check_url: "https://keybase.io/_/api/1.0/user/lookup.json?usernames={u}",
        profile: "https://keybase.io/{u}",
        check: Check::JsonNonEmpty("/them/0/id"),
    },
    Site {
        name: "Docker Hub",
        check_url: "https://hub.docker.com/v2/users/{u}/",
        profile: "https://hub.docker.com/u/{u}",
        check: Check::Status200,
    },
    Site {
        name: "DEV",
        check_url: "https://dev.to/api/users/by_username?url={u}",
        profile: "https://dev.to/{u}",
        check: Check::Status200,
    },
    Site {
        name: "Chess.com",
        check_url: "https://api.chess.com/pub/player/{u}",
        profile: "https://www.chess.com/member/{u}",
        check: Check::Status200,
    },
    Site {
        name: "Lichess",
        check_url: "https://lichess.org/api/user/{u}",
        profile: "https://lichess.org/@/{u}",
        check: Check::Status200,
    },
    Site {
        name: "Codeberg",
        check_url: "https://codeberg.org/api/v1/users/{u}",
        profile: "https://codeberg.org/{u}",
        check: Check::Status200,
    },
    Site {
        name: "Bluesky",
        check_url:
            "https://public.api.bsky.app/xrpc/app.bsky.actor.getProfile?actor={u}.bsky.social",
        profile: "https://bsky.app/profile/{u}.bsky.social",
        check: Check::Status200,
    },
    Site {
        name: "Mastodon",
        check_url: "https://mastodon.social/api/v1/accounts/lookup?acct={u}",
        profile: "https://mastodon.social/@{u}",
        check: Check::Status200,
    },
    Site {
        name: "npm",
        check_url: "https://registry.npmjs.org/-/v1/search?text=maintainer:{u}&size=1",
        profile: "https://www.npmjs.com/~{u}",
        check: Check::JsonNonEmpty("/objects/0"),
    },
    Site {
        name: "PyPI",
        check_url: "https://pypi.org/user/{u}/",
        profile: "https://pypi.org/user/{u}/",
        check: Check::Status200,
    },
    Site {
        name: "Steam",
        check_url: "https://steamcommunity.com/id/{u}?xml=1",
        profile: "https://steamcommunity.com/id/{u}",
        check: Check::Contains("<steamID64>"),
    },
    Site {
        name: "Telegram",
        check_url: "https://t.me/{u}",
        profile: "https://t.me/{u}",
        check: Check::Contains("tgme_page_title"),
    },
    Site {
        name: "Gravatar",
        check_url: "https://gravatar.com/{u}.json",
        profile: "https://gravatar.com/{u}",
        check: Check::Status200,
    },
];

pub fn username_profiles(ctx: &Ctx, e: &Snap) -> R {
    let u = e.value.trim().trim_start_matches('@').to_string();
    if u.is_empty() || u.contains(' ') {
        return Err("usernames cannot contain spaces".into());
    }
    let ue = enc(&u);
    let gh_auth = format!("Bearer {}", ctx.s.github_token.trim());
    let found = Mutex::new(vec![]);
    std::thread::scope(|sc| {
        for site in SITES {
            let (found, ue, u, gh_auth) = (&found, &ue, &u, &gh_auth);
            sc.spawn(move || {
                let url = site.check_url.replace("{u}", ue);
                let mut hdrs: Vec<(&str, &str)> =
                    vec![("accept", "application/json, text/html;q=0.9")];
                if site.name == "GitHub" && !ctx.s.github_token.trim().is_empty() {
                    hdrs.push(("authorization", gh_auth.as_str()));
                }
                let Ok((st, body)) = ctx.get(&url, &hdrs) else {
                    return;
                };
                let hit = match &site.check {
                    Check::Status200 => st == 200,
                    Check::Contains(n) => st == 200 && body.contains(n),
                    Check::JsonNotNull => st == 200 && body.trim() != "null",
                    Check::JsonNonEmpty(ptr) => {
                        st == 200
                            && serde_json::from_str::<Value>(&body)
                                .map(|v| {
                                    let x = if ptr.is_empty() {
                                        &v
                                    } else {
                                        v.pointer(ptr).unwrap_or(&Value::Null)
                                    };
                                    match x {
                                        Value::Array(a) => !a.is_empty(),
                                        Value::Null => false,
                                        _ => true,
                                    }
                                })
                                .unwrap_or(false)
                    }
                };
                if hit {
                    found.lock().unwrap().push(
                        Out::new("SocialProfile", site.profile.replace("{u}", u), site.name)
                            .p("platform", site.name)
                            .p("username", u.clone())
                            .via(host_of("URL", &url)),
                    );
                }
            });
        }
    });
    Ok(found.into_inner().unwrap())
}

pub fn alias_emails(_ctx: &Ctx, e: &Snap) -> R {
    let u = e.value.trim().trim_start_matches('@').to_lowercase();
    if u.is_empty() || u.contains(' ') {
        return Ok(vec![]);
    }
    Ok([
        "gmail.com",
        "outlook.com",
        "hotmail.com",
        "yahoo.com",
        "proton.me",
        "icloud.com",
    ]
    .iter()
    .map(|d| {
        Out::new("EmailAddress", format!("{}@{}", u, d), "Guess (unverified)").p("verified", "no")
    })
    .collect())
}

fn profile_parts(v: &str) -> Option<(String, String)> {
    let u = reqwest::Url::parse(v.trim()).ok()?;
    let host = u.host_str()?.trim_start_matches("www.").to_lowercase();
    let mut segs: Vec<&str> = u.path().split('/').filter(|x| !x.is_empty()).collect();
    if let Some(q) = u.query() {
        if let Some(id) = q.strip_prefix("id=") {
            return Some((host, id.to_string()));
        }
    }
    if host.ends_with(".bsky.social") || host == "bsky.app" {
        segs.retain(|x| *x != "profile");
        return segs
            .first()
            .map(|x| (host.clone(), x.trim_end_matches(".bsky.social").to_string()));
    }
    let skip = [
        "user", "u", "users", "in", "id", "member", "@", "channel", "c",
    ];
    let first = segs.iter().find(|x| !skip.contains(x))?;
    Some((
        host,
        first
            .trim_start_matches('@')
            .trim_start_matches('~')
            .to_string(),
    ))
}

pub fn profile_alias(_ctx: &Ctx, e: &Snap) -> R {
    if let Some(u) = e.props.get("username") {
        return Ok(vec![Out::new("Alias", u.clone(), "Username")]);
    }
    match profile_parts(&e.value) {
        Some((host, user)) if !user.is_empty() => {
            Ok(vec![Out::new("Alias", user, "Username").p("platform", host)])
        }
        _ => Ok(vec![]),
    }
}

fn github_user(e: &Snap) -> Option<String> {
    if e.etype == "Alias" {
        return Some(e.value.trim().trim_start_matches('@').to_string());
    }
    let (host, user) = profile_parts(&e.value)?;
    (host == "github.com").then_some(user)
}

fn gh_headers(ctx: &Ctx) -> Option<String> {
    let t = ctx.s.github_token.trim();
    (!t.is_empty()).then(|| format!("Bearer {}", t))
}

pub fn github_details(ctx: &Ctx, e: &Snap) -> R {
    let Some(u) = github_user(e) else {
        return Ok(vec![]);
    };
    let auth = gh_headers(ctx);
    let mut h: Vec<(&str, &str)> = vec![("accept", "application/vnd.github+json")];
    if let Some(a) = &auth {
        h.push(("authorization", a.as_str()));
    }
    let v = ctx.json(&format!("https://api.github.com/users/{}", enc(&u)), &h)?;
    let mut out = vec![];
    if e.etype == "Alias" {
        out.push(
            Out::new(
                "SocialProfile",
                format!("https://github.com/{}", u),
                "GitHub",
            )
            .p("platform", "GitHub"),
        );
    } else {
        out.push(
            e.upd()
                .p("bio", s(&v["bio"]))
                .p("followers", s(&v["followers"]))
                .p("public_repos", s(&v["public_repos"]))
                .p("created_at", s(&v["created_at"])),
        );
    }
    let name = s(&v["name"]);
    if !name.is_empty() {
        out.push(Out::new("Person", name, "Name on GitHub"));
    }
    let company = s(&v["company"]).trim_start_matches('@').to_string();
    if !company.is_empty() {
        out.push(Out::new("Organization", company, "Works at"));
    }
    let loc = s(&v["location"]);
    if !loc.is_empty() {
        out.push(Out::new("Location", loc, "Lives in"));
    }
    let blog = s(&v["blog"]);
    if !blog.is_empty() {
        let url = if blog.starts_with("http") {
            blog
        } else {
            format!("https://{}", blog)
        };
        out.push(Out::new("URL", url, "Website"));
    }
    let email = s(&v["email"]);
    if !email.is_empty() {
        out.push(Out::new(
            "EmailAddress",
            email.to_lowercase(),
            "Public email",
        ));
    }
    let tw = s(&v["twitter_username"]);
    if !tw.is_empty() {
        out.push(
            Out::new(
                "SocialProfile",
                format!("https://x.com/{}", tw),
                "X/Twitter",
            )
            .p("platform", "X/Twitter")
            .p("username", tw),
        );
    }
    let av = s(&v["avatar_url"]);
    if !av.is_empty() {
        out.push(Out::new("Image", av, "Avatar"));
    }
    Ok(out)
}

pub fn github_emails(ctx: &Ctx, e: &Snap) -> R {
    let Some(u) = github_user(e) else {
        return Ok(vec![]);
    };
    let auth = gh_headers(ctx);
    let mut h: Vec<(&str, &str)> = vec![("accept", "application/vnd.github+json")];
    if let Some(a) = &auth {
        h.push(("authorization", a.as_str()));
    }
    let v = ctx.json(
        &format!(
            "https://api.github.com/users/{}/events/public?per_page=100",
            enc(&u)
        ),
        &h,
    )?;
    let mut seen = HashSet::new();
    let mut out = vec![];
    let mut add = |em: String, nm: String, out: &mut Vec<Out>| {
        let em = em.to_lowercase();
        if em.contains('@') && !em.ends_with("noreply.github.com") && seen.insert(em.clone()) {
            out.push(Out::new("EmailAddress", em, "Commit author").p("commit_name", nm));
        }
    };
    for ev in v.as_array().cloned().unwrap_or_default() {
        for c in ev["payload"]["commits"]
            .as_array()
            .cloned()
            .unwrap_or_default()
        {
            add(s(&c["author"]["email"]), s(&c["author"]["name"]), &mut out);
        }
    }
    if out.is_empty() {
        // Fallback: commits authored by the user in their most recently pushed repositories.
        let repos = ctx.json(
            &format!(
                "https://api.github.com/users/{}/repos?sort=pushed&per_page=5&type=owner",
                enc(&u)
            ),
            &h,
        )?;
        for r in repos
            .as_array()
            .cloned()
            .unwrap_or_default()
            .iter()
            .filter(|r| r["fork"] != Value::Bool(true))
            .take(3)
        {
            let name = s(&r["name"]);
            let url = format!(
                "https://api.github.com/repos/{}/{}/commits?author={}&per_page=30",
                enc(&u),
                enc(&name),
                enc(&u)
            );
            if let Ok(cs) = ctx.json(&url, &h) {
                for c in cs.as_array().cloned().unwrap_or_default() {
                    add(
                        s(&c["commit"]["author"]["email"]),
                        s(&c["commit"]["author"]["name"]),
                        &mut out,
                    );
                    add(
                        s(&c["commit"]["committer"]["email"]),
                        s(&c["commit"]["committer"]["name"]),
                        &mut out,
                    );
                }
            }
        }
    }
    Ok(out)
}

// ---------------- Person ----------------

fn name_parts(v: &str) -> Vec<String> {
    v.split_whitespace()
        .map(|p| {
            p.chars()
                .filter(|c| c.is_alphanumeric() || *c == '-')
                .collect::<String>()
                .to_lowercase()
        })
        .filter(|p| !p.is_empty())
        .collect()
}

pub fn person_split(_ctx: &Ctx, e: &Snap) -> R {
    let parts: Vec<&str> = e.value.split_whitespace().collect();
    if parts.is_empty() {
        return Ok(vec![]);
    }
    let mut o = e.upd().p("first_name", parts[0]);
    if parts.len() > 1 {
        o = o.p("last_name", parts[parts.len() - 1]);
    }
    if parts.len() > 2 {
        o = o.p("middle_names", parts[1..parts.len() - 1].join(" "));
    }
    Ok(vec![o])
}

fn permutations(e: &Snap) -> Vec<String> {
    let p = name_parts(&e.value);
    if p.len() < 2 {
        return p;
    }
    let (f, l) = (&p[0], &p[p.len() - 1]);
    let fi = &f[..f.chars().next().map(|c| c.len_utf8()).unwrap_or(1)];
    let li = &l[..l.chars().next().map(|c| c.len_utf8()).unwrap_or(1)];
    let mut v = vec![
        format!("{}{}", f, l),
        format!("{}.{}", f, l),
        format!("{}_{}", f, l),
        format!("{}{}", fi, l),
        format!("{}.{}", fi, l),
        format!("{}{}", f, li),
        format!("{}{}", l, f),
        format!("{}.{}", l, f),
        format!("{}{}", l, fi),
        f.clone(),
    ];
    let mut seen = HashSet::new();
    v.retain(|x| seen.insert(x.clone()));
    v
}

pub fn person_aliases(_ctx: &Ctx, e: &Snap) -> R {
    Ok(permutations(e)
        .into_iter()
        .map(|a| Out::new("Alias", a, "Possible username").p("verified", "no"))
        .collect())
}

pub fn person_emails(_ctx: &Ctx, e: &Snap) -> R {
    let Some(domain) = e
        .props
        .get("domain")
        .map(|d| d.trim().to_lowercase())
        .filter(|d| !d.is_empty())
    else {
        return Err(
            "add a 'domain' property to the Person (e.g. domain = example.com) first".into(),
        );
    };
    Ok(permutations(e)
        .into_iter()
        .map(|a| {
            Out::new("EmailAddress", format!("{}@{}", a, domain), "Pattern guess")
                .p("verified", "no")
        })
        .collect())
}

// ---------------- Phone ----------------

const CODES: &[(&str, &str)] = &[
    ("1", "United States / Canada"),
    ("7", "Russia / Kazakhstan"),
    ("20", "Egypt"),
    ("27", "South Africa"),
    ("30", "Greece"),
    ("31", "Netherlands"),
    ("32", "Belgium"),
    ("33", "France"),
    ("34", "Spain"),
    ("36", "Hungary"),
    ("39", "Italy"),
    ("40", "Romania"),
    ("41", "Switzerland"),
    ("43", "Austria"),
    ("44", "United Kingdom"),
    ("45", "Denmark"),
    ("46", "Sweden"),
    ("47", "Norway"),
    ("48", "Poland"),
    ("49", "Germany"),
    ("51", "Peru"),
    ("52", "Mexico"),
    ("53", "Cuba"),
    ("54", "Argentina"),
    ("55", "Brazil"),
    ("56", "Chile"),
    ("57", "Colombia"),
    ("58", "Venezuela"),
    ("60", "Malaysia"),
    ("61", "Australia"),
    ("62", "Indonesia"),
    ("63", "Philippines"),
    ("64", "New Zealand"),
    ("65", "Singapore"),
    ("66", "Thailand"),
    ("81", "Japan"),
    ("82", "South Korea"),
    ("84", "Vietnam"),
    ("86", "China"),
    ("90", "Turkey"),
    ("91", "India"),
    ("92", "Pakistan"),
    ("93", "Afghanistan"),
    ("94", "Sri Lanka"),
    ("95", "Myanmar"),
    ("98", "Iran"),
    ("212", "Morocco"),
    ("213", "Algeria"),
    ("216", "Tunisia"),
    ("218", "Libya"),
    ("234", "Nigeria"),
    ("254", "Kenya"),
    ("255", "Tanzania"),
    ("256", "Uganda"),
    ("351", "Portugal"),
    ("353", "Ireland"),
    ("358", "Finland"),
    ("380", "Ukraine"),
    ("420", "Czech Republic"),
    ("852", "Hong Kong"),
    ("880", "Bangladesh"),
    ("886", "Taiwan"),
    ("966", "Saudi Arabia"),
    ("971", "United Arab Emirates"),
    ("972", "Israel"),
    ("974", "Qatar"),
    ("977", "Nepal"),
];

pub fn phone_info(_ctx: &Ctx, e: &Snap) -> R {
    let raw = e.value.trim();
    let digits: String = raw.chars().filter(|c| c.is_ascii_digit()).collect();
    let intl = raw.starts_with('+') || raw.starts_with("00");
    let d = if raw.starts_with("00") {
        digits[2..].to_string()
    } else {
        digits.clone()
    };
    if !intl {
        return Ok(vec![e
            .upd()
            .p("digits", digits)
            .p("note", "no country code (+..) - country unknown")]);
    }
    let hit = (1..=3).rev().find_map(|n| {
        let pre = d.get(..n)?;
        CODES
            .iter()
            .find(|(c, _)| *c == pre)
            .map(|(c, name)| (c.to_string(), name.to_string()))
    });
    let mut out = vec![e.upd().p("e164", format!("+{}", d))];
    if let Some((code, country)) = hit {
        out[0] = out[0]
            .clone()
            .p("country_code", format!("+{}", code))
            .p("country", country.clone());
        out.push(Out::new("Location", country, "Country code"));
    }
    Ok(out)
}

pub fn phone_whatsapp(_ctx: &Ctx, e: &Snap) -> R {
    let digits: String = e.value.chars().filter(|c| c.is_ascii_digit()).collect();
    if digits.len() < 8 {
        return Ok(vec![]);
    }
    Ok(vec![Out::new(
        "URL",
        format!("https://wa.me/{}", digits),
        "WhatsApp",
    )])
}

// ---------------- Organization ----------------

pub fn org_domains(ctx: &Ctx, e: &Snap) -> R {
    let lower = e.value.to_lowercase();
    let words: Vec<&str> = lower
        .split(|c: char| !c.is_alphanumeric())
        .filter(|w| {
            !w.is_empty()
                && ![
                    "inc",
                    "llc",
                    "ltd",
                    "limited",
                    "corp",
                    "corporation",
                    "gmbh",
                    "co",
                    "the",
                    "sa",
                    "plc",
                    "pvt",
                ]
                .contains(w)
        })
        .collect();
    if words.is_empty() {
        return Ok(vec![]);
    }
    let mut slugs = vec![words.join("")];
    if words.len() > 1 {
        slugs.push(words.join("-"));
        slugs.push(words[0].to_string());
    }
    let mut cands = vec![];
    for sl in &slugs {
        for tld in ["com", "net", "org", "io", "co"] {
            cands.push(format!("{}.{}", sl, tld));
        }
    }
    let found = Mutex::new(vec![]);
    std::thread::scope(|sc| {
        for c in &cands {
            let found = &found;
            sc.spawn(move || {
                if let Ok(a) = doh(ctx, c, "A") {
                    if a.iter().any(|(t, _)| *t == 1) {
                        found.lock().unwrap().push(
                            Out::new("Domain", c.clone(), "Name guess (resolves)")
                                .p("verified", "no"),
                        );
                    }
                }
            });
        }
    });
    Ok(found.into_inner().unwrap())
}
