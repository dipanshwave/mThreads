//! Graph data model: entity types, entities, links.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};

pub type Id = u64;

pub const BOOKMARKS: [(&str, [u8; 3]); 5] = [
    ("Green", [80, 200, 120]),
    ("Blue", [80, 150, 255]),
    ("Yellow", [240, 200, 60]),
    ("Purple", [180, 110, 240]),
    ("Red", [240, 80, 80]),
];

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct EntityType {
    pub id: String,
    pub name: String,
    pub category: String,
    pub color: [u8; 3],
    pub glyph: String,
    #[serde(default)]
    pub description: String,
}

fn t(id: &str, name: &str, cat: &str, color: [u8; 3], glyph: &str, desc: &str) -> EntityType {
    EntityType {
        id: id.into(),
        name: name.into(),
        category: cat.into(),
        color,
        glyph: glyph.into(),
        description: desc.into(),
    }
}

pub fn builtin_types() -> Vec<EntityType> {
    const INF: &str = "Infrastructure";
    const PER: &str = "Personal";
    const GRP: &str = "Groups & Places";
    const SEC: &str = "Security";
    const MSC: &str = "Content & Misc";
    vec![
        t(
            "Domain",
            "Domain",
            INF,
            [52, 120, 246],
            "DOM",
            "A registered domain name, e.g. example.com",
        ),
        t(
            "DNSName",
            "DNS Name",
            INF,
            [70, 160, 230],
            "DNS",
            "A host name / subdomain, e.g. www.example.com",
        ),
        t(
            "MXRecord",
            "MX Record",
            INF,
            [40, 170, 190],
            "MX",
            "Mail exchanger host",
        ),
        t(
            "NSRecord",
            "NS Record",
            INF,
            [40, 140, 160],
            "NS",
            "Name server host",
        ),
        t(
            "IPv4",
            "IPv4 Address",
            INF,
            [230, 126, 34],
            "IP4",
            "IPv4 address",
        ),
        t(
            "IPv6",
            "IPv6 Address",
            INF,
            [211, 100, 30],
            "IP6",
            "IPv6 address",
        ),
        t(
            "Netblock",
            "Netblock",
            INF,
            [180, 95, 40],
            "NET",
            "IP range / CIDR",
        ),
        t(
            "AS",
            "AS Number",
            INF,
            [150, 80, 50],
            "AS",
            "Autonomous system, e.g. AS13335",
        ),
        t("URL", "URL", INF, [90, 110, 200], "URL", "A full URL"),
        t(
            "Website",
            "Website",
            INF,
            [60, 90, 220],
            "WEB",
            "A web site host, e.g. www.example.com",
        ),
        t(
            "Port",
            "Port",
            INF,
            [120, 120, 140],
            "PRT",
            "Open network port",
        ),
        t(
            "Technology",
            "Technology",
            INF,
            [110, 140, 120],
            "TEC",
            "Software / product / framework",
        ),
        t(
            "Person",
            "Person",
            PER,
            [46, 204, 113],
            "PER",
            "A person's name",
        ),
        t(
            "Alias",
            "Alias / Username",
            PER,
            [39, 174, 96],
            "ALI",
            "Online handle or username",
        ),
        t(
            "EmailAddress",
            "Email Address",
            PER,
            [155, 89, 182],
            "@",
            "Email address",
        ),
        t(
            "PhoneNumber",
            "Phone Number",
            PER,
            [142, 68, 173],
            "TEL",
            "Phone number",
        ),
        t(
            "SocialProfile",
            "Social Profile",
            PER,
            [26, 188, 156],
            "SOC",
            "Profile URL on a social platform",
        ),
        t(
            "Image",
            "Image",
            PER,
            [100, 160, 140],
            "IMG",
            "A picture: image URL or a file from disk",
        ),
        t(
            "Video",
            "Video",
            PER,
            [200, 80, 120],
            "VID",
            "A video: link or a file from disk",
        ),
        t(
            "Organization",
            "Organization",
            GRP,
            [241, 196, 15],
            "ORG",
            "Company or organization",
        ),
        t(
            "Location",
            "Location",
            GRP,
            [243, 156, 18],
            "LOC",
            "Place, address or coordinates",
        ),
        t(
            "CVE",
            "CVE",
            SEC,
            [231, 76, 60],
            "CVE",
            "Vulnerability identifier",
        ),
        t(
            "Hash",
            "Hash",
            SEC,
            [192, 57, 43],
            "#",
            "File hash (MD5/SHA1/SHA256)",
        ),
        t(
            "CryptoWallet",
            "Crypto Wallet",
            SEC,
            [200, 120, 60],
            "BTC",
            "Cryptocurrency address",
        ),
        t(
            "Phrase",
            "Phrase",
            MSC,
            [127, 140, 141],
            "TXT",
            "Free text / phrase / record",
        ),
        t(
            "Document",
            "Document",
            MSC,
            [149, 165, 166],
            "DOC",
            "Document or file",
        ),
        t("Hashtag", "Hashtag", MSC, [110, 125, 130], "HT", "Hashtag"),
    ]
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Entity {
    pub id: Id,
    pub etype: String,
    pub value: String,
    #[serde(default)]
    pub props: BTreeMap<String, String>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub bookmark: Option<usize>,
    #[serde(default)]
    pub weight: i32,
    pub pos: [f32; 2],
    #[serde(default)]
    pub pinned: bool,
    #[serde(default)]
    pub attachments: Vec<String>,
    #[serde(default)]
    pub created: String,
}

fn one_half() -> f32 {
    1.5
}

/// The current time as stored in graph files: RFC 3339 in UTC, so that investigators in
/// different time zones read the same moment.
pub fn now_utc() -> String {
    chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// Where a link came from: which transform or action made it, who answered, and when.
#[derive(Clone, Default, Serialize, Deserialize, Debug, PartialEq)]
#[serde(default)]
pub struct Source {
    /// The transform's name, or how the link was added, e.g. "Added by hand".
    pub name: String,
    /// The relationship this source reported, e.g. "A record".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub label: String,
    /// Who answered, e.g. "dns.google". Empty when nothing was looked up online.
    #[serde(skip_serializing_if = "String::is_empty")]
    pub via: String,
    /// When the answer was first and last fetched (see [`now_utc`]).
    pub first: String,
    pub last: String,
    /// Dates found in the data itself, e.g. "certificates valid 2021-01-02 to 2024-03-04".
    #[serde(skip_serializing_if = "String::is_empty")]
    pub observed: String,
}

impl Source {
    pub fn now(name: impl Into<String>) -> Self {
        let t = now_utc();
        Source {
            name: name.into(),
            first: t.clone(),
            last: t,
            ..Default::default()
        }
    }

    /// A link the user made themselves.
    pub fn by_hand() -> Self {
        Self::now("Added by hand")
    }

    /// "retrieved 2027-01-02 02:07:14 UTC", with the first time too if it was fetched again.
    pub fn when(&self) -> String {
        let show = |t: &str| t.replace('T', " ").replace('Z', " UTC");
        let verb = if self.via.is_empty() {
            "added"
        } else {
            "retrieved"
        };
        if self.last.is_empty() {
            String::new()
        } else if self.first.is_empty() || self.first == self.last {
            format!("{verb} {}", show(&self.last))
        } else {
            format!("{verb} {}, first {}", show(&self.last), show(&self.first))
        }
    }

    /// Everything on one line, for reports and tooltips.
    pub fn describe(&self) -> String {
        let mut s = self.name.clone();
        if !self.label.is_empty() {
            s.push_str(&format!(" ({})", self.label));
        }
        if !self.via.is_empty() {
            s.push_str(&format!(" via {}", self.via));
        }
        for part in [self.when(), self.observed.clone()] {
            if !part.is_empty() {
                s.push_str(&format!(", {part}"));
            }
        }
        s
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
pub struct Link {
    pub id: Id,
    pub from: Id,
    pub to: Id,
    #[serde(default)]
    pub label: String,
    #[serde(default)]
    pub manual: bool,
    #[serde(default)]
    pub color: Option<[u8; 3]>,
    #[serde(default = "one_half")]
    pub thickness: f32,
    #[serde(default)]
    pub props: BTreeMap<String, String>,
    /// Empty for links from graphs saved before sources were recorded, or by other programs.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<Source>,
}

impl Link {
    /// Column names that go with [`Link::source_cells`].
    pub const SOURCE_COLUMNS: [&'static str; 4] =
        ["source", "via", "retrieved_utc", "dates_in_data"];

    /// The sources as table cells. With several sources, each value names the one it is from.
    pub fn source_cells(&self) -> [String; 4] {
        let cell = |get: fn(&Source) -> &String| {
            self.sources
                .iter()
                .filter(|s| !get(s).is_empty())
                .map(|s| match self.sources.len() {
                    1 => get(s).clone(),
                    _ => format!("{}: {}", s.name, get(s)),
                })
                .collect::<Vec<_>>()
                .join("; ")
        };
        let names: Vec<&str> = self.sources.iter().map(|s| s.name.as_str()).collect();
        [
            names.join("; "),
            cell(|s| &s.via),
            cell(|s| &s.last),
            cell(|s| &s.observed),
        ]
    }

    /// One line per source, for tooltips.
    pub fn sources_text(&self) -> String {
        if self.sources.is_empty() {
            return "Source not recorded".into();
        }
        let lines: Vec<String> = self.sources.iter().map(Source::describe).collect();
        lines.join("\n")
    }
}

#[derive(Clone, Default, Serialize, Deserialize, Debug)]
pub struct Graph {
    pub entities: BTreeMap<Id, Entity>,
    pub links: BTreeMap<Id, Link>,
    pub next_id: Id,
}

pub fn norm(v: &str) -> String {
    v.trim().to_lowercase()
}

impl Graph {
    fn new_id(&mut self) -> Id {
        self.next_id += 1;
        self.next_id
    }

    pub fn find(&self, etype: &str, value: &str) -> Option<Id> {
        let n = norm(value);
        self.entities
            .values()
            .find(|e| e.etype == etype && norm(&e.value) == n)
            .map(|e| e.id)
    }

    /// Adds an entity, or returns the existing one with the same type and value.
    pub fn add_entity(&mut self, etype: &str, value: &str, pos: [f32; 2]) -> (Id, bool) {
        if let Some(id) = self.find(etype, value) {
            return (id, false);
        }
        let id = self.new_id();
        self.entities.insert(
            id,
            Entity {
                id,
                etype: etype.into(),
                value: value.trim().into(),
                props: BTreeMap::new(),
                notes: String::new(),
                bookmark: None,
                weight: 0,
                pos,
                pinned: false,
                attachments: vec![],
                created: chrono::Local::now().format("%Y-%m-%d %H:%M:%S").to_string(),
            },
        );
        (id, true)
    }

    pub fn add_link(&mut self, from: Id, to: Id, label: &str, manual: bool) -> Option<Id> {
        if from == to || !self.entities.contains_key(&from) || !self.entities.contains_key(&to) {
            return None;
        }
        if let Some(lid) = self
            .links
            .values()
            .find(|l| l.from == from && l.to == to)
            .map(|l| l.id)
        {
            if !label.is_empty() {
                let l = self.links.get_mut(&lid).unwrap();
                if l.label.is_empty() {
                    l.label = label.into();
                } else if !l.label.split(", ").any(|x| x == label) {
                    l.label = format!("{}, {}", l.label, label);
                }
            }
            return Some(lid);
        }
        let id = self.new_id();
        self.links.insert(
            id,
            Link {
                id,
                from,
                to,
                label: label.into(),
                manual,
                color: None,
                thickness: 1.5,
                props: BTreeMap::new(),
                sources: vec![],
            },
        );
        Some(id)
    }

    /// Add a link and record where it came from.
    pub fn add_link_from(
        &mut self,
        from: Id,
        to: Id,
        label: &str,
        manual: bool,
        source: Source,
    ) -> Option<Id> {
        let id = self.add_link(from, to, label, manual)?;
        self.add_source(
            id,
            Source {
                label: label.into(),
                ..source
            },
        );
        Some(id)
    }

    /// Record a source on a link. The same source reporting the same relationship again
    /// updates the times instead of adding a second record.
    pub fn add_source(&mut self, link: Id, s: Source) {
        let Some(l) = self.links.get_mut(&link) else {
            return;
        };
        match l
            .sources
            .iter_mut()
            .find(|o| o.name == s.name && o.label == s.label)
        {
            Some(old) => {
                // the stored format sorts by time
                if old.first.is_empty() || (!s.first.is_empty() && s.first < old.first) {
                    old.first = s.first;
                }
                if s.last >= old.last {
                    old.last = s.last;
                    old.via = s.via;
                    old.observed = s.observed;
                }
            }
            None => l.sources.push(s),
        }
    }

    /// Entities that at least `min` different things lead to, with that number. These are
    /// often shared infrastructure (a hosting provider's IP address, a CDN, a big mail
    /// server), which makes unrelated entities look connected. Host names under one
    /// registrable domain count once. `min` 0 turns this off.
    pub fn shared(&self, min: usize) -> BTreeMap<Id, usize> {
        if min == 0 {
            return BTreeMap::new();
        }
        let is_host = |t: &str| {
            matches!(
                t,
                "Domain" | "DNSName" | "Website" | "URL" | "MXRecord" | "NSRecord"
            )
        };
        // what an IP address or server hosts is found in both directions: a domain resolves
        // to it, and reverse lookups lead from it to domains
        let hosts_others =
            |t: &str| matches!(t, "IPv4" | "IPv6" | "Netblock" | "MXRecord" | "NSRecord");
        let mut near: HashMap<Id, Vec<&Entity>> = HashMap::new();
        for l in self.links.values() {
            let (Some(a), Some(b)) = (self.entities.get(&l.from), self.entities.get(&l.to)) else {
                continue;
            };
            near.entry(b.id).or_default().push(a);
            if hosts_others(&a.etype) && is_host(&b.etype) {
                near.entry(a.id).or_default().push(b);
            }
        }
        near.into_iter()
            .filter(|(_, v)| v.len() >= min)
            .filter_map(|(id, v)| {
                let different: HashSet<String> = v
                    .iter()
                    .map(|e| {
                        if is_host(&e.etype) {
                            let host = crate::extract::host_of(&e.etype, &e.value);
                            crate::extract::registrable(&host)
                        } else {
                            format!("#{}", e.id)
                        }
                    })
                    .collect();
                (different.len() >= min).then_some((id, different.len()))
            })
            .collect()
    }

    pub fn remove_entities(&mut self, ids: &HashSet<Id>) {
        for id in ids {
            self.entities.remove(id);
        }
        self.links
            .retain(|_, l| !ids.contains(&l.from) && !ids.contains(&l.to));
    }

    pub fn parents(&self, id: Id) -> Vec<Id> {
        self.links
            .values()
            .filter(|l| l.to == id)
            .map(|l| l.from)
            .collect()
    }

    pub fn children(&self, id: Id) -> Vec<Id> {
        self.links
            .values()
            .filter(|l| l.from == id)
            .map(|l| l.to)
            .collect()
    }

    /// (incoming, outgoing) link counts per entity.
    pub fn degrees(&self) -> HashMap<Id, (usize, usize)> {
        let mut d: HashMap<Id, (usize, usize)> = HashMap::new();
        for l in self.links.values() {
            d.entry(l.to).or_default().0 += 1;
            d.entry(l.from).or_default().1 += 1;
        }
        d
    }

    pub fn adjacency(&self) -> HashMap<Id, Vec<Id>> {
        let mut a: HashMap<Id, Vec<Id>> = HashMap::new();
        for l in self.links.values() {
            a.entry(l.from).or_default().push(l.to);
            a.entry(l.to).or_default().push(l.from);
        }
        a
    }

    /// BFS distances (ignoring direction) from `start`.
    pub fn distances(&self, start: Id) -> HashMap<Id, usize> {
        let adj = self.adjacency();
        let mut dist = HashMap::new();
        dist.insert(start, 0usize);
        let mut q = VecDeque::from([start]);
        while let Some(n) = q.pop_front() {
            let d = dist[&n];
            for &m in adj.get(&n).map(|v| v.as_slice()).unwrap_or(&[]) {
                if let std::collections::hash_map::Entry::Vacant(e) = dist.entry(m) {
                    e.insert(d + 1);
                    q.push_back(m);
                }
            }
        }
        dist
    }

    pub fn shortest_path(&self, a: Id, b: Id) -> Option<Vec<Id>> {
        let adj = self.adjacency();
        let mut prev: HashMap<Id, Id> = HashMap::new();
        let mut seen = HashSet::from([a]);
        let mut q = VecDeque::from([a]);
        while let Some(n) = q.pop_front() {
            if n == b {
                let mut path = vec![b];
                let mut c = b;
                while let Some(&p) = prev.get(&c) {
                    path.push(p);
                    c = p;
                }
                path.reverse();
                return Some(path);
            }
            for &m in adj.get(&n).map(|v| v.as_slice()).unwrap_or(&[]) {
                if seen.insert(m) {
                    prev.insert(m, n);
                    q.push_back(m);
                }
            }
        }
        None
    }

    /// Merge `others` into `target`: properties, notes, attachments and links move over.
    pub fn merge(&mut self, target: Id, others: &[Id]) {
        for &o in others {
            if o == target || !self.entities.contains_key(&target) {
                continue;
            }
            let Some(e) = self.entities.remove(&o) else {
                continue;
            };
            {
                let t = self.entities.get_mut(&target).unwrap();
                for (k, v) in e.props {
                    t.props.entry(k).or_insert(v);
                }
                if !e.notes.is_empty() {
                    if !t.notes.is_empty() {
                        t.notes.push('\n');
                    }
                    t.notes.push_str(&e.notes);
                }
                t.attachments.extend(e.attachments);
                t.weight = t.weight.max(e.weight);
                if t.bookmark.is_none() {
                    t.bookmark = e.bookmark;
                }
                t.props
                    .entry("merged_values".into())
                    .and_modify(|v| {
                        v.push_str(", ");
                        v.push_str(&e.value)
                    })
                    .or_insert(e.value.clone());
            }
            let ids: Vec<Id> = self
                .links
                .values()
                .filter(|l| l.from == o || l.to == o)
                .map(|l| l.id)
                .collect();
            for lid in ids {
                let l = self.links.remove(&lid).unwrap();
                let f = if l.from == o { target } else { l.from };
                let to = if l.to == o { target } else { l.to };
                if let Some(new) = self.add_link(f, to, &l.label, l.manual) {
                    for s in l.sources {
                        self.add_source(new, s);
                    }
                    let kept = self.links.get_mut(&new).unwrap();
                    for (k, v) in l.props {
                        kept.props.entry(k).or_insert(v);
                    }
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(name: &str, at: &str) -> Source {
        Source {
            name: name.into(),
            via: "dns.google".into(),
            first: at.into(),
            last: at.into(),
            ..Default::default()
        }
    }

    #[test]
    fn links_keep_every_source_and_update_repeated_ones() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Domain", "example.com", [0.0, 0.0]);
        let (b, _) = g.add_entity("IPv4", "192.0.2.1", [0.0, 0.0]);
        let (t1, t2) = ("2027-01-02T10:00:00Z", "2027-02-03T10:00:00Z");
        let id = g
            .add_link_from(a, b, "A record", false, source("DNS", t2))
            .unwrap();
        // an older answer (from a cache) does not replace the newer one
        g.add_link_from(a, b, "A record", false, source("DNS", t1));
        g.add_link_from(a, b, "Passive DNS", false, source("VirusTotal", t1));
        let s = &g.links[&id].sources;
        assert_eq!(s.len(), 2);
        assert_eq!((s[0].first.as_str(), s[0].last.as_str()), (t1, t2));
        assert_eq!(
            s[0].describe(),
            "DNS (A record) via dns.google, retrieved 2027-02-03 10:00:00 UTC, first 2027-01-02 10:00:00 UTC"
        );
        assert_eq!(
            g.links[&id].source_cells()[0..2],
            ["DNS; VirusTotal", "DNS: dns.google; VirusTotal: dns.google"]
        );
    }

    #[test]
    fn merging_entities_keeps_link_sources() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Domain", "example.com", [0.0, 0.0]);
        let (b, _) = g.add_entity("Domain", "example.org", [0.0, 0.0]);
        let (ip, _) = g.add_entity("IPv4", "192.0.2.1", [0.0, 0.0]);
        let t = "2027-01-02T10:00:00Z";
        g.add_link_from(a, ip, "A record", false, source("one", t));
        g.add_link_from(b, ip, "A record", false, source("two", t));
        g.merge(a, &[b]);
        let l = g.links.values().next().unwrap();
        assert_eq!(g.links.len(), 1);
        assert_eq!(l.sources.len(), 2);
    }

    #[test]
    fn shared_entities_need_different_neighbours() {
        let mut g = Graph::default();
        let (ip, _) = g.add_entity("IPv4", "192.0.2.1", [0.0, 0.0]);
        let (own, _) = g.add_entity("IPv4", "192.0.2.2", [0.0, 0.0]);
        let (seed, _) = g.add_entity("Domain", "seed.test", [0.0, 0.0]);
        for i in 0..6 {
            // unrelated domains: three resolve to the IP, three come from a reverse lookup
            let (d, _) = g.add_entity("Domain", &format!("site{i}.test"), [0.0, 0.0]);
            if i < 3 {
                g.add_link(d, ip, "A record", false);
            } else {
                g.add_link(ip, d, "PTR", false);
            }
            // one organisation's own host names
            let (h, _) = g.add_entity("DNSName", &format!("host{i}.example.com"), [0.0, 0.0]);
            g.add_link(h, own, "A record", false);
            // a starting point with many results is not shared, nor is an IP with many ports
            g.add_link(seed, h, "Certificate", false);
            let (p, _) = g.add_entity("Port", &format!("{i}"), [0.0, 0.0]);
            g.add_link(own, p, "Open port", false);
        }
        assert_eq!(g.shared(5), BTreeMap::from([(ip, 6)]));
        assert!(g.shared(7).is_empty());
        assert!(g.shared(0).is_empty());
    }

    #[test]
    fn same_type_and_value_merge_case_insensitively() {
        let mut g = Graph::default();
        let (a, new_a) = g.add_entity("Domain", "Example.com", [0.0, 0.0]);
        let (b, new_b) = g.add_entity("Domain", " example.COM ", [1.0, 1.0]);
        assert!(new_a && !new_b);
        assert_eq!(a, b);
        // different type => different entity
        let (c, _) = g.add_entity("DNSName", "example.com", [0.0, 0.0]);
        assert_ne!(a, c);
    }

    #[test]
    fn links_dedupe_and_accumulate_labels() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Domain", "a.com", [0.0, 0.0]);
        let (b, _) = g.add_entity("IPv4", "192.0.2.1", [0.0, 0.0]);
        let l1 = g.add_link(a, b, "A record", false).unwrap();
        let l2 = g.add_link(a, b, "Passive DNS", false).unwrap();
        let l3 = g.add_link(a, b, "A record", false).unwrap();
        assert_eq!(l1, l2);
        assert_eq!(l2, l3);
        assert_eq!(g.links[&l1].label, "A record, Passive DNS");
        assert!(g.add_link(a, a, "self", false).is_none());
    }

    #[test]
    fn merge_moves_links_and_properties() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Person", "J. Doe", [0.0, 0.0]);
        let (b, _) = g.add_entity("Person", "Jane Doe", [0.0, 0.0]);
        let (c, _) = g.add_entity("EmailAddress", "jane@example.com", [0.0, 0.0]);
        g.entities
            .get_mut(&b)
            .unwrap()
            .props
            .insert("city".into(), "Pune".into());
        g.add_link(b, c, "uses", false);
        g.merge(a, &[b]);
        assert!(!g.entities.contains_key(&b));
        assert_eq!(g.entities[&a].props["city"], "Pune");
        assert_eq!(g.children(a), vec![c]);
    }

    #[test]
    fn shortest_path_and_distances_ignore_direction() {
        let mut g = Graph::default();
        let ids: Vec<Id> = (0..4)
            .map(|i| g.add_entity("Phrase", &format!("n{i}"), [0.0, 0.0]).0)
            .collect();
        g.add_link(ids[0], ids[1], "", false);
        g.add_link(ids[2], ids[1], "", false); // reversed direction on purpose
        g.add_link(ids[2], ids[3], "", false);
        assert_eq!(g.shortest_path(ids[0], ids[3]).unwrap(), ids);
        assert_eq!(g.distances(ids[0])[&ids[3]], 3);
    }

    #[test]
    fn removing_entities_removes_their_links() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Phrase", "a", [0.0, 0.0]);
        let (b, _) = g.add_entity("Phrase", "b", [0.0, 0.0]);
        g.add_link(a, b, "", false);
        g.remove_entities(&HashSet::from([b]));
        assert!(g.links.is_empty());
    }
}
