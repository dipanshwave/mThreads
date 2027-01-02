//! Maltego graph (.mtgx / .mtgl), configuration bundle (.mtz), GraphML and evidence .zip support.

use super::{Imported, PASSWORD_REQUIRED};
use crate::io::xml;
use crate::model::{EntityType, Graph, Id, Source, BOOKMARKS};

/// Link property holding the full source records, so mThreads can read them back.
const SOURCES_PROP: &str = "mthreads.sources";
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Cursor, Read, Seek, Write};
use std::path::Path;

/// (Maltego entity type, mThreads type, main value property)
const MAP: &[(&str, &str, &str)] = &[
    ("maltego.Domain", "Domain", "fqdn"),
    ("maltego.DNSName", "DNSName", "fqdn"),
    ("maltego.MXRecord", "MXRecord", "fqdn"),
    ("maltego.NSRecord", "NSRecord", "fqdn"),
    ("maltego.IPv4Address", "IPv4", "ipv4-address"),
    ("maltego.IPv6Address", "IPv6", "ipv6-address"),
    ("maltego.Netblock", "Netblock", "ipv4-range"),
    ("maltego.AS", "AS", "as.number"),
    ("maltego.URL", "URL", "url"),
    ("maltego.Website", "Website", "fqdn"),
    ("maltego.Port", "Port", "port.number"),
    ("maltego.Service", "Technology", "service.name"),
    ("maltego.Person", "Person", "person.fullname"),
    ("maltego.Alias", "Alias", "alias"),
    ("maltego.EmailAddress", "EmailAddress", "email"),
    ("maltego.PhoneNumber", "PhoneNumber", "phonenumber"),
    ("maltego.Image", "Image", "url"),
    ("maltego.Organization", "Organization", "title"),
    ("maltego.Company", "Organization", "title"),
    ("maltego.Location", "Location", "location.name"),
    ("maltego.CVE", "CVE", "cve.id"),
    ("maltego.Hash", "Hash", "properties.hash"),
    (
        "maltego.BTCAddress",
        "CryptoWallet",
        "cryptocurrency.address",
    ),
    (
        "maltego.CryptocurrencyAddress",
        "CryptoWallet",
        "cryptocurrency.address",
    ),
    ("maltego.Phrase", "Phrase", "text"),
    ("maltego.Document", "Document", "url"),
    ("maltego.Hashtag", "Hashtag", "hashtag"),
];

/// Maltego type id -> mThreads type id.
pub fn from_maltego(t: &str) -> String {
    if let Some(m) = MAP.iter().find(|m| m.0.eq_ignore_ascii_case(t)) {
        return m.1.to_string();
    }
    if t.starts_with("maltego.affiliation.") {
        return "SocialProfile".into();
    }
    // our own types are exported as `mthreads.<Type>`: drop the prefix on the way back
    if let Some(ours) = t.strip_prefix("mthreads.") {
        return ours.to_string();
    }
    t.to_string()
}

/// mThreads type id -> (Maltego type id, main property name).
pub fn to_maltego(t: &str) -> (String, &'static str) {
    if let Some(m) = MAP.iter().find(|m| m.1 == t) {
        return (m.0.to_string(), m.2);
    }
    if t == "SocialProfile" {
        return ("maltego.affiliation".into(), "affiliation.profile-url");
    }
    if t.contains('.') {
        (t.to_string(), "value")
    } else {
        (format!("mthreads.{}", t), "value")
    }
}

fn main_prop_for(maltego_type: &str) -> Option<&'static str> {
    MAP.iter()
        .find(|m| m.0.eq_ignore_ascii_case(maltego_type))
        .map(|m| m.2)
}

// ---------------- zip helpers ----------------

fn zip_entries<R: Read + Seek>(
    r: R,
    password: Option<&str>,
) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut ar = zip::ZipArchive::new(r).map_err(|e| format!("not a valid zip archive: {}", e))?;
    let mut out = vec![];
    for i in 0..ar.len() {
        let res = match password {
            Some(p) if !p.is_empty() => ar.by_index_decrypt(i, p.as_bytes()),
            _ => ar.by_index(i),
        };
        let mut f = match res {
            Ok(f) => f,
            Err(zip::result::ZipError::InvalidPassword) => return Err(PASSWORD_REQUIRED.into()),
            Err(e) => {
                let m = e.to_string();
                if m.to_lowercase().contains("password") {
                    return Err(PASSWORD_REQUIRED.into());
                }
                return Err(format!("zip entry {}: {}", i, m));
            }
        };
        if f.is_dir() {
            continue;
        }
        let name = f.name().replace('\\', "/");
        let mut buf = vec![];
        if let Err(e) = f.read_to_end(&mut buf) {
            let m = e.to_string();
            if m.to_lowercase().contains("password") || m.contains("Invalid checksum") {
                return Err(PASSWORD_REQUIRED.into());
            }
            return Err(format!("reading {}: {}", name, m));
        }
        out.push((name, buf));
    }
    Ok(out)
}

fn text_of(bytes: &[u8]) -> String {
    let s = String::from_utf8_lossy(bytes).into_owned();
    s.trim_start_matches('\u{feff}').to_string()
}

// ---------------- GraphML (Maltego flavour and plain) ----------------

fn local(n: &roxmltree::Node) -> String {
    n.tag_name().name().to_string()
}

fn child_text(n: &roxmltree::Node, name: &str) -> Option<String> {
    n.descendants()
        .find(|c| c.is_element() && c.tag_name().name() == name)
        .and_then(|c| c.text())
        .map(|t| t.trim().to_string())
}

/// Parse GraphML. Understands Maltego's embedded `MaltegoEntity`/`MaltegoLink`
/// elements as well as plain GraphML from mThreads, Gephi, yEd, Cytoscape.
pub fn read_graphml(xml_text: &str, known_types: &HashSet<String>) -> Result<Imported, String> {
    let doc =
        roxmltree::Document::parse(xml_text).map_err(|e| format!("invalid GraphML: {}", e))?;
    let mut keys: HashMap<String, String> = HashMap::new(); // key id -> attr.name
    for k in doc
        .descendants()
        .filter(|n| n.is_element() && local(n) == "key")
    {
        if let Some(id) = k.attribute("id") {
            let name = k
                .attribute("attr.name")
                .or(k.attribute("yfiles.type"))
                .unwrap_or(id);
            keys.insert(id.to_string(), name.to_string());
        }
    }
    let mut g = Graph::default();
    let mut idmap: HashMap<String, Id> = HashMap::new();
    let mut new_types: BTreeMap<String, EntityType> = BTreeMap::new();
    let mut auto_i = 0f32;
    for node in doc
        .descendants()
        .filter(|n| n.is_element() && local(n) == "node")
    {
        let Some(nid) = node.attribute("id") else {
            continue;
        };
        let mut etype = String::new();
        let mut value = String::new();
        let mut props: BTreeMap<String, String> = BTreeMap::new();
        let mut notes = String::new();
        let mut pos: Option<[f32; 2]> = None;
        let mut weight = 0i32;
        let mut bookmark: Option<usize> = None;

        if let Some(me) = node
            .descendants()
            .find(|n| n.is_element() && local(n) == "MaltegoEntity")
        {
            let mtype = me.attribute("type").unwrap_or("maltego.Phrase").to_string();
            etype = from_maltego(&mtype);
            let main = main_prop_for(&mtype);
            let mut first_val = String::new();
            for p in me
                .descendants()
                .filter(|n| n.is_element() && local(n) == "Property")
            {
                let pname = p.attribute("name").unwrap_or("").to_string();
                let v = child_text(&p, "Value").unwrap_or_default();
                if v.is_empty() {
                    continue;
                }
                if Some(pname.as_str()) == main && value.is_empty() {
                    value = v;
                    continue;
                }
                match pname.as_str() {
                    "notes#" | "notes" => notes = v,
                    "bookmark#" | "bookmark" => {
                        bookmark = v.parse::<usize>().ok().filter(|b| *b < BOOKMARKS.len())
                    }
                    _ => {
                        if first_val.is_empty() {
                            first_val = v.clone();
                        }
                        let key = if pname.is_empty() {
                            p.attribute("displayName").unwrap_or("property").to_string()
                        } else {
                            pname
                        };
                        props.insert(key, v);
                    }
                }
            }
            if value.is_empty() {
                // fall back to the first property (and don't keep it twice)
                value = first_val.clone();
                if let Some(k) = props
                    .iter()
                    .find(|(_, v)| **v == first_val)
                    .map(|(k, _)| k.clone())
                {
                    props.remove(&k);
                }
            }
            if etype == "AS" && !value.is_empty() && value.chars().all(|c| c.is_ascii_digit()) {
                value = format!("AS{}", value);
            }
            if etype == "SocialProfile" && mtype.starts_with("maltego.affiliation.") {
                props.insert(
                    "platform".into(),
                    mtype.trim_start_matches("maltego.affiliation.").to_string(),
                );
            }
            if let Some(w) = child_text(&me, "Weight").and_then(|w| w.parse::<i32>().ok()) {
                weight = w;
            }
            if let Some(n) = child_text(&me, "Notes") {
                notes = n;
            }
            if let Some(b) = child_text(&me, "Bookmark").and_then(|b| b.parse::<i64>().ok()) {
                if b >= 0 && (b as usize) < BOOKMARKS.len() {
                    bookmark = Some(b as usize);
                }
            }
            if !known_types.contains(&etype) && !new_types.contains_key(&etype) {
                let name = mtype.rsplit('.').next().unwrap_or(&mtype).to_string();
                new_types.insert(
                    etype.clone(),
                    EntityType {
                        id: etype.clone(),
                        name,
                        category: "Imported".into(),
                        color: [120, 130, 150],
                        glyph: mtype
                            .rsplit('.')
                            .next()
                            .unwrap_or("?")
                            .chars()
                            .take(3)
                            .collect::<String>()
                            .to_uppercase(),
                        description: format!("Imported from Maltego type {}", mtype),
                    },
                );
            }
        } else {
            // plain GraphML data elements
            for d in node
                .children()
                .filter(|n| n.is_element() && local(n) == "data")
            {
                let k = d.attribute("key").unwrap_or("");
                let name = keys.get(k).cloned().unwrap_or_else(|| k.to_string());
                let v: String = d.text().unwrap_or("").trim().to_string();
                match name.to_lowercase().as_str() {
                    "type" | "etype" | "entity_type" => etype = v,
                    "value" => value = v,
                    "label" | "name" if value.is_empty() => value = v,
                    "x" => pos = Some([v.parse().unwrap_or(0.0), pos.map(|p| p[1]).unwrap_or(0.0)]),
                    "y" => pos = Some([pos.map(|p| p[0]).unwrap_or(0.0), v.parse().unwrap_or(0.0)]),
                    "notes" => notes = v,
                    "props" | "properties" => {
                        if let Ok(m) = serde_json::from_str::<BTreeMap<String, String>>(&v) {
                            props.extend(m);
                        }
                    }
                    "nodegraphics" => {}
                    _ if !v.is_empty() => {
                        props.insert(name, v);
                    }
                    _ => {}
                }
            }
            if value.is_empty() {
                value = nid.to_string();
            }
            if etype.is_empty() {
                etype = crate::extract::detect(&value).to_string();
            }
        }
        // position (yFiles / Maltego renderer)
        if let Some(p) = node
            .descendants()
            .find(|n| n.is_element() && (local(n) == "Position" || local(n) == "Geometry"))
        {
            if let (Some(x), Some(y)) = (p.attribute("x"), p.attribute("y")) {
                pos = Some([x.parse().unwrap_or(0.0), y.parse().unwrap_or(0.0)]);
            }
        }
        if value.is_empty() {
            continue;
        }
        let p = pos.unwrap_or_else(|| {
            auto_i += 1.0;
            let a = auto_i * 2.399_963;
            let r = 40.0 * auto_i.sqrt();
            [a.cos() * r * 3.0, a.sin() * r * 3.0]
        });
        let (id, _) = g.add_entity(&etype, &value, p);
        if let Some(e) = g.entities.get_mut(&id) {
            e.props.extend(props);
            if !notes.is_empty() {
                e.notes = notes;
            }
            e.weight = weight;
            e.bookmark = bookmark;
        }
        idmap.insert(nid.to_string(), id);
    }
    let mut links = 0;
    for edge in doc
        .descendants()
        .filter(|n| n.is_element() && local(n) == "edge")
    {
        let (Some(s), Some(t)) = (edge.attribute("source"), edge.attribute("target")) else {
            continue;
        };
        let (Some(&a), Some(&b)) = (idmap.get(s), idmap.get(t)) else {
            continue;
        };
        let mut label = String::new();
        let mut manual = false;
        let mut sources: Vec<Source> = vec![];
        if let Some(ml) = edge
            .descendants()
            .find(|n| n.is_element() && local(n) == "MaltegoLink")
        {
            manual = ml
                .attribute("type")
                .map(|t| t.contains("manual"))
                .unwrap_or(false);
            for p in ml
                .descendants()
                .filter(|n| n.is_element() && local(n) == "Property")
            {
                let pname = p.attribute("name").unwrap_or("").to_lowercase();
                let v = child_text(&p, "Value").unwrap_or_default();
                if pname == SOURCES_PROP {
                    sources = serde_json::from_str(&v).unwrap_or_default();
                } else if !v.is_empty()
                    && label.is_empty()
                    && (pname.contains("label")
                        || pname == "maltego.link.manual.type"
                        || pname.contains("display-name"))
                {
                    label = v;
                }
            }
        } else {
            for d in edge
                .children()
                .filter(|n| n.is_element() && local(n) == "data")
            {
                let k = d.attribute("key").unwrap_or("");
                let name = keys.get(k).cloned().unwrap_or_default().to_lowercase();
                if name == "label" || name == "relationship" || name == "type" {
                    label = d.text().unwrap_or("").trim().to_string();
                } else if name == "sources" {
                    // written by mThreads; anything else under this name is ignored
                    sources = serde_json::from_str(d.text().unwrap_or("")).unwrap_or_default();
                }
            }
        }
        if let Some(id) = g.add_link(a, b, &label, manual) {
            links += 1;
            for s in sources {
                g.add_source(id, s);
            }
        }
    }
    let messages = vec![format!("{} entities, {} links", g.entities.len(), links)];
    Ok(Imported {
        graph: g,
        types: new_types.into_values().collect(),
        messages,
    })
}

// ---------------- Maltego entity definitions (.entity, inside .mtz/.mtgx) ----------------

fn parse_entity_def(xml_text: &str) -> Option<EntityType> {
    let doc = roxmltree::Document::parse(xml_text).ok()?;
    let me = doc
        .descendants()
        .find(|n| n.is_element() && n.tag_name().name() == "MaltegoEntity")?;
    let mid = me.attribute("id")?;
    let id = from_maltego(mid);
    let name = me.attribute("displayName").unwrap_or(mid).to_string();
    let glyph: String = name
        .chars()
        .filter(|c| c.is_alphanumeric())
        .take(3)
        .collect::<String>()
        .to_uppercase();
    // deterministic colour from the id
    let h = mid
        .bytes()
        .fold(0u32, |a, b| a.wrapping_mul(31).wrapping_add(b as u32));
    let color = [
        (80 + h % 150) as u8,
        (80 + (h / 150) % 150) as u8,
        (80 + (h / 22500) % 150) as u8,
    ];
    Some(EntityType {
        id,
        name,
        category: me.attribute("category").unwrap_or("Imported").to_string(),
        color,
        glyph: if glyph.is_empty() { "?".into() } else { glyph },
        description: me.attribute("description").unwrap_or("").to_string(),
    })
}

// ---------------- readers ----------------

fn graph_from_entries(
    entries: &[(String, Vec<u8>)],
    known: &HashSet<String>,
) -> Result<Option<Imported>, String> {
    let mut graphs: Vec<&(String, Vec<u8>)> = entries
        .iter()
        .filter(|(n, _)| n.to_lowercase().ends_with(".graphml"))
        .collect();
    graphs.sort_by(|a, b| a.0.cmp(&b.0));
    if graphs.is_empty() {
        return Ok(None);
    }
    let mut total = Graph::default();
    let mut types: BTreeMap<String, EntityType> = BTreeMap::new();
    let mut messages = vec![];
    // custom entity definitions shipped with the graph
    for (n, b) in entries
        .iter()
        .filter(|(n, _)| n.to_lowercase().ends_with(".entity"))
    {
        if let Some(t) = parse_entity_def(&text_of(b)) {
            if !known.contains(&t.id) {
                types.insert(t.id.clone(), t);
            }
        } else {
            messages.push(format!("skipped entity definition {}", n));
        }
    }
    let mut x_off = 0.0f32;
    for (name, bytes) in graphs {
        let imp = read_graphml(&text_of(bytes), known)?;
        messages.push(format!("{}: {}", name, imp.messages.join(", ")));
        for t in imp.types {
            types.entry(t.id.clone()).or_insert(t);
        }
        // merge (multiple graphs side by side)
        let max_x = imp
            .graph
            .entities
            .values()
            .map(|e| e.pos[0])
            .fold(f32::MIN, f32::max);
        let mut remap: HashMap<Id, Id> = HashMap::new();
        for e in imp.graph.entities.values() {
            let (nid, _) = total.add_entity(&e.etype, &e.value, [e.pos[0] + x_off, e.pos[1]]);
            if let Some(t) = total.entities.get_mut(&nid) {
                t.props.extend(e.props.clone());
                if t.notes.is_empty() {
                    t.notes = e.notes.clone();
                }
                t.weight = e.weight;
                t.bookmark = t.bookmark.or(e.bookmark);
            }
            remap.insert(e.id, nid);
        }
        for l in imp.graph.links.values() {
            if let (Some(&a), Some(&b)) = (remap.get(&l.from), remap.get(&l.to)) {
                if let Some(id) = total.add_link(a, b, &l.label, l.manual) {
                    for s in &l.sources {
                        total.add_source(id, s.clone());
                    }
                }
            }
        }
        if max_x > f32::MIN {
            x_off += max_x + 400.0;
        }
    }
    Ok(Some(Imported {
        graph: total,
        types: types.into_values().collect(),
        messages,
    }))
}

/// .mtgx / .mtgl: a zip containing Graphs/*.graphml (+ optional entity definitions).
pub fn read_mtgx(
    path: &Path,
    password: Option<&str>,
    known: &HashSet<String>,
) -> Result<Imported, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    match zip_entries(f, password) {
        Ok(entries) => graph_from_entries(&entries, known)?.ok_or_else(|| {
            "no graph found inside this file (unsupported Maltego graph variant)".to_string()
        }),
        Err(e) if e == PASSWORD_REQUIRED => Err(e),
        Err(_) => {
            // Some exports are bare GraphML with a Maltego extension.
            let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
            read_graphml(&text, known)
        }
    }
}

/// .mtz: Maltego configuration bundle. Imports entity type definitions.
pub fn read_mtz(
    path: &Path,
    password: Option<&str>,
    known: &HashSet<String>,
) -> Result<Imported, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let entries = zip_entries(f, password)?;
    let mut types = vec![];
    let mut counts: BTreeMap<String, usize> = BTreeMap::new();
    for (n, b) in &entries {
        let top = n.split('/').next().unwrap_or("").to_string();
        *counts.entry(top).or_default() += 1;
        if n.to_lowercase().ends_with(".entity") {
            if let Some(t) = parse_entity_def(&text_of(b)) {
                if !known.contains(&t.id) {
                    types.push(t);
                }
            }
        }
    }
    let mut messages = vec![format!(
        "bundle contents: {}",
        counts
            .iter()
            .map(|(k, v)| format!("{} ({})", if k.is_empty() { "/" } else { k }, v))
            .collect::<Vec<_>>()
            .join(", ")
    )];
    messages.push(format!("{} new entity type(s) imported", types.len()));
    if counts.keys().any(|k| {
        k.eq_ignore_ascii_case("Machines")
            || k.eq_ignore_ascii_case("TransformRepositories")
            || k.eq_ignore_ascii_case("Servers")
    }) {
        messages.push("Maltego machines/transform servers use Maltego-specific scripting and servers; they are listed but not imported.".into());
    }
    let graph = graph_from_entries(&entries, known)?
        .map(|i| i.graph)
        .unwrap_or_default();
    Ok(Imported {
        graph,
        types,
        messages,
    })
}

/// Generic .zip (e.g. evidence/portable case exports): finds graphs, native files, or bundles inside.
pub fn read_zip(
    path: &Path,
    password: Option<&str>,
    known: &HashSet<String>,
) -> Result<Imported, String> {
    let f = std::fs::File::open(path).map_err(|e| e.to_string())?;
    let entries = zip_entries(f, password)?;
    // 1. native mThreads project inside
    for (n, b) in &entries {
        let l = n.to_lowercase();
        if l.ends_with(".mthx") || l.ends_with(".madhu") || l.ends_with(".lattice") {
            if let Ok(p) = serde_json::from_slice::<crate::io::Project>(b) {
                return Ok(Imported {
                    graph: p.graph,
                    types: p.custom_types,
                    messages: vec![format!("opened {} from archive", n)],
                });
            }
        }
    }
    // 2. nested Maltego graphs
    for (n, b) in &entries {
        let l = n.to_lowercase();
        if l.ends_with(".mtgx") || l.ends_with(".mtgl") {
            let inner = zip_entries(Cursor::new(b.clone()), password)?;
            if let Some(mut imp) = graph_from_entries(&inner, known)? {
                imp.messages.insert(0, format!("opened {} from archive", n));
                return Ok(imp);
            }
        }
    }
    // 3. GraphML directly in the archive
    if let Some(imp) = graph_from_entries(&entries, known)? {
        return Ok(imp);
    }
    let names: Vec<&str> = entries.iter().take(15).map(|(n, _)| n.as_str()).collect();
    Err(format!(
        "no graph found in archive. It contains: {}",
        names.join(", ")
    ))
}

// ---------------- writer ----------------

fn graphml_maltego(g: &Graph) -> String {
    let mut s = String::new();
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"no\"?>\n");
    s.push_str("<graphml xmlns=\"http://graphml.graphdrawing.org/xmlns\" xmlns:xsi=\"http://www.w3.org/2001/XMLSchema-instance\" xsi:schemaLocation=\"http://graphml.graphdrawing.org/xmlns http://www.yworks.com/xml/schema/graphml/1.1/ygraphml.xsd\">\n");
    s.push_str("  <key attr.name=\"MaltegoEntity\" for=\"node\" id=\"d0\"/>\n  <key for=\"node\" id=\"d1\" yfiles.type=\"nodegraphics\"/>\n  <key attr.name=\"MaltegoLink\" for=\"edge\" id=\"d2\"/>\n  <key for=\"edge\" id=\"d3\" yfiles.type=\"edgegraphics\"/>\n");
    s.push_str("  <graph edgedefault=\"directed\" id=\"G\">\n");
    let prop = |name: &str, display: &str, v: &str| -> String {
        format!(
            "          <mtg:Property displayName=\"{}\" hidden=\"false\" name=\"{}\" nullable=\"true\" readonly=\"false\" type=\"string\">\n            <mtg:Value>{}</mtg:Value>\n          </mtg:Property>\n",
            xml(display),
            xml(name),
            xml(v)
        )
    };
    for e in g.entities.values() {
        let (mtype, main) = to_maltego(&e.etype);
        let value = if e.etype == "AS" {
            e.value.trim_start_matches(['A', 'S', 'a', 's']).to_string()
        } else {
            e.value.clone()
        };
        s.push_str(&format!("    <node id=\"n{}\">\n      <data key=\"d0\">\n        <mtg:MaltegoEntity xmlns:mtg=\"http://maltego.paterva.com/xml/mtgx\" type=\"{}\">\n          <mtg:Properties>\n", e.id, xml(&mtype)));
        s.push_str(&prop(main, "Value", &value));
        for (k, v) in &e.props {
            if k != main {
                s.push_str(&prop(k, k, v));
            }
        }
        if !e.notes.is_empty() {
            s.push_str(&prop("notes#", "Notes", &e.notes));
        }
        if let Some(b) = e.bookmark {
            s.push_str(&prop("bookmark#", "Bookmark", &b.to_string()));
        }
        s.push_str("          </mtg:Properties>\n");
        if e.weight != 0 {
            s.push_str(&format!(
                "          <mtg:Weight>{}</mtg:Weight>\n",
                e.weight
            ));
        }
        s.push_str("        </mtg:MaltegoEntity>\n      </data>\n");
        s.push_str(&format!(
            "      <data key=\"d1\">\n        <mtg:EntityRenderer xmlns:mtg=\"http://maltego.paterva.com/xml/mtgx\">\n          <mtg:Position x=\"{:.1}\" y=\"{:.1}\"/>\n        </mtg:EntityRenderer>\n      </data>\n    </node>\n",
            e.pos[0], e.pos[1]
        ));
    }
    for l in g.links.values() {
        let ltype = if l.manual {
            "maltego.link.manual-link"
        } else {
            "maltego.link.transform-link"
        };
        s.push_str(&format!(
            "    <edge id=\"e{}\" source=\"n{}\" target=\"n{}\">\n      <data key=\"d2\">\n        <mtg:MaltegoLink xmlns:mtg=\"http://maltego.paterva.com/xml/mtgx\" type=\"{}\">\n          <mtg:Properties>\n",
            l.id, l.from, l.to, ltype
        ));
        s.push_str(&prop("maltego.link.manual.type", "Label", &l.label));
        s.push_str(&prop("maltego.link.show-label", "Show Label", "0"));
        if !l.sources.is_empty() {
            let json = serde_json::to_string(&l.sources).unwrap_or_default();
            s.push_str(&prop("mthreads.source", "Source", &l.sources_text()));
            s.push_str(&prop(SOURCES_PROP, "Source data", &json));
        }
        s.push_str(
            "          </mtg:Properties>\n        </mtg:MaltegoLink>\n      </data>\n    </edge>\n",
        );
    }
    s.push_str("  </graph>\n</graphml>\n");
    s
}

fn entity_def_xml(t: &EntityType) -> String {
    let (mid, main) = to_maltego(&t.id);
    format!(
        "<MaltegoEntity id=\"{id}\" displayName=\"{name}\" displayNamePlural=\"{name}s\" description=\"{desc}\" category=\"{cat}\" smallIconResource=\"Unknown\" largeIconResource=\"Unknown\" allowedRoot=\"true\" conversionOrder=\"2147483647\" visible=\"true\">\n  <Properties value=\"{main}\" displayValue=\"{main}\">\n    <Groups/>\n    <Fields>\n      <Field name=\"{main}\" type=\"string\" nullable=\"true\" hidden=\"false\" readonly=\"false\" description=\"\" displayName=\"{name}\"/>\n    </Fields>\n  </Properties>\n</MaltegoEntity>\n",
        id = xml(&mid),
        name = xml(&t.name),
        desc = xml(&t.description),
        cat = xml(&t.category),
        main = main
    )
}

/// Write a Maltego-style graph archive (.mtgx or .mtgl).
pub fn write_mtgx(
    path: &Path,
    g: &Graph,
    types: &HashMap<String, EntityType>,
) -> Result<(), String> {
    let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut z = zip::ZipWriter::new(f);
    let opt = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    let put =
        |z: &mut zip::ZipWriter<std::fs::File>, name: &str, data: &[u8]| -> Result<(), String> {
            z.start_file(name, opt).map_err(|e| e.to_string())?;
            z.write_all(data).map_err(|e| e.to_string())
        };
    put(&mut z, "Version.properties", b"#Created by mThreads\nmaltego.client.version=4.8.0\nmaltego.graph.version=1.2\nmaltego.client.name=mThreads\n")?;
    put(
        &mut z,
        "Graphs/Graph1.graphml",
        graphml_maltego(g).as_bytes(),
    )?;
    put(&mut z, "Graphs/Graph1.properties", b"#Graph properties\n")?;
    // definitions for types Maltego doesn't have
    let used: HashSet<&String> = g.entities.values().map(|e| &e.etype).collect();
    for t in used {
        if MAP.iter().any(|m| m.1 == t) || t == "SocialProfile" {
            continue;
        }
        if let Some(def) = types.get(t) {
            let (mid, _) = to_maltego(t);
            put(
                &mut z,
                &format!("Entities/{}.entity", mid),
                entity_def_xml(def).as_bytes(),
            )?;
        }
    }
    z.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn known() -> HashSet<String> {
        crate::model::builtin_types()
            .into_iter()
            .map(|t| t.id)
            .collect()
    }

    #[test]
    fn type_mapping_round_trips() {
        for (m, ours, _) in MAP {
            assert_eq!(from_maltego(m), *ours);
        }
        assert_eq!(from_maltego("maltego.affiliation.Twitter"), "SocialProfile");
        assert_eq!(to_maltego("Domain").0, "maltego.Domain");
        assert_eq!(to_maltego("Vehicle").0, "mthreads.Vehicle");
        assert_eq!(from_maltego("mthreads.Vehicle"), "Vehicle");
        assert_eq!(from_maltego(&to_maltego("Video").0), "Video");
        assert_eq!(to_maltego("acme.Vehicle").0, "acme.Vehicle");
    }

    #[test]
    fn reads_maltego_style_graphml() {
        let xml = r#"<?xml version="1.0"?>
<graphml xmlns="http://graphml.graphdrawing.org/xmlns">
 <key attr.name="MaltegoEntity" for="node" id="d0"/>
 <graph edgedefault="directed" id="G">
  <node id="n0"><data key="d0"><mtg:MaltegoEntity xmlns:mtg="http://maltego.paterva.com/xml/mtgx" type="maltego.Domain"><mtg:Properties>
   <mtg:Property name="fqdn" type="string"><mtg:Value>example.com</mtg:Value></mtg:Property>
   <mtg:Property name="whois-info" type="string"><mtg:Value>Registrar X</mtg:Value></mtg:Property>
  </mtg:Properties><mtg:Weight>7</mtg:Weight></mtg:MaltegoEntity></data>
  <data key="d1"><mtg:EntityRenderer xmlns:mtg="http://maltego.paterva.com/xml/mtgx"><mtg:Position x="10.0" y="-5.0"/></mtg:EntityRenderer></data></node>
  <node id="n1"><data key="d0"><mtg:MaltegoEntity xmlns:mtg="http://maltego.paterva.com/xml/mtgx" type="maltego.AS"><mtg:Properties>
   <mtg:Property name="as.number" type="int"><mtg:Value>13335</mtg:Value></mtg:Property></mtg:Properties></mtg:MaltegoEntity></data></node>
  <node id="n2"><data key="d0"><mtg:MaltegoEntity xmlns:mtg="http://maltego.paterva.com/xml/mtgx" type="acme.Vehicle"><mtg:Properties>
   <mtg:Property name="plate" type="string"><mtg:Value>MH12</mtg:Value></mtg:Property></mtg:Properties></mtg:MaltegoEntity></data></node>
  <edge id="e0" source="n0" target="n1"><data key="d2"><mtg:MaltegoLink xmlns:mtg="http://maltego.paterva.com/xml/mtgx" type="maltego.link.manual-link"><mtg:Properties>
   <mtg:Property name="maltego.link.manual.type" type="string"><mtg:Value>hosted by</mtg:Value></mtg:Property></mtg:Properties></mtg:MaltegoLink></data></edge>
 </graph>
</graphml>"#;
        let imp = read_graphml(xml, &known()).unwrap();
        let g = &imp.graph;
        let d = g.entities[&g.find("Domain", "example.com").unwrap()].clone();
        assert_eq!(d.weight, 7);
        assert_eq!(d.pos, [10.0, -5.0]);
        assert_eq!(d.props["whois-info"], "Registrar X");
        assert!(g.find("AS", "AS13335").is_some());
        assert!(g.find("acme.Vehicle", "MH12").is_some());
        assert_eq!(
            imp.types.len(),
            1,
            "unknown type should be offered as a new entity type"
        );
        let l = g.links.values().next().unwrap();
        assert_eq!(l.label, "hosted by");
        assert!(l.manual);
    }

    #[test]
    fn mtgx_write_then_read_preserves_graph() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Domain", "example.com", [1.0, 2.0]);
        let (b, _) = g.add_entity("AS", "AS13335", [3.0, 4.0]);
        let (c, _) = g.add_entity("EmailAddress", "x@example.com", [5.0, 6.0]);
        g.entities.get_mut(&a).unwrap().notes = "important".into();
        g.entities.get_mut(&a).unwrap().bookmark = Some(2);
        g.entities
            .get_mut(&c)
            .unwrap()
            .props
            .insert("source".into(), "whois".into());
        let source = crate::model::Source {
            name: "To AS".into(),
            via: "stat.ripe.net".into(),
            last: "2027-01-02T02:07:14Z".into(),
            ..Default::default()
        };
        g.add_link_from(a, b, "announced by", false, source);
        g.add_link(a, c, "contact", true);
        let types: HashMap<String, EntityType> = crate::model::builtin_types()
            .into_iter()
            .map(|t| (t.id.clone(), t))
            .collect();
        let path = std::env::temp_dir().join(format!("mthreads_test_{}.mtgx", std::process::id()));
        write_mtgx(&path, &g, &types).unwrap();
        let back = read_mtgx(&path, None, &known()).unwrap().graph;
        let _ = std::fs::remove_file(&path);
        assert_eq!(back.entities.len(), 3);
        assert_eq!(back.links.len(), 2);
        let sources =
            |g: &Graph| -> Vec<_> { g.links.values().map(|l| l.sources.clone()).collect() };
        assert_eq!(sources(&back), sources(&g));
        let a2 = &back.entities[&back.find("Domain", "example.com").unwrap()];
        assert_eq!(a2.notes, "important");
        assert_eq!(a2.bookmark, Some(2));
        assert_eq!(a2.pos, [1.0, 2.0]);
        assert!(back.find("AS", "AS13335").is_some());
        let c2 = &back.entities[&back.find("EmailAddress", "x@example.com").unwrap()];
        assert_eq!(c2.props["source"], "whois");
    }

    #[test]
    fn plain_graphml_from_other_tools() {
        let xml = r#"<graphml xmlns="http://graphml.graphdrawing.org/xmlns">
  <key id="k0" for="node" attr.name="label" attr.type="string"/>
  <key id="k1" for="edge" attr.name="label" attr.type="string"/>
  <graph edgedefault="directed">
    <node id="a"><data key="k0">8.8.8.8</data></node>
    <node id="b"><data key="k0">dns.google</data></node>
    <edge source="a" target="b"><data key="k1">PTR</data></edge>
  </graph></graphml>"#;
        let g = read_graphml(xml, &known()).unwrap().graph;
        assert!(g.find("IPv4", "8.8.8.8").is_some());
        assert!(g.find("Domain", "dns.google").is_some());
        assert_eq!(g.links.values().next().unwrap().label, "PTR");
    }
}
