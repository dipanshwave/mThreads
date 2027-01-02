//! DNS (via DNS-over-HTTPS JSON), certificate transparency and host conversions.

use super::{enc, Ctx, Out, Snap};
use crate::extract::{host_of, registrable};
use std::collections::HashMap;
use std::net::IpAddr;
use std::sync::Mutex;

type R = Result<Vec<Out>, String>;

/// Query DoH JSON API; returns (record type, data).
pub fn doh(ctx: &Ctx, name: &str, rtype: &str) -> Result<Vec<(u64, String)>, String> {
    let url = format!("{}?name={}&type={}", ctx.s.doh_url, enc(name), rtype);
    let v = ctx.json(&url, &[("accept", "application/dns-json")])?;
    let mut out = vec![];
    if let Some(arr) = v["Answer"].as_array() {
        for a in arr {
            out.push((
                a["type"].as_u64().unwrap_or(0),
                a["data"].as_str().unwrap_or("").to_string(),
            ));
        }
    }
    Ok(out)
}

fn clean(s: &str) -> String {
    s.trim().trim_end_matches('.').to_lowercase()
}

fn txt_data(d: &str) -> String {
    // "\"part1\" \"part2\"" -> part1part2
    let s = d.trim();
    if s.starts_with('"') {
        s.split("\" \"")
            .collect::<Vec<_>>()
            .join("")
            .trim_matches('"')
            .to_string()
    } else {
        s.to_string()
    }
}

pub fn to_ip(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    let mut v = vec![];
    for (t, d) in doh(ctx, &h, "A")? {
        if t == 1 {
            v.push(Out::new("IPv4", d, "A record"));
        }
    }
    for (t, d) in doh(ctx, &h, "AAAA")? {
        if t == 28 {
            v.push(Out::new("IPv6", d, "AAAA record"));
        }
    }
    Ok(v)
}

pub fn to_mx(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    Ok(doh(ctx, &h, "MX")?
        .into_iter()
        .filter(|(t, _)| *t == 15)
        .filter_map(|(_, d)| {
            let mut it = d.split_whitespace();
            let prio = it.next()?.to_string();
            let host = clean(it.next()?);
            (!host.is_empty()).then(|| Out::new("MXRecord", host, "MX").p("priority", prio))
        })
        .collect())
}

pub fn to_ns(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    Ok(doh(ctx, &h, "NS")?
        .into_iter()
        .filter(|(t, _)| *t == 2)
        .map(|(_, d)| Out::new("NSRecord", clean(&d), "NS"))
        .collect())
}

pub fn to_cname(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    Ok(doh(ctx, &h, "CNAME")?
        .into_iter()
        .filter(|(t, _)| *t == 5)
        .map(|(_, d)| Out::new("DNSName", clean(&d), "CNAME"))
        .collect())
}

pub fn to_txt(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    Ok(doh(ctx, &h, "TXT")?
        .into_iter()
        .filter(|(t, _)| *t == 16)
        .map(|(_, d)| Out::new("Phrase", txt_data(&d), "TXT"))
        .collect())
}

pub fn to_spf(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    let mut v = vec![];
    for (t, d) in doh(ctx, &h, "TXT")? {
        let d = txt_data(&d);
        if t != 16 || !d.to_lowercase().starts_with("v=spf1") {
            continue;
        }
        v.push(e.upd().p("spf", d.clone()));
        for tok in d.split_whitespace() {
            let tok = tok.trim_start_matches(['+', '~', '?']);
            let (k, val) = match tok.split_once(':') {
                Some(x) => x,
                None => continue,
            };
            match k.to_lowercase().as_str() {
                "include" | "redirect" | "a" | "mx" | "exists" => {
                    let dom = clean(val);
                    let ty = if registrable(&dom) == dom {
                        "Domain"
                    } else {
                        "DNSName"
                    };
                    v.push(Out::new(ty, dom, format!("SPF {}", k)));
                }
                "ip4" | "ip6" => {
                    let ty = if val.contains('/') {
                        "Netblock"
                    } else if k == "ip4" {
                        "IPv4"
                    } else {
                        "IPv6"
                    };
                    v.push(Out::new(ty, val, format!("SPF {}", k)));
                }
                _ => {}
            }
        }
    }
    Ok(v)
}

pub fn to_dmarc(ctx: &Ctx, e: &Snap) -> R {
    let h = registrable(&host_of(&e.etype, &e.value));
    let mut v = vec![];
    for (t, d) in doh(ctx, &format!("_dmarc.{}", h), "TXT")? {
        let d = txt_data(&d);
        if t != 16 || !d.to_lowercase().starts_with("v=dmarc1") {
            continue;
        }
        v.push(e.upd().p("dmarc", d.clone()));
        for part in d.split(';') {
            let part = part.trim();
            if let Some(p) = part.strip_prefix("p=") {
                v.push(e.upd().p("dmarc_policy", p));
            }
            if part.starts_with("rua=") || part.starts_with("ruf=") {
                for addr in part[4..].split(',') {
                    if let Some(m) = addr.trim().strip_prefix("mailto:") {
                        let m = m.split('!').next().unwrap_or(m);
                        v.push(Out::new("EmailAddress", m.to_lowercase(), "DMARC reports"));
                    }
                }
            }
        }
    }
    Ok(v)
}

pub fn to_soa(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    let mut v = vec![];
    for (t, d) in doh(ctx, &h, "SOA")? {
        if t != 6 {
            continue;
        }
        let parts: Vec<&str> = d.split_whitespace().collect();
        if parts.len() >= 2 {
            v.push(Out::new("NSRecord", clean(parts[0]), "SOA primary"));
            let r = clean(parts[1]);
            if let Some((user, dom)) = r.split_once('.') {
                v.push(Out::new(
                    "EmailAddress",
                    format!("{}@{}", user, dom),
                    "SOA admin",
                ));
            }
            if parts.len() >= 3 {
                v.push(e.upd().p("soa_serial", parts[2]));
            }
        }
    }
    Ok(v)
}

pub fn ptr(ctx: &Ctx, e: &Snap) -> R {
    let ip: IpAddr = e
        .value
        .trim()
        .parse()
        .map_err(|_| "not an IP address".to_string())?;
    let name = match ip {
        IpAddr::V4(a) => {
            let o = a.octets();
            format!("{}.{}.{}.{}.in-addr.arpa", o[3], o[2], o[1], o[0])
        }
        IpAddr::V6(a) => {
            let hex: String = a.octets().iter().map(|b| format!("{:02x}", b)).collect();
            let mut s: Vec<String> = hex.chars().rev().map(|c| c.to_string()).collect();
            s.push("ip6.arpa".into());
            s.join(".")
        }
    };
    Ok(doh(ctx, &name, "PTR")?
        .into_iter()
        .filter(|(t, _)| *t == 12)
        .map(|(_, d)| Out::new("DNSName", clean(&d), "PTR"))
        .collect())
}

pub fn common(ctx: &Ctx, e: &Snap) -> R {
    let base = host_of(&e.etype, &e.value);
    let words: Vec<String> = ctx
        .s
        .common_subdomains
        .split(|c: char| c == ',' || c.is_whitespace())
        .map(|w| w.trim().to_lowercase())
        .filter(|w| !w.is_empty())
        .collect();
    let found = Mutex::new(Vec::new());
    let chunk = words.len().div_ceil(8).max(1);
    std::thread::scope(|s| {
        for ch in words.chunks(chunk) {
            let found = &found;
            let base = &base;
            s.spawn(move || {
                for w in ch {
                    let name = format!("{}.{}", w, base);
                    if let Ok(a) = doh(ctx, &name, "A") {
                        if let Some((_, ip)) = a.iter().find(|(t, _)| *t == 1) {
                            found
                                .lock()
                                .unwrap()
                                .push(Out::new("DNSName", name, "Common name").p("ip", ip.clone()));
                        }
                    }
                }
            });
        }
    });
    Ok(found.into_inner().unwrap())
}

pub fn crtsh(ctx: &Ctx, e: &Snap) -> R {
    let d = host_of(&e.etype, &e.value);
    let url = format!("https://crt.sh/?q={}&output=json", enc(&format!("%.{}", d)));
    Ok(parse_crtsh(&ctx.json(&url, &[])?, &d))
}

/// Names in certificates for hosts under `d`. A name can be in many certificates over the
/// years, so each result carries the whole period they cover.
fn parse_crtsh(v: &serde_json::Value, d: &str) -> Vec<Out> {
    let suffix = format!(".{}", d);
    let day =
        |x: &serde_json::Value| -> String { x.as_str().unwrap_or("").chars().take(10).collect() };
    let mut index: HashMap<String, usize> = HashMap::new();
    let mut found: Vec<(Out, String, String)> = vec![];
    for c in v.as_array().into_iter().flatten() {
        let (from, to) = (day(&c["not_before"]), day(&c["not_after"]));
        for n in c["name_value"].as_str().unwrap_or("").lines() {
            let n = n.trim().trim_start_matches("*.").to_lowercase();
            if !n.ends_with(&suffix) || n.contains('@') {
                continue;
            }
            match index.get(&n) {
                Some(&i) => {
                    let (_, a, b) = &mut found[i];
                    if !from.is_empty() && (a.is_empty() || from < *a) {
                        *a = from.clone();
                    }
                    if to > *b {
                        *b = to.clone();
                    }
                }
                None => {
                    index.insert(n.clone(), found.len());
                    let o = Out::new("DNSName", n, "Certificate")
                        .p("cert_issuer", c["issuer_name"].as_str().unwrap_or(""));
                    found.push((o, from.clone(), to.clone()));
                }
            }
        }
    }
    found
        .into_iter()
        .map(|(o, a, b)| {
            if a.is_empty() || b.is_empty() {
                o
            } else {
                o.dated(format!("certificates valid {a} to {b}"))
            }
        })
        .collect()
}

pub fn to_domain(_ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    let r = registrable(&h);
    if r.is_empty() || !r.contains('.') {
        return Ok(vec![]);
    }
    Ok(vec![Out::new("Domain", r, "Part of")])
}

pub fn to_dnsname(_ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    Ok(vec![Out::new("DNSName", h, "Host")])
}

pub fn to_website(ctx: &Ctx, e: &Snap) -> R {
    let h = host_of(&e.etype, &e.value);
    let mut cands = vec![h.clone()];
    if registrable(&h) == h {
        cands.insert(0, format!("www.{}", h));
    }
    let mut out = vec![];
    for c in cands {
        for scheme in ["https", "http"] {
            if let Ok((st, _)) = ctx.get(&format!("{}://{}/", scheme, c), &[]) {
                if st < 500 {
                    out.push(
                        Out::new("Website", c.clone(), "Website")
                            .p("scheme", scheme)
                            .p("status", st.to_string()),
                    );
                    break;
                }
            }
        }
    }
    Ok(out)
}

pub fn url_parts(_ctx: &Ctx, e: &Snap) -> R {
    let u = reqwest::Url::parse(e.value.trim()).map_err(|er| format!("bad URL: {}", er))?;
    let mut v = vec![e
        .upd()
        .p("scheme", u.scheme())
        .p("host", u.host_str().unwrap_or(""))
        .p("path", u.path())
        .p("query", u.query().unwrap_or(""))
        .p("port", u.port().map(|p| p.to_string()).unwrap_or_default())];
    if let Some(h) = u.host_str() {
        v.push(Out::new("Website", h.to_lowercase(), "Hosted on"));
    }
    Ok(v)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn certificate_names_carry_the_period_they_were_valid() {
        let v = serde_json::json!([
            {"issuer_name": "CA 1", "name_value": "example.com\n*.shop.example.com",
             "not_before": "2023-05-01T00:00:00", "not_after": "2023-07-30T23:59:59"},
            {"issuer_name": "CA 2", "name_value": "shop.example.com\nother.test",
             "not_before": "2019-01-02T00:00:00", "not_after": "2020-01-02T00:00:00"},
            {"issuer_name": "CA 3", "name_value": "undated.example.com"}
        ]);
        let out = parse_crtsh(&v, "example.com");
        let names: Vec<&str> = out.iter().map(|o| o.value.as_str()).collect();
        assert_eq!(names, ["shop.example.com", "undated.example.com"]);
        assert_eq!(
            out[0].observed,
            "certificates valid 2019-01-02 to 2023-07-30"
        );
        assert_eq!(out[1].observed, "");
    }
}
