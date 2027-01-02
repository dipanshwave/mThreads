//! Network ownership, routing, geolocation, WHOIS/RDAP, threat intel, search.

use super::{enc, Ctx, Out, Snap};
use crate::extract::{self, host_of};
use regex::Regex;
use serde_json::Value;
use std::net::Ipv4Addr;
use std::sync::OnceLock;

type R = Result<Vec<Out>, String>;

fn s(v: &Value) -> String {
    match v {
        Value::String(x) => x.clone(),
        Value::Null => String::new(),
        other => other.to_string(),
    }
}

// ---------------- RDAP helpers ----------------

struct VCard {
    name: Option<String>,
    kind: String,
    org: Option<String>,
    emails: Vec<String>,
    tels: Vec<String>,
    adr: Option<String>,
}

fn vcard(ent: &Value) -> VCard {
    let mut c = VCard {
        name: None,
        kind: String::new(),
        org: None,
        emails: vec![],
        tels: vec![],
        adr: None,
    };
    if let Some(items) = ent["vcardArray"][1].as_array() {
        for it in items {
            let field = it[0].as_str().unwrap_or("");
            let val = &it[3];
            match field {
                "fn" => c.name = Some(s(val)),
                "kind" => c.kind = s(val),
                "org" => c.org = Some(s(val)),
                "email" => c.emails.push(s(val)),
                "tel" => c.tels.push(s(val).trim_start_matches("tel:").to_string()),
                "adr" => {
                    if let Some(label) = it[1]["label"].as_str() {
                        c.adr = Some(label.replace('\n', ", "));
                    } else if let Some(parts) = val.as_array() {
                        let j: Vec<String> = parts
                            .iter()
                            .map(s)
                            .filter(|x| !x.is_empty() && x != "[]")
                            .collect();
                        if !j.is_empty() {
                            c.adr = Some(j.join(", "));
                        }
                    }
                }
                _ => {}
            }
        }
    }
    c
}

fn redacted(x: &str) -> bool {
    let l = x.to_lowercase();
    [
        "redacted",
        "privacy",
        "withheld",
        "not disclosed",
        "data protected",
        "gdpr",
        "proxy",
        "whoisguard",
        "contact privacy",
    ]
    .iter()
    .any(|k| l.contains(k))
        || x.trim().is_empty()
}

fn rdap_entities(v: &Value, outs: &mut Vec<Out>, depth: usize) {
    if depth > 3 {
        return;
    }
    let Some(arr) = v["entities"].as_array() else {
        return;
    };
    for en in arr {
        let roles: Vec<String> = en["roles"]
            .as_array()
            .map(|a| a.iter().map(s).collect())
            .unwrap_or_default();
        let role = roles.join("/");
        let c = vcard(en);
        if let Some(n) = &c.name {
            if !redacted(n) {
                let is_org = c.kind == "org"
                    || roles.iter().any(|r| r == "registrar")
                    || c.org.is_some() && c.org.as_deref() == Some(n);
                let ty = if is_org { "Organization" } else { "Person" };
                outs.push(
                    Out::new(ty, n.clone(), role.clone())
                        .p("rdap_handle", s(&en["handle"]))
                        .p("address", c.adr.clone().unwrap_or_default()),
                );
            }
        }
        if let Some(o) = &c.org {
            if !redacted(o) && Some(o) != c.name.as_ref() {
                outs.push(Out::new("Organization", o.clone(), role.clone()));
            }
        }
        for em in &c.emails {
            if !redacted(em) && em.contains('@') {
                outs.push(Out::new("EmailAddress", em.to_lowercase(), role.clone()));
            }
        }
        for t in &c.tels {
            if !redacted(t) && t.chars().filter(|c| c.is_ascii_digit()).count() >= 7 {
                outs.push(Out::new("PhoneNumber", t.clone(), role.clone()));
            }
        }
        if let Some(a) = &c.adr {
            if !redacted(a) && roles.iter().any(|r| r == "registrant") {
                outs.push(Out::new("Location", a.clone(), "Registrant address"));
            }
        }
        rdap_entities(en, outs, depth + 1);
    }
}

pub fn whois_domain(ctx: &Ctx, e: &Snap) -> R {
    let d = host_of(&e.etype, &e.value);
    let v = ctx.json(
        &format!("https://rdap.org/domain/{}", enc(&d)),
        &[("accept", "application/rdap+json")],
    )?;
    let mut me = e.upd();
    if let Some(evs) = v["events"].as_array() {
        for ev in evs {
            let date = s(&ev["eventDate"]);
            match ev["eventAction"].as_str().unwrap_or("") {
                "registration" => me = me.p("created", date),
                "expiration" => me = me.p("expires", date),
                "last changed" => me = me.p("updated", date),
                _ => {}
            }
        }
    }
    if let Some(st) = v["status"].as_array() {
        me = me.p("status", st.iter().map(s).collect::<Vec<_>>().join(", "));
    }
    let mut out = vec![];
    rdap_entities(&v, &mut out, 0);
    for o in &out {
        if o.label.contains("registrar") && o.etype == "Organization" {
            me = me.p("registrar", o.value.clone());
        }
    }
    if let Some(ns) = v["nameservers"].as_array() {
        for n in ns {
            let name = s(&n["ldhName"]).to_lowercase();
            if !name.is_empty() {
                out.push(Out::new("NSRecord", name, "Name server"));
            }
        }
    }
    out.insert(0, me);
    Ok(out)
}

pub fn netblock_rdap(ctx: &Ctx, e: &Snap) -> R {
    let ip = e.value.trim();
    let v = ctx.json(
        &format!("https://rdap.org/ip/{}", enc(ip)),
        &[("accept", "application/rdap+json")],
    )?;
    let mut out = vec![];
    let cidr = v["cidr0_cidrs"]
        .as_array()
        .and_then(|a| a.first())
        .map(|c| {
            let p = c["v4prefix"]
                .as_str()
                .or(c["v6prefix"].as_str())
                .unwrap_or("");
            format!("{}/{}", p, s(&c["length"]))
        })
        .filter(|x| !x.starts_with('/'));
    let block =
        cidr.unwrap_or_else(|| format!("{} - {}", s(&v["startAddress"]), s(&v["endAddress"])));
    out.push(
        Out::new("Netblock", block, "Registered in")
            .p("name", s(&v["name"]))
            .p("handle", s(&v["handle"]))
            .p("country", s(&v["country"]))
            .p("type", s(&v["type"])),
    );
    rdap_entities(&v, &mut out, 0);
    if let Some(c) = v["country"].as_str() {
        out.push(Out::new("Location", c, "Registered country"));
    }
    Ok(out)
}

// ---------------- RIPEstat routing ----------------

fn asn_num(v: &str) -> String {
    v.chars().filter(|c| c.is_ascii_digit()).collect()
}

pub fn routing(ctx: &Ctx, e: &Snap) -> R {
    let res = e
        .value
        .split(['/', ' '])
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    let v = ctx.json(
        &format!(
            "https://stat.ripe.net/data/network-info/data.json?resource={}",
            enc(&res)
        ),
        &[],
    )?;
    let mut out = vec![];
    if let Some(p) = v["data"]["prefix"].as_str() {
        if !p.is_empty() && !(e.etype == "Netblock" && p == e.value.trim()) {
            out.push(Out::new("Netblock", p, "Routed in"));
        }
    }
    for a in v["data"]["asns"].as_array().cloned().unwrap_or_default() {
        out.push(Out::new("AS", format!("AS{}", s(&a)), "Announced by"));
    }
    Ok(out)
}

pub fn as_info(ctx: &Ctx, e: &Snap) -> R {
    let n = asn_num(&e.value);
    let v = ctx.json(
        &format!(
            "https://stat.ripe.net/data/as-overview/data.json?resource=AS{}",
            n
        ),
        &[],
    )?;
    let holder = s(&v["data"]["holder"]);
    let mut out = vec![e
        .upd()
        .p("holder", holder.clone())
        .p("announced", s(&v["data"]["announced"]))];
    if !holder.is_empty() {
        // "CLOUDFLARENET - Cloudflare, Inc." -> organization part
        let org = holder.split(" - ").last().unwrap_or(&holder).to_string();
        out.push(Out::new("Organization", org, "Holder"));
    }
    Ok(out)
}

pub fn as_prefixes(ctx: &Ctx, e: &Snap) -> R {
    let n = asn_num(&e.value);
    let v = ctx.json(
        &format!(
            "https://stat.ripe.net/data/announced-prefixes/data.json?resource=AS{}",
            n
        ),
        &[],
    )?;
    Ok(v["data"]["prefixes"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|p| Out::new("Netblock", s(&p["prefix"]), "Announces"))
        .collect())
}

pub fn netblock_ips(_ctx: &Ctx, e: &Snap) -> R {
    let (ip, len) = e
        .value
        .trim()
        .split_once('/')
        .ok_or("netblock must be CIDR, e.g. 192.0.2.0/24")?;
    let ip: Ipv4Addr = ip
        .trim()
        .parse()
        .map_err(|_| "only IPv4 CIDR blocks are supported".to_string())?;
    let len: u32 = len
        .trim()
        .parse()
        .map_err(|_| "bad prefix length".to_string())?;
    if !(24..=32).contains(&len) {
        return Err("block too large: only /24 or smaller can be enumerated".into());
    }
    let base = u32::from(ip) & (u32::MAX.checked_shl(32 - len).unwrap_or(0));
    let count = 1u32 << (32 - len);
    Ok((0..count)
        .map(|i| Out::new("IPv4", Ipv4Addr::from(base + i).to_string(), "Contains"))
        .collect())
}

// ---------------- ipinfo ----------------

fn ipinfo(ctx: &Ctx, ip: &str) -> Result<Value, String> {
    let tok = ctx.s.ipinfo_token.trim();
    let url = if tok.is_empty() {
        format!("https://ipinfo.io/{}/json", enc(ip))
    } else {
        format!("https://ipinfo.io/{}/json?token={}", enc(ip), enc(tok))
    };
    ctx.json(&url, &[])
}

pub fn ip_location(ctx: &Ctx, e: &Snap) -> R {
    let v = ipinfo(ctx, e.value.trim())?;
    let parts: Vec<String> = [s(&v["city"]), s(&v["region"]), s(&v["country"])]
        .into_iter()
        .filter(|x| !x.is_empty())
        .collect();
    if parts.is_empty() {
        return Ok(vec![]);
    }
    let (lat, lon) = s(&v["loc"])
        .split_once(',')
        .map(|(a, b)| (a.to_string(), b.to_string()))
        .unwrap_or_default();
    Ok(vec![
        Out::new("Location", parts.join(", "), "Located in")
            .p("latitude", lat)
            .p("longitude", lon)
            .p("country", s(&v["country"]))
            .p("timezone", s(&v["timezone"]))
            .p("postal", s(&v["postal"])),
        e.upd()
            .p("country", s(&v["country"]))
            .p("city", s(&v["city"])),
    ])
}

pub fn ip_org(ctx: &Ctx, e: &Snap) -> R {
    let v = ipinfo(ctx, e.value.trim())?;
    let mut out = vec![];
    let org = s(&v["org"]);
    if let Some((asn, name)) = org.split_once(' ') {
        if asn.starts_with("AS") {
            out.push(Out::new("AS", asn, "Announced by"));
            out.push(Out::new("Organization", name, "Owned by"));
        } else {
            out.push(Out::new("Organization", org.clone(), "Owned by"));
        }
    }
    let hn = s(&v["hostname"]);
    if !hn.is_empty() {
        out.push(Out::new("DNSName", hn.to_lowercase(), "Hostname"));
    }
    if v["bogon"].as_bool() == Some(true) {
        out.push(e.upd().p("bogon", "true (private/reserved address)"));
    }
    Ok(out)
}

// ---------------- Shodan InternetDB (free) ----------------

pub fn internetdb(ctx: &Ctx, e: &Snap) -> R {
    let (st, body) = ctx.get(
        &format!("https://internetdb.shodan.io/{}", enc(e.value.trim())),
        &[],
    )?;
    if st == 404 {
        return Ok(vec![e.upd().p("internetdb", "no data")]);
    }
    if st != 200 {
        return Err(format!("InternetDB HTTP {}", st));
    }
    let v: Value = serde_json::from_str(&body).map_err(|er| er.to_string())?;
    let mut out = vec![];
    let tags: Vec<String> = v["tags"]
        .as_array()
        .map(|a| a.iter().map(s).collect())
        .unwrap_or_default();
    if !tags.is_empty() {
        out.push(e.upd().p("tags", tags.join(", ")));
    }
    for p in v["ports"].as_array().cloned().unwrap_or_default() {
        out.push(Out::new("Port", s(&p), "Open port"));
    }
    for h in v["hostnames"].as_array().cloned().unwrap_or_default() {
        out.push(Out::new("DNSName", s(&h).to_lowercase(), "Hostname"));
    }
    for c in v["cpes"].as_array().cloned().unwrap_or_default() {
        out.push(Out::new("Technology", s(&c), "Runs"));
    }
    for c in v["vulns"].as_array().cloned().unwrap_or_default() {
        out.push(Out::new("CVE", s(&c), "Vulnerable to"));
    }
    Ok(out)
}

// ---------------- VirusTotal / Shodan (API keys) ----------------

fn vt(ctx: &Ctx, path: &str) -> Result<Value, String> {
    ctx.json(
        &format!("https://www.virustotal.com/api/v3/{}", path),
        &[("x-apikey", ctx.s.virustotal_key.trim())],
    )
}

fn vt_stats(o: Out, a: &Value) -> Out {
    let st = &a["last_analysis_stats"];
    o.p("vt_malicious", s(&st["malicious"]))
        .p("vt_suspicious", s(&st["suspicious"]))
        .p("vt_harmless", s(&st["harmless"]))
        .p("vt_reputation", s(&a["reputation"]))
}

pub fn vt_domain(ctx: &Ctx, e: &Snap) -> R {
    let d = host_of(&e.etype, &e.value);
    let v = vt(ctx, &format!("domains/{}", enc(&d)))?;
    let a = &v["data"]["attributes"];
    let cats: Vec<String> = a["categories"]
        .as_object()
        .map(|m| m.values().map(s).collect())
        .unwrap_or_default();
    Ok(vec![vt_stats(e.upd(), a)
        .p("vt_categories", cats.join(", "))
        .p("registrar", s(&a["registrar"]))])
}

pub fn vt_subdomains(ctx: &Ctx, e: &Snap) -> R {
    let d = host_of(&e.etype, &e.value);
    let v = vt(ctx, &format!("domains/{}/subdomains?limit=40", enc(&d)))?;
    Ok(v["data"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|x| Out::new("DNSName", s(&x["id"]), "VirusTotal"))
        .collect())
}

pub fn vt_resolutions(ctx: &Ctx, e: &Snap) -> R {
    let d = host_of(&e.etype, &e.value);
    let v = vt(ctx, &format!("domains/{}/resolutions?limit=40", enc(&d)))?;
    Ok(v["data"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .map(|x| {
            let ip = s(&x["attributes"]["ip_address"]);
            let ty = if ip.contains(':') { "IPv6" } else { "IPv4" };
            let seen = x["attributes"]["date"]
                .as_i64()
                .and_then(|t| chrono::DateTime::from_timestamp(t, 0))
                .map(|t| t.format("last seen %Y-%m-%d").to_string())
                .unwrap_or_default();
            Out::new(ty, ip, "Passive DNS")
                .p("last_seen", s(&x["attributes"]["date"]))
                .dated(seen)
        })
        .collect())
}

pub fn vt_ip(ctx: &Ctx, e: &Snap) -> R {
    let v = vt(ctx, &format!("ip_addresses/{}", enc(e.value.trim())))?;
    let a = &v["data"]["attributes"];
    let mut out = vec![vt_stats(e.upd(), a).p("country", s(&a["country"]))];
    let owner = s(&a["as_owner"]);
    if !owner.is_empty() {
        out.push(Out::new("Organization", owner, "AS owner"));
    }
    if let Some(n) = a["asn"].as_u64() {
        out.push(Out::new("AS", format!("AS{}", n), "Announced by"));
    }
    Ok(out)
}

pub fn vt_hash(ctx: &Ctx, e: &Snap) -> R {
    let v = vt(ctx, &format!("files/{}", enc(e.value.trim())))?;
    let a = &v["data"]["attributes"];
    let names: Vec<String> = a["names"]
        .as_array()
        .map(|x| x.iter().take(10).map(s).collect())
        .unwrap_or_default();
    let mut out = vec![vt_stats(e.upd(), a)
        .p("file_type", s(&a["type_description"]))
        .p("name", s(&a["meaningful_name"]))
        .p("names", names.join(", "))
        .p("size", s(&a["size"]))
        .p("first_seen", s(&a["first_submission_date"]))];
    for k in ["md5", "sha1", "sha256"] {
        let h = s(&a[k]);
        if !h.is_empty() {
            out.push(Out::new("Hash", h, "Same file").p("hash_type", k.to_uppercase()));
        }
    }
    Ok(out)
}

pub fn shodan_host(ctx: &Ctx, e: &Snap) -> R {
    let v = ctx.json(
        &format!(
            "https://api.shodan.io/shodan/host/{}?key={}",
            enc(e.value.trim()),
            enc(ctx.s.shodan_key.trim())
        ),
        &[],
    )?;
    let mut out = vec![e
        .upd()
        .p("org", s(&v["org"]))
        .p("isp", s(&v["isp"]))
        .p("os", s(&v["os"]))
        .p("country", s(&v["country_name"]))
        .p("city", s(&v["city"]))];
    for p in v["ports"].as_array().cloned().unwrap_or_default() {
        out.push(Out::new("Port", s(&p), "Open port"));
    }
    for h in v["hostnames"].as_array().cloned().unwrap_or_default() {
        out.push(Out::new("DNSName", s(&h).to_lowercase(), "Hostname"));
    }
    if let Some(vulns) = v["vulns"].as_array() {
        for c in vulns {
            out.push(Out::new("CVE", s(c), "Vulnerable to"));
        }
    }
    for d in v["data"].as_array().cloned().unwrap_or_default() {
        let prod = s(&d["product"]);
        if !prod.is_empty() {
            let ver = s(&d["version"]);
            let name = if ver.is_empty() {
                prod
            } else {
                format!("{} {}", prod, ver)
            };
            out.push(Out::new(
                "Technology",
                name,
                format!("Port {}", s(&d["port"])),
            ));
        }
    }
    Ok(out)
}

pub fn cve_details(ctx: &Ctx, e: &Snap) -> R {
    let id = e.value.trim().to_uppercase();
    let v = ctx.json(&format!("https://cvedb.shodan.io/cve/{}", enc(&id)), &[])?;
    let mut out = vec![e
        .upd()
        .p("summary", s(&v["summary"]))
        .p("cvss", s(&v["cvss"]))
        .p("cvss_v3", s(&v["cvss_v3"]))
        .p("epss", s(&v["epss"]))
        .p("known_exploited (KEV)", s(&v["kev"]))
        .p("published", s(&v["published_time"]))];
    for c in v["cpes"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .take(15)
    {
        out.push(Out::new("Technology", s(c), "Affects"));
    }
    for r in v["references"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .take(10)
    {
        out.push(Out::new("URL", s(r), "Reference"));
    }
    Ok(out)
}

pub fn hash_identify(_ctx: &Ctx, e: &Snap) -> R {
    let h = e.value.trim();
    let ty = match (h.len(), h.chars().all(|c| c.is_ascii_hexdigit())) {
        (32, true) => "MD5 (or NTLM)",
        (40, true) => "SHA-1",
        (56, true) => "SHA-224",
        (64, true) => "SHA-256",
        (96, true) => "SHA-384",
        (128, true) => "SHA-512",
        _ if h.starts_with("$2") => "bcrypt",
        _ if h.starts_with("$6$") => "sha512crypt",
        _ if h.starts_with("$1$") => "md5crypt",
        _ => "unknown",
    };
    Ok(vec![e.upd().p("hash_type", ty)])
}

// ---------------- Location ----------------

pub fn geocode(ctx: &Ctx, e: &Snap) -> R {
    let v = ctx.json(
        &format!(
            "https://nominatim.openstreetmap.org/search?q={}&format=json&limit=1&addressdetails=1",
            enc(e.value.trim())
        ),
        &[],
    )?;
    let Some(r) = v.as_array().and_then(|a| a.first()) else {
        return Ok(vec![]);
    };
    let mut out = vec![e
        .upd()
        .p("latitude", s(&r["lat"]))
        .p("longitude", s(&r["lon"]))
        .p("display_name", s(&r["display_name"]))
        .p("osm_type", s(&r["type"]))];
    let country = s(&r["address"]["country"]);
    if !country.is_empty() && !country.eq_ignore_ascii_case(e.value.trim()) {
        out.push(Out::new("Location", country, "In country"));
    }
    Ok(out)
}

pub fn map_link(_ctx: &Ctx, e: &Snap) -> R {
    let url = match (e.props.get("latitude"), e.props.get("longitude")) {
        (Some(la), Some(lo)) => format!(
            "https://www.openstreetmap.org/?mlat={}&mlon={}#map=14/{}/{}",
            la, lo, la, lo
        ),
        _ => format!(
            "https://www.openstreetmap.org/search?query={}",
            enc(e.value.trim())
        ),
    };
    Ok(vec![Out::new("URL", url, "Map")])
}

// ---------------- Search & knowledge ----------------

pub fn ddg_search(ctx: &Ctx, e: &Snap) -> R {
    static RE: OnceLock<Regex> = OnceLock::new();
    let re = RE.get_or_init(|| {
        Regex::new(r#"(?s)<a[^>]*class="result__a"[^>]*href="([^"]+)"[^>]*>(.*?)</a>"#).unwrap()
    });
    let q = format!("\"{}\"", e.value.trim());
    let body = ctx.text(
        &format!("https://html.duckduckgo.com/html/?q={}", enc(&q)),
        &[],
    )?;
    let mut out = vec![];
    for c in re.captures_iter(&body) {
        let mut href = extract::html_unescape(&c[1]);
        if let Some(i) = href.find("uddg=") {
            let rest = &href[i + 5..];
            href = extract::percent_decode(rest.split('&').next().unwrap_or(rest));
        }
        if href.starts_with("//") {
            href = format!("https:{}", href);
        }
        if !href.starts_with("http") || href.contains("duckduckgo.com/y.js") {
            continue;
        }
        let title = extract::strip_tags(&c[2])
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ");
        out.push(Out::new("URL", href, "Search result").p("title", title));
    }
    if out.is_empty() && body.contains("anomaly") {
        return Err("DuckDuckGo asked for a CAPTCHA; try again later".into());
    }
    Ok(out)
}

pub fn wiki(ctx: &Ctx, e: &Snap) -> R {
    let title = e.value.trim().replace(' ', "_");
    let v = ctx.json(
        &format!(
            "https://en.wikipedia.org/api/rest_v1/page/summary/{}",
            enc(&title)
        ),
        &[],
    )?;
    if s(&v["type"]) == "disambiguation" {
        return Ok(vec![e
            .upd()
            .p("wikipedia", "ambiguous name - refine the value")]);
    }
    let mut out = vec![e
        .upd()
        .p("wiki_description", s(&v["description"]))
        .p("wiki_summary", s(&v["extract"]))
        .p("latitude", s(&v["coordinates"]["lat"]))
        .p("longitude", s(&v["coordinates"]["lon"]))];
    let page = s(&v["content_urls"]["desktop"]["page"]);
    if !page.is_empty() {
        out.push(Out::new("URL", page, "Wikipedia"));
    }
    let img = s(&v["thumbnail"]["source"]);
    if !img.is_empty() {
        out.push(Out::new("Image", img, "Wikipedia image"));
    }
    Ok(out)
}
