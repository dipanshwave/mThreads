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
            },
        );
        Some(id)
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
                self.add_link(f, to, &l.label, l.manual);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
