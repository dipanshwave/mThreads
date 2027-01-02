//! Transforms: functions that take one entity and return related entities.

pub mod dns;
pub mod intel;
pub mod local;
pub mod people;
pub mod web;

use crate::model::{now_utc, Source};
use crate::settings::{LocalTransform, Settings};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::{Arc, Mutex};
use std::time::Duration;

/// One result of a transform. If `etype`/`value` equal the input entity, the
/// props are merged into the input instead of creating a new entity.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Out {
    pub etype: String,
    pub value: String,
    pub props: Vec<(String, String)>,
    pub label: String,
    /// Dates in the data itself (see [`Out::dated`]).
    #[serde(default)]
    pub observed: String,
    /// Who reported this result, if it was only one of the hosts the transform asked.
    #[serde(default)]
    pub via: String,
}

impl Out {
    pub fn new(etype: &str, value: impl Into<String>, label: impl Into<String>) -> Self {
        Out {
            etype: etype.into(),
            value: value.into().trim().to_string(),
            props: vec![],
            label: label.into(),
            observed: String::new(),
            via: String::new(),
        }
    }
    /// When the source itself dates the result, e.g. "archived 2019-03-12". It is kept on the
    /// link next to the time of the lookup, because the two can be years apart.
    pub fn dated(mut self, when: impl Into<String>) -> Self {
        self.observed = when.into();
        self
    }
    /// The host that reported this result. Only needed when a transform asks several hosts;
    /// otherwise it is recorded automatically.
    pub fn via(mut self, host: impl Into<String>) -> Self {
        self.via = host.into();
        self
    }
    pub fn p(mut self, k: &str, v: impl Into<String>) -> Self {
        let v = v.into();
        let v = v.trim();
        if !v.is_empty() {
            self.props.push((k.into(), v.to_string()));
        }
        self
    }
}

/// Where a transform's results came from. [`run_one`] records it from the requests made.
#[derive(Clone, Debug)]
pub struct Origin {
    pub name: String,
    /// Hosts that answered, e.g. "dns.google". Empty if the transform made no requests.
    pub via: String,
    /// When the oldest answer used was fetched. Answers can come from the cache, so this can
    /// be earlier than the run.
    pub at: String,
}

impl Origin {
    /// The record kept on the link to one result.
    pub fn source(&self, o: &Out) -> Source {
        Source {
            name: self.name.clone(),
            label: o.label.clone(),
            via: if o.via.is_empty() {
                self.via.clone()
            } else {
                o.via.clone()
            },
            first: self.at.clone(),
            last: self.at.clone(),
            observed: o.observed.clone(),
        }
    }
}

/// A snapshot of an entity handed to a transform.
#[derive(Clone, Debug)]
pub struct Snap {
    pub etype: String,
    pub value: String,
    pub props: BTreeMap<String, String>,
    pub notes: String,
}

impl Snap {
    /// Property update on the input entity itself.
    pub fn upd(&self) -> Out {
        Out::new(&self.etype, self.value.clone(), "")
    }
    /// All text carried by the entity (value, properties, notes).
    pub fn all_text(&self) -> String {
        let mut s = self.value.clone();
        for (k, v) in &self.props {
            s.push('\n');
            s.push_str(k);
            s.push_str(": ");
            s.push_str(v);
        }
        s.push('\n');
        s.push_str(&self.notes);
        s
    }
}

pub type TFn = fn(&Ctx, &Snap) -> Result<Vec<Out>, String>;

#[derive(Clone)]
pub enum Kind {
    Builtin(TFn),
    Local(LocalTransform),
}

#[derive(Clone)]
pub struct TransformInfo {
    pub id: String,
    pub name: String,
    pub category: String,
    pub inputs: Vec<String>,
    pub desc: String,
    pub key: Option<&'static str>,
    pub kind: Kind,
}

impl TransformInfo {
    pub fn accepts(&self, etype: &str) -> bool {
        self.inputs.iter().any(|i| i == "*" || i == etype)
    }
}

fn b(id: &str, name: &str, cat: &str, inputs: &[&str], desc: &str, run: TFn) -> TransformInfo {
    TransformInfo {
        id: id.into(),
        name: name.into(),
        category: cat.into(),
        inputs: inputs.iter().map(|s| s.to_string()).collect(),
        desc: desc.into(),
        key: None,
        kind: Kind::Builtin(run),
    }
}

fn bk(
    id: &str,
    name: &str,
    cat: &str,
    inputs: &[&str],
    desc: &str,
    key: &'static str,
    run: TFn,
) -> TransformInfo {
    let mut t = b(id, name, cat, inputs, desc, run);
    t.key = Some(key);
    t
}

pub fn registry(s: &Settings) -> Vec<TransformInfo> {
    use dns::*;
    use intel::*;
    use people::*;
    use web::*;
    const DNS: &str = "DNS";
    const CONV: &str = "Convert";
    const WEB: &str = "Website";
    const NET: &str = "Network & Routing";
    const WHO: &str = "WHOIS";
    const TI: &str = "Threat Intel";
    const ID: &str = "Identity & People";
    const LOC: &str = "Location";
    const SRCH: &str = "Search & Knowledge";
    const EXT: &str = "Extract from Properties";
    let host_types: &[&str] = &[
        "Domain", "DNSName", "MXRecord", "NSRecord", "Website", "URL",
    ];
    let site: &[&str] = &["Website", "URL", "Domain", "DNSName"];
    let mut v = vec![
        // DNS
        b(
            "dns.to_ip",
            "To IP Address [DNS]",
            DNS,
            host_types,
            "Resolve A and AAAA records.",
            to_ip,
        ),
        b(
            "dns.to_mx",
            "To MX Records [DNS]",
            DNS,
            &["Domain"],
            "Mail servers for the domain.",
            to_mx,
        ),
        b(
            "dns.to_ns",
            "To NS Records [DNS]",
            DNS,
            &["Domain"],
            "Authoritative name servers.",
            to_ns,
        ),
        b(
            "dns.to_cname",
            "To CNAME [DNS]",
            DNS,
            &["DNSName", "Domain", "Website"],
            "Canonical name (alias target).",
            to_cname,
        ),
        b(
            "dns.to_txt",
            "To TXT Records [DNS]",
            DNS,
            &["Domain", "DNSName"],
            "TXT records as phrases (verification tokens, SPF...).",
            to_txt,
        ),
        b(
            "dns.to_spf",
            "To SPF Senders [DNS]",
            DNS,
            &["Domain"],
            "Domains/IPs/netblocks allowed to send mail (SPF).",
            to_spf,
        ),
        b(
            "dns.to_dmarc",
            "To DMARC Policy [DNS]",
            DNS,
            &["Domain"],
            "DMARC policy and report addresses.",
            to_dmarc,
        ),
        b(
            "dns.to_soa",
            "To SOA (primary NS, admin email) [DNS]",
            DNS,
            &["Domain"],
            "Start-of-authority record.",
            to_soa,
        ),
        b(
            "dns.ptr",
            "To DNS Name [Reverse DNS]",
            DNS,
            &["IPv4", "IPv6"],
            "PTR lookup.",
            ptr,
        ),
        b(
            "dns.common",
            "To DNS Names [Common names]",
            DNS,
            &["Domain"],
            "Brute-force common subdomains (list in Settings).",
            common,
        ),
        b(
            "dns.crtsh",
            "To DNS Names [Certificate Transparency]",
            DNS,
            &["Domain"],
            "Subdomains seen in TLS certificates (crt.sh).",
            crtsh,
        ),
        // Convert
        b(
            "conv.to_domain",
            "To Domain [registrable]",
            CONV,
            &[
                "DNSName",
                "URL",
                "Website",
                "EmailAddress",
                "MXRecord",
                "NSRecord",
            ],
            "Registrable domain of the host.",
            to_domain,
        ),
        b(
            "conv.to_dnsname",
            "To DNS Name [host]",
            CONV,
            &["URL", "Website", "EmailAddress"],
            "Host name as a DNS Name entity.",
            to_dnsname,
        ),
        b(
            "conv.to_website",
            "To Website [probe]",
            CONV,
            &["Domain", "DNSName"],
            "Check www./bare host over HTTPS/HTTP.",
            to_website,
        ),
        b(
            "conv.url_parts",
            "To URL Parts [properties]",
            CONV,
            &["URL"],
            "Scheme, host, path, query as properties; host as Website.",
            url_parts,
        ),
        // Website
        b(
            "web.title",
            "To Page Title & Server [properties]",
            WEB,
            site,
            "Fetch the page; store title, status, server, final URL.",
            title,
        ),
        b(
            "web.headers",
            "To HTTP Headers [properties]",
            WEB,
            site,
            "All response headers as properties.",
            headers,
        ),
        b(
            "web.emails",
            "To Email Addresses [from page]",
            WEB,
            site,
            "Emails on the page.",
            page_emails,
        ),
        b(
            "web.phones",
            "To Phone Numbers [from page]",
            WEB,
            site,
            "Phone numbers (tel: links, international format).",
            page_phones,
        ),
        b(
            "web.links",
            "To URLs [outgoing links]",
            WEB,
            site,
            "Links on the page.",
            page_links,
        ),
        b(
            "web.domains",
            "To Domains [linked from page]",
            WEB,
            site,
            "Other domains the page links to or loads from.",
            page_domains,
        ),
        b(
            "web.socials",
            "To Social Profiles [from page]",
            WEB,
            site,
            "Links to social media profiles.",
            page_socials,
        ),
        b(
            "web.tech",
            "To Technologies [fingerprint]",
            WEB,
            site,
            "Server software, CMS, frameworks, CDN, analytics.",
            page_tech,
        ),
        b(
            "web.trackers",
            "To Tracking IDs [analytics/ads]",
            WEB,
            site,
            "Google Analytics/GTM/AdSense/Facebook pixel IDs - strong pivots.",
            page_trackers,
        ),
        b(
            "web.robots",
            "To URLs [robots.txt & sitemap]",
            WEB,
            &["Domain", "DNSName", "Website"],
            "Paths listed in robots.txt.",
            robots,
        ),
        b(
            "web.securitytxt",
            "To Contacts [security.txt]",
            WEB,
            &["Domain", "DNSName", "Website"],
            "Security contacts from /.well-known/security.txt.",
            security_txt,
        ),
        b(
            "web.wayback",
            "To URLs [Wayback Machine]",
            WEB,
            &["Domain", "DNSName", "Website"],
            "Historic URLs archived by archive.org.",
            wayback,
        ),
        // Network
        b(
            "net.netblock_rdap",
            "To Netblock & Owner [RDAP]",
            NET,
            &["IPv4", "IPv6"],
            "Registered netblock, owner organization, abuse contacts.",
            netblock_rdap,
        ),
        b(
            "net.routing",
            "To Netblock & AS [BGP routing]",
            NET,
            &["IPv4", "IPv6", "Netblock"],
            "Announced prefix and origin AS (RIPEstat).",
            routing,
        ),
        b(
            "net.as_info",
            "To Organization [AS holder]",
            NET,
            &["AS"],
            "Who holds the autonomous system.",
            as_info,
        ),
        b(
            "net.as_prefixes",
            "To Netblocks [announced by AS]",
            NET,
            &["AS"],
            "Prefixes announced by the AS.",
            as_prefixes,
        ),
        b(
            "net.netblock_ips",
            "To IP Addresses [in netblock]",
            NET,
            &["Netblock"],
            "Enumerate addresses in an IPv4 block (/24 or smaller).",
            netblock_ips,
        ),
        b(
            "net.ip_location",
            "To Location [IP geolocation]",
            NET,
            &["IPv4", "IPv6"],
            "City/country/coordinates (ipinfo.io).",
            ip_location,
        ),
        b(
            "net.ip_org",
            "To Organization, AS, Hostname [ipinfo]",
            NET,
            &["IPv4", "IPv6"],
            "Owner organization, AS and hostname (ipinfo.io).",
            ip_org,
        ),
        b(
            "net.internetdb",
            "To Ports, CVEs, Hostnames [Shodan InternetDB]",
            NET,
            &["IPv4"],
            "Free Shodan InternetDB: open ports, vulns, CPEs.",
            internetdb,
        ),
        // WHOIS
        b(
            "whois.domain",
            "To WHOIS Info [RDAP]",
            WHO,
            &["Domain"],
            "Registrar, dates, status, contacts, name servers.",
            whois_domain,
        ),
        // Threat intel
        bk(
            "vt.domain",
            "To Reputation [VirusTotal]",
            TI,
            &["Domain", "DNSName"],
            "Detection stats, categories, reputation.",
            "virustotal",
            vt_domain,
        ),
        bk(
            "vt.subdomains",
            "To DNS Names [VirusTotal]",
            TI,
            &["Domain"],
            "Subdomains known to VirusTotal.",
            "virustotal",
            vt_subdomains,
        ),
        bk(
            "vt.resolutions",
            "To IP Addresses [VirusTotal passive DNS]",
            TI,
            &["Domain", "DNSName"],
            "Historic resolutions.",
            "virustotal",
            vt_resolutions,
        ),
        bk(
            "vt.ip",
            "To Reputation & Owner [VirusTotal]",
            TI,
            &["IPv4", "IPv6"],
            "Detections, AS owner, country.",
            "virustotal",
            vt_ip,
        ),
        bk(
            "vt.hash",
            "To File Report [VirusTotal]",
            TI,
            &["Hash"],
            "Detections, names, file type and sibling hashes.",
            "virustotal",
            vt_hash,
        ),
        bk(
            "shodan.host",
            "To Host Details [Shodan API]",
            TI,
            &["IPv4"],
            "Ports, banners/products, OS, vulns.",
            "shodan",
            shodan_host,
        ),
        b(
            "cve.details",
            "To CVE Details [Shodan CVEDB]",
            TI,
            &["CVE"],
            "Summary, CVSS, EPSS, KEV, affected products.",
            cve_details,
        ),
        b(
            "hash.identify",
            "Identify Hash Type [properties]",
            TI,
            &["Hash"],
            "MD5/SHA1/SHA256 by length.",
            hash_identify,
        ),
        // Identity & people
        b(
            "email.alias",
            "To Alias [local part]",
            ID,
            &["EmailAddress"],
            "Username part of the address.",
            email_alias,
        ),
        b(
            "email.gravatar",
            "To Profile [Gravatar]",
            ID,
            &["EmailAddress"],
            "Public Gravatar profile: name, accounts, location, avatar.",
            gravatar,
        ),
        b(
            "email.mxcheck",
            "Verify Mail Domain [MX]",
            ID,
            &["EmailAddress"],
            "Whether the email's domain accepts mail.",
            email_mxcheck,
        ),
        b(
            "alias.profiles",
            "To Social Profiles [username check]",
            ID,
            &["Alias"],
            "Check the username on ~17 platforms.",
            username_profiles,
        ),
        b(
            "alias.emails",
            "To Email Addresses [provider guess]",
            ID,
            &["Alias"],
            "Unverified guesses at common providers.",
            alias_emails,
        ),
        b(
            "profile.alias",
            "To Alias [from profile URL]",
            ID,
            &["SocialProfile", "URL"],
            "Username from the profile URL.",
            profile_alias,
        ),
        b(
            "github.details",
            "To Person/Org/Location [GitHub]",
            ID,
            &["SocialProfile", "Alias"],
            "Public GitHub profile details.",
            github_details,
        ),
        b(
            "github.emails",
            "To Email Addresses [GitHub commits]",
            ID,
            &["SocialProfile", "Alias"],
            "Author emails from public commit activity.",
            github_emails,
        ),
        b(
            "person.split",
            "To First/Last Name [properties]",
            ID,
            &["Person"],
            "Split the name into properties.",
            person_split,
        ),
        b(
            "person.aliases",
            "To Aliases [username permutations]",
            ID,
            &["Person"],
            "Likely usernames built from the name.",
            person_aliases,
        ),
        b(
            "person.emails",
            "To Email Addresses [pattern guess]",
            ID,
            &["Person"],
            "Common corporate patterns; set a 'domain' property first.",
            person_emails,
        ),
        b(
            "phone.info",
            "To Country & E.164 [phone parse]",
            ID,
            &["PhoneNumber"],
            "Normalize and identify the country.",
            phone_info,
        ),
        b(
            "phone.whatsapp",
            "To WhatsApp Link",
            ID,
            &["PhoneNumber"],
            "wa.me click-to-chat URL.",
            phone_whatsapp,
        ),
        b(
            "org.domains",
            "To Domains [name guess]",
            ID,
            &["Organization"],
            "Name-based domains that resolve.",
            org_domains,
        ),
        // Location
        b(
            "loc.geocode",
            "To Coordinates [OpenStreetMap]",
            LOC,
            &["Location"],
            "Geocode with Nominatim.",
            geocode,
        ),
        b(
            "loc.map",
            "To Map Link [OpenStreetMap]",
            LOC,
            &["Location"],
            "Map URL for the place.",
            map_link,
        ),
        // Search
        b(
            "search.ddg",
            "To URLs [DuckDuckGo search]",
            SRCH,
            &["*"],
            "Web search for the entity value.",
            ddg_search,
        ),
        b(
            "search.wiki",
            "To Summary [Wikipedia]",
            SRCH,
            &["Person", "Organization", "Location", "Phrase", "Technology"],
            "Wikipedia summary as properties, plus the article URL.",
            wiki,
        ),
        // Extraction
        b(
            "ext.all",
            "To Entities [auto-detect]",
            EXT,
            &["*"],
            "Every recognisable entity in value, properties and notes.",
            ext_all,
        ),
        b(
            "ext.emails",
            "To Email Addresses [within properties]",
            EXT,
            &["*"],
            "",
            ext_emails,
        ),
        b(
            "ext.phones",
            "To Phone Numbers [within properties]",
            EXT,
            &["*"],
            "",
            ext_phones,
        ),
        b(
            "ext.urls",
            "To URLs [within properties]",
            EXT,
            &["*"],
            "",
            ext_urls,
        ),
        b(
            "ext.ips",
            "To IP Addresses [within properties]",
            EXT,
            &["*"],
            "",
            ext_ips,
        ),
        b(
            "ext.domains",
            "To Domains [within properties]",
            EXT,
            &["*"],
            "",
            ext_domains,
        ),
        b(
            "ext.hashes",
            "To Hashes [within properties]",
            EXT,
            &["*"],
            "",
            ext_hashes,
        ),
        b(
            "ext.crypto",
            "To Crypto Wallets [within properties]",
            EXT,
            &["*"],
            "",
            ext_crypto,
        ),
    ];
    for lt in &s.local_transforms {
        if lt.name.trim().is_empty() {
            continue;
        }
        v.push(TransformInfo {
            id: format!("local.{}", lt.name),
            name: lt.name.clone(),
            category: if lt.category.trim().is_empty() {
                "Local".into()
            } else {
                lt.category.clone()
            },
            inputs: lt
                .inputs
                .split(',')
                .map(|x| x.trim().to_string())
                .filter(|x| !x.is_empty())
                .collect(),
            desc: format!("Local transform: {} {}", lt.command, lt.args),
            key: None,
            kind: Kind::Local(lt.clone()),
        });
    }
    v
}

// ---------- extraction transforms (shared, simple) ----------

fn ext_with(e: &Snap, f: fn(&str) -> Vec<String>, ty: &str) -> Result<Vec<Out>, String> {
    Ok(f(&e.all_text())
        .into_iter()
        .filter(|x| !(ty == e.etype && x.eq_ignore_ascii_case(&e.value)))
        .map(|x| Out::new(ty, x, "Found in properties"))
        .collect())
}
fn ext_all(_: &Ctx, e: &Snap) -> Result<Vec<Out>, String> {
    Ok(crate::extract::extract_all(&e.all_text())
        .into_iter()
        .filter(|(t, v)| !(t == &e.etype && v.eq_ignore_ascii_case(&e.value)))
        .map(|(t, v)| Out::new(&t, v, "Mentions"))
        .collect())
}
fn ext_emails(_: &Ctx, e: &Snap) -> Result<Vec<Out>, String> {
    ext_with(e, crate::extract::emails, "EmailAddress")
}
fn ext_phones(_: &Ctx, e: &Snap) -> Result<Vec<Out>, String> {
    ext_with(e, crate::extract::phones, "PhoneNumber")
}
fn ext_urls(_: &Ctx, e: &Snap) -> Result<Vec<Out>, String> {
    ext_with(e, crate::extract::urls, "URL")
}
fn ext_ips(_: &Ctx, e: &Snap) -> Result<Vec<Out>, String> {
    let mut v = ext_with(e, crate::extract::ipv4s, "IPv4")?;
    v.extend(ext_with(e, crate::extract::ipv6s, "IPv6")?);
    Ok(v)
}
fn ext_domains(_: &Ctx, e: &Snap) -> Result<Vec<Out>, String> {
    Ok(crate::extract::domains(&e.all_text())
        .into_iter()
        .map(|d| {
            let t = if crate::extract::registrable(&d) == d {
                "Domain"
            } else {
                "DNSName"
            };
            Out::new(t, d, "Found in properties")
        })
        .filter(|o| !(o.etype == e.etype && o.value.eq_ignore_ascii_case(&e.value)))
        .collect())
}
fn ext_hashes(_: &Ctx, e: &Snap) -> Result<Vec<Out>, String> {
    ext_with(e, crate::extract::hashes, "Hash")
}
fn ext_crypto(_: &Ctx, e: &Snap) -> Result<Vec<Out>, String> {
    ext_with(e, crate::extract::wallets, "CryptoWallet")
}

// ---------- HTTP context ----------

pub struct Page {
    pub status: u16,
    pub url: String,
    pub headers: Vec<(String, String)>,
    pub body: String,
}

/// An answer and where and when it was fetched.
#[derive(Clone)]
struct Fetched<T> {
    data: T,
    host: String,
    at: String,
}

type Cache<T> = Arc<Mutex<HashMap<String, Fetched<T>>>>;

pub struct Ctx {
    pub client: reqwest::blocking::Client,
    pub s: Arc<Settings>,
    cache: Cache<String>,
    pages: Cache<Arc<Page>>,
    /// (host, time) of every answer used since [`Ctx::for_run`].
    used: Mutex<Vec<(String, String)>>,
}

impl Ctx {
    pub fn new(s: Settings) -> Self {
        let client = reqwest::blocking::Client::builder()
            .user_agent(s.user_agent.clone())
            .timeout(Duration::from_secs(s.timeout_secs.max(5)))
            .connect_timeout(Duration::from_secs(10))
            .redirect(reqwest::redirect::Policy::limited(8))
            .build()
            .expect("http client");
        Ctx {
            client,
            s: Arc::new(s),
            cache: Default::default(),
            pages: Default::default(),
            used: Default::default(),
        }
    }

    /// The same client, settings and cache, with an empty record of the answers used.
    fn for_run(&self) -> Self {
        Ctx {
            client: self.client.clone(),
            s: self.s.clone(),
            cache: self.cache.clone(),
            pages: self.pages.clone(),
            used: Default::default(),
        }
    }

    fn note(&self, host: &str, at: &str) {
        self.used.lock().unwrap().push((host.into(), at.into()));
    }

    /// Who answered since [`Ctx::for_run`], and the time of the oldest answer.
    fn origin(&self, name: &str) -> Origin {
        let used = self.used.lock().unwrap();
        let mut hosts: Vec<&str> = vec![];
        for (h, _) in used.iter() {
            if !h.is_empty() && !hosts.contains(&h.as_str()) {
                hosts.push(h);
            }
        }
        let mut via = hosts[..hosts.len().min(3)].join(", ");
        if hosts.len() > 3 {
            via.push_str(&format!(" and {} more", hosts.len() - 3));
        }
        Origin {
            name: name.into(),
            via,
            at: used
                .iter()
                .map(|(_, at)| at.clone())
                .min()
                .unwrap_or_else(now_utc),
        }
    }

    /// Raw GET: returns status and body, never errors on HTTP status.
    pub fn get(&self, url: &str, headers: &[(&str, &str)]) -> Result<(u16, String), String> {
        let (st, r) = self.fetch(url, headers)?;
        self.note(&r.host, &r.at);
        Ok((st, r.data))
    }

    fn fetch(&self, url: &str, headers: &[(&str, &str)]) -> Result<(u16, Fetched<String>), String> {
        let mut rb = self.client.get(url);
        for (k, v) in headers {
            rb = rb.header(*k, *v);
        }
        let r = rb
            .send()
            .map_err(|e| format!("request to {} failed: {}", short(url), chain(&e)))?;
        let st = r.status().as_u16();
        let host = r.url().host_str().unwrap_or("").to_string();
        let data = r.text().map_err(|e| e.to_string())?;
        let at = now_utc();
        Ok((st, Fetched { data, host, at }))
    }

    /// GET that requires a 2xx status. Successful bodies are cached.
    pub fn text(&self, url: &str, headers: &[(&str, &str)]) -> Result<String, String> {
        if let Some(r) = self.cache.lock().unwrap().get(url) {
            self.note(&r.host, &r.at);
            return Ok(r.data.clone());
        }
        // Retry transient failures (connection errors, rate limits, 5xx; crt.sh also returns spurious 404s).
        let mut attempt = 0;
        let (st, found) = loop {
            attempt += 1;
            let r = self.fetch(url, headers);
            let retry = match &r {
                Err(_) => true,
                Ok((st, _)) => *st == 429 || *st >= 500 || (*st == 404 && url.contains("crt.sh")),
            };
            if !retry || attempt >= 3 {
                break r?;
            }
            std::thread::sleep(Duration::from_millis(1500 * attempt));
        };
        if !(200..300).contains(&st) {
            return Err(format!("HTTP {} from {}", st, short(url)));
        }
        self.note(&found.host, &found.at);
        let body = found.data.clone();
        self.cache.lock().unwrap().insert(url.to_string(), found);
        Ok(body)
    }

    pub fn json(&self, url: &str, headers: &[(&str, &str)]) -> Result<serde_json::Value, String> {
        let t = self.text(url, headers)?;
        serde_json::from_str(&t).map_err(|e| format!("bad JSON from {}: {}", short(url), e))
    }

    /// Fetch a web page (cached), following redirects.
    pub fn page(&self, url: &str) -> Result<Arc<Page>, String> {
        if let Some(p) = self.pages.lock().unwrap().get(url) {
            self.note(&p.host, &p.at);
            return Ok(p.data.clone());
        }
        let r = self
            .client
            .get(url)
            .header("accept", "text/html,application/xhtml+xml,*/*;q=0.8")
            .send()
            .map_err(|e| format!("fetch {} failed: {}", short(url), chain(&e)))?;
        let status = r.status().as_u16();
        let final_url = r.url().to_string();
        let host = r.url().host_str().unwrap_or("").to_string();
        let headers = r
            .headers()
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_str().unwrap_or("").to_string()))
            .collect();
        let body = r.text().unwrap_or_default();
        let p = Arc::new(Page {
            status,
            url: final_url,
            headers,
            body,
        });
        let at = now_utc();
        self.note(&host, &at);
        let data = p.clone();
        self.pages
            .lock()
            .unwrap()
            .insert(url.to_string(), Fetched { data, host, at });
        Ok(p)
    }
}

/// Error message including its root causes (reqwest hides them by default).
fn chain(e: &dyn std::error::Error) -> String {
    let mut s = e.to_string();
    let mut cur = e.source();
    while let Some(c) = cur {
        let m = c.to_string();
        if !s.contains(&m) {
            s.push_str(": ");
            s.push_str(&m);
        }
        cur = c.source();
    }
    s
}

fn short(u: &str) -> String {
    let s: String = u.chars().take(80).collect();
    // never leak API keys into logs
    match s.find("key=").or_else(|| s.find("token=")) {
        Some(i) => format!("{}…", &s[..i]),
        None => s,
    }
}

pub fn enc(s: &str) -> String {
    let mut o = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                o.push(b as char)
            }
            _ => o.push_str(&format!("%{:02X}", b)),
        }
    }
    o
}

/// Run one transform with key checks, dedupe and the result limit applied. Also returns where
/// the results came from.
pub fn run_one(ctx: &Ctx, t: &TransformInfo, e: &Snap) -> Result<(Vec<Out>, Origin), String> {
    if let Some(k) = t.key {
        if ctx.s.key(k).trim().is_empty() {
            return Err(format!("needs a {} API key (Settings > API keys)", k));
        }
    }
    let ctx = &ctx.for_run();
    let mut outs = match &t.kind {
        Kind::Builtin(f) => f(ctx, e)?,
        Kind::Local(l) => local::run(l, e)?,
    };
    let is_self = |o: &Out| o.etype == e.etype && o.value.eq_ignore_ascii_case(e.value.trim());
    let mut seen = HashSet::new();
    outs.retain(|o| {
        !o.value.is_empty()
            && (is_self(o) || seen.insert((o.etype.clone(), o.value.to_lowercase())))
    });
    let lim = ctx.s.result_limit.max(1);
    let mut n = 0;
    outs.retain(|o| {
        if is_self(o) {
            true
        } else {
            n += 1;
            n <= lim
        }
    });
    Ok((outs, ctx.origin(&t.name)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn transform_ids_are_unique_and_described() {
        let reg = registry(&Settings::default());
        let mut seen = HashSet::new();
        for t in &reg {
            assert!(seen.insert(t.id.clone()), "duplicate transform id {}", t.id);
            assert!(!t.inputs.is_empty(), "{} has no input types", t.id);
            assert!(!t.name.is_empty() && !t.category.is_empty());
        }
    }

    #[test]
    fn transform_inputs_are_known_entity_types() {
        let types: HashSet<String> = crate::model::builtin_types()
            .into_iter()
            .map(|t| t.id)
            .collect();
        for t in registry(&Settings::default()) {
            for i in &t.inputs {
                assert!(
                    i == "*" || types.contains(i),
                    "{} accepts unknown type {}",
                    t.id,
                    i
                );
            }
        }
    }

    #[test]
    fn run_one_dedupes_and_applies_result_limit() {
        let s = Settings {
            result_limit: 2,
            ..Settings::default()
        };
        let ctx = Ctx::new(s.clone());
        let t = registry(&s)
            .into_iter()
            .find(|t| t.id == "ext.emails")
            .unwrap();
        let e = Snap {
            etype: "Phrase".into(),
            value: "a@x.com b@x.com A@X.COM c@x.com".into(),
            props: Default::default(),
            notes: String::new(),
        };
        let (outs, origin) = run_one(&ctx, &t, &e).unwrap();
        assert_eq!(outs.len(), 2);
        // nothing was looked up online
        assert_eq!((origin.name, origin.via), (t.name, String::new()));
    }

    #[test]
    fn cached_answers_keep_the_time_they_were_fetched() {
        let ctx = Ctx::new(Settings::default());
        let old = Fetched {
            data: "{}".to_string(),
            host: "crt.sh".into(),
            at: "2020-01-02T03:04:05Z".into(),
        };
        let url = "https://crt.sh/?q=test";
        ctx.cache.lock().unwrap().insert(url.into(), old);

        let run = ctx.for_run();
        run.text(url, &[]).unwrap();
        let origin = run.origin("Certificates");
        assert_eq!(origin.via, "crt.sh");
        assert_eq!(origin.at, "2020-01-02T03:04:05Z");
        // another run must not inherit it
        assert_eq!(ctx.for_run().origin("x").via, "");

        let o = Out::new("DNSName", "a.test", "Certificate").dated("certificates valid 2019");
        let s = origin.source(&o);
        assert_eq!(s.label, "Certificate");
        assert_eq!(s.observed, "certificates valid 2019");
        assert_eq!(origin.source(&o.via("github.com")).via, "github.com");
    }

    #[test]
    fn keyed_transform_without_key_fails_cleanly() {
        let s = Settings::default();
        let ctx = Ctx::new(s.clone());
        let t = registry(&s)
            .into_iter()
            .find(|t| t.id == "vt.domain")
            .unwrap();
        let e = Snap {
            etype: "Domain".into(),
            value: "example.com".into(),
            props: Default::default(),
            notes: String::new(),
        };
        assert!(run_one(&ctx, &t, &e).unwrap_err().contains("API key"));
    }

    #[test]
    fn url_encoding() {
        assert_eq!(enc("a b/c?d=é"), "a%20b%2Fc%3Fd%3D%C3%A9");
    }
}
