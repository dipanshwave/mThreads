//! Save/load, import and export (CSV, GraphML, SVG, HTML report).

use crate::model::{EntityType, Graph, Link, BOOKMARKS};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::fmt::Write as _;
use std::path::Path;

#[derive(Serialize, Deserialize)]
pub struct Project {
    pub app: String,
    pub version: u32,
    pub graph: Graph,
    pub pan: [f32; 2],
    pub zoom: f32,
    #[serde(default)]
    pub custom_types: Vec<EntityType>,
}

pub fn save(path: &Path, p: &Project) -> Result<(), String> {
    let s = serde_json::to_string_pretty(p).map_err(|e| e.to_string())?;
    std::fs::write(path, s).map_err(|e| e.to_string())
}

pub fn load(path: &Path) -> Result<Project, String> {
    let s = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
    serde_json::from_str(&s).map_err(|e| format!("not an mThreads graph: {}", e))
}

fn type_name(types: &HashMap<String, EntityType>, id: &str) -> String {
    types
        .get(id)
        .map(|t| t.name.clone())
        .unwrap_or_else(|| id.to_string())
}

pub fn export_entities_csv(path: &Path, g: &Graph) -> Result<(), String> {
    let mut w = csv::Writer::from_path(path).map_err(|e| e.to_string())?;
    w.write_record([
        "id",
        "type",
        "value",
        "properties",
        "notes",
        "bookmark",
        "weight",
        "created",
    ])
    .map_err(|e| e.to_string())?;
    for e in g.entities.values() {
        let props = e
            .props
            .iter()
            .map(|(k, v)| format!("{}={}", k, v))
            .collect::<Vec<_>>()
            .join("; ");
        let bm = e
            .bookmark
            .map(|b| BOOKMARKS[b % BOOKMARKS.len()].0)
            .unwrap_or("");
        w.write_record([
            e.id.to_string(),
            e.etype.clone(),
            e.value.clone(),
            props,
            e.notes.clone(),
            bm.to_string(),
            e.weight.to_string(),
            e.created.clone(),
        ])
        .map_err(|e| e.to_string())?;
    }
    w.flush().map_err(|e| e.to_string())
}

pub fn export_links_csv(path: &Path, g: &Graph) -> Result<(), String> {
    let mut w = csv::Writer::from_path(path).map_err(|e| e.to_string())?;
    let mut head = vec![
        "from_type",
        "from_value",
        "label",
        "to_type",
        "to_value",
        "manual",
    ];
    head.extend(Link::SOURCE_COLUMNS);
    w.write_record(head).map_err(|e| e.to_string())?;
    for l in g.links.values() {
        let (Some(a), Some(b)) = (g.entities.get(&l.from), g.entities.get(&l.to)) else {
            continue;
        };
        let mut row = vec![
            a.etype.clone(),
            a.value.clone(),
            l.label.clone(),
            b.etype.clone(),
            b.value.clone(),
            l.manual.to_string(),
        ];
        row.extend(l.source_cells());
        w.write_record(row).map_err(|e| e.to_string())?;
    }
    w.flush().map_err(|e| e.to_string())
}

pub fn xml(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&apos;")
}

pub fn export_graphml(path: &Path, g: &Graph) -> Result<(), String> {
    let mut s = String::new();
    s.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<graphml xmlns=\"http://graphml.graphdrawing.org/xmlns\">\n");
    for (id, name, f) in [
        ("type", "type", "node"),
        ("value", "value", "node"),
        ("props", "properties", "node"),
        ("notes", "notes", "node"),
        ("x", "x", "node"),
        ("y", "y", "node"),
        ("label", "label", "edge"),
        ("sources", "sources", "edge"),
        ("source", "source", "edge"),
        ("via", "via", "edge"),
        ("retrieved_utc", "retrieved_utc", "edge"),
        ("dates_in_data", "dates_in_data", "edge"),
    ] {
        let _ = writeln!(
            s,
            "  <key id=\"{}\" for=\"{}\" attr.name=\"{}\" attr.type=\"string\"/>",
            id, f, name
        );
    }
    s.push_str("  <graph id=\"G\" edgedefault=\"directed\">\n");
    for e in g.entities.values() {
        let props = serde_json::to_string(&e.props).unwrap_or_default();
        let _ = writeln!(
            s,
            "    <node id=\"n{}\"><data key=\"type\">{}</data><data key=\"value\">{}</data><data key=\"props\">{}</data><data key=\"notes\">{}</data><data key=\"x\">{}</data><data key=\"y\">{}</data></node>",
            e.id, xml(&e.etype), xml(&e.value), xml(&props), xml(&e.notes), e.pos[0], e.pos[1]
        );
    }
    for l in g.links.values() {
        let _ = write!(
            s,
            "    <edge id=\"e{}\" source=\"n{}\" target=\"n{}\"><data key=\"label\">{}</data>",
            l.id,
            l.from,
            l.to,
            xml(&l.label)
        );
        if !l.sources.is_empty() {
            // the full record for mThreads, and readable columns for other programs
            let json = serde_json::to_string(&l.sources).unwrap_or_default();
            let _ = write!(s, "<data key=\"sources\">{}</data>", xml(&json));
            for (k, v) in Link::SOURCE_COLUMNS.iter().zip(l.source_cells()) {
                let _ = write!(s, "<data key=\"{k}\">{}</data>", xml(&v));
            }
        }
        s.push_str("</edge>\n");
    }
    s.push_str("  </graph>\n</graphml>\n");
    std::fs::write(path, s).map_err(|e| e.to_string())
}

/// Export as GEXF 1.3 (Gephi), with `viz` colours from the entity types and positions from `pos`.
pub fn export_gexf(
    path: &Path,
    g: &Graph,
    types: &HashMap<String, EntityType>,
) -> Result<(), String> {
    let mut s = String::new();
    s.push_str(
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
         <gexf xmlns=\"http://gexf.net/1.3\" xmlns:viz=\"http://gexf.net/1.3/viz\" version=\"1.3\">\n\
         <meta><creator>mThreads</creator></meta>\n\
         <graph mode=\"static\" defaultedgetype=\"directed\">\n\
         <attributes class=\"node\">\n\
         <attribute id=\"0\" title=\"type\" type=\"string\"/>\n\
         <attribute id=\"1\" title=\"properties\" type=\"string\"/>\n\
         <attribute id=\"2\" title=\"notes\" type=\"string\"/>\n\
         </attributes>\n<nodes>\n",
    );
    for e in g.entities.values() {
        let props = serde_json::to_string(&e.props).unwrap_or_default();
        let c = types
            .get(&e.etype)
            .map(|t| t.color)
            .unwrap_or([128, 128, 128]);
        let _ = writeln!(
            s,
            "<node id=\"n{}\" label=\"{}\"><attvalues><attvalue for=\"0\" value=\"{}\"/><attvalue for=\"1\" value=\"{}\"/><attvalue for=\"2\" value=\"{}\"/></attvalues><viz:color r=\"{}\" g=\"{}\" b=\"{}\"/><viz:position x=\"{}\" y=\"{}\" z=\"0\"/></node>",
            e.id,
            xml(&e.value),
            xml(&e.etype),
            xml(&props),
            xml(&e.notes),
            c[0],
            c[1],
            c[2],
            e.pos[0],
            e.pos[1]
        );
    }
    s.push_str("</nodes>\n<edges>\n");
    for l in g.links.values() {
        let _ = write!(
            s,
            "<edge id=\"e{}\" source=\"n{}\" target=\"n{}\" label=\"{}\">",
            l.id,
            l.from,
            l.to,
            xml(&l.label)
        );
        if let Some(c) = l.color {
            let _ = write!(s, "<viz:color r=\"{}\" g=\"{}\" b=\"{}\"/>", c[0], c[1], c[2]);
        }
        s.push_str("</edge>\n");
    }
    s.push_str("</edges>\n</graph>\n</gexf>\n");
    std::fs::write(path, s).map_err(|e| e.to_string())
}

fn hex(c: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", c[0], c[1], c[2])
}

/// Render the graph as a standalone SVG image.
pub fn svg(g: &Graph, types: &HashMap<String, EntityType>, dark: bool) -> String {
    let (bg, fg, line) = if dark {
        ("#1b1e24", "#e6e6e6", "#7a8290")
    } else {
        ("#ffffff", "#222222", "#8a8f99")
    };
    if g.entities.is_empty() {
        return format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"400\" height=\"100\"><rect width=\"100%\" height=\"100%\" fill=\"{}\"/></svg>", bg);
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for e in g.entities.values() {
        x0 = x0.min(e.pos[0]);
        y0 = y0.min(e.pos[1]);
        x1 = x1.max(e.pos[0]);
        y1 = y1.max(e.pos[1]);
    }
    let pad = 120.0;
    let (w, h) = (x1 - x0 + pad * 2.0, y1 - y0 + pad * 2.0);
    let tx = |x: f32| x - x0 + pad;
    let ty = |y: f32| y - y0 + pad;
    let mut s = String::new();
    let _ = writeln!(
        s,
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{:.0}\" height=\"{:.0}\" viewBox=\"0 0 {:.0} {:.0}\" font-family=\"Segoe UI, DejaVu Sans, Arial, sans-serif\">",
        w, h, w, h
    );
    let _ = writeln!(s, "<defs><marker id=\"arr\" viewBox=\"0 0 10 10\" refX=\"10\" refY=\"5\" markerWidth=\"7\" markerHeight=\"7\" orient=\"auto-start-reverse\"><path d=\"M0,0 L10,5 L0,10 z\" fill=\"{}\"/></marker></defs>", line);
    let _ = writeln!(s, "<rect width=\"100%\" height=\"100%\" fill=\"{}\"/>", bg);
    let r = 20.0;
    for l in g.links.values() {
        let (Some(a), Some(b)) = (g.entities.get(&l.from), g.entities.get(&l.to)) else {
            continue;
        };
        let (dx, dy) = (b.pos[0] - a.pos[0], b.pos[1] - a.pos[1]);
        let d = (dx * dx + dy * dy).sqrt().max(1.0);
        let (ux, uy) = (dx / d, dy / d);
        let (sx, sy) = (tx(a.pos[0]) + ux * r, ty(a.pos[1]) + uy * r);
        let (ex, ey) = (tx(b.pos[0]) - ux * (r + 2.0), ty(b.pos[1]) - uy * (r + 2.0));
        let col = l.color.map(hex).unwrap_or_else(|| line.to_string());
        let dash = if l.manual {
            " stroke-dasharray=\"6,4\""
        } else {
            ""
        };
        let _ = writeln!(
            s,
            "<line x1=\"{:.1}\" y1=\"{:.1}\" x2=\"{:.1}\" y2=\"{:.1}\" stroke=\"{}\" stroke-width=\"{:.1}\"{} marker-end=\"url(#arr)\"/>",
            sx, sy, ex, ey, col, l.thickness, dash
        );
        if !l.label.is_empty() {
            let _ = writeln!(
                s,
                "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"9\" fill=\"{}\" text-anchor=\"middle\" opacity=\"0.8\">{}</text>",
                (sx + ex) / 2.0,
                (sy + ey) / 2.0 - 3.0,
                fg,
                xml(&l.label)
            );
        }
    }
    for e in g.entities.values() {
        let t = types.get(&e.etype);
        let col = t.map(|t| hex(t.color)).unwrap_or_else(|| "#888888".into());
        let glyph = t.map(|t| t.glyph.clone()).unwrap_or_default();
        let (x, y) = (tx(e.pos[0]), ty(e.pos[1]));
        if let Some(b) = e.bookmark {
            let _ = writeln!(s, "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{:.1}\" fill=\"none\" stroke=\"{}\" stroke-width=\"3\"/>", x, y, r + 4.0, hex(BOOKMARKS[b % 5].1));
        }
        let _ = writeln!(
            s,
            "<circle cx=\"{:.1}\" cy=\"{:.1}\" r=\"{}\" fill=\"{}\" stroke=\"#00000055\"/>",
            x, y, r, col
        );
        let _ = writeln!(s, "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"10\" font-weight=\"bold\" fill=\"#ffffff\" text-anchor=\"middle\">{}</text>", x, y + 3.5, xml(&glyph));
        let label: String = e.value.chars().take(40).collect();
        let _ = writeln!(s, "<text x=\"{:.1}\" y=\"{:.1}\" font-size=\"11\" fill=\"{}\" text-anchor=\"middle\">{}</text>", x, y + r + 14.0, fg, xml(&label));
    }
    s.push_str("</svg>\n");
    s
}

pub fn export_svg(
    path: &Path,
    g: &Graph,
    types: &HashMap<String, EntityType>,
    dark: bool,
) -> Result<(), String> {
    std::fs::write(path, svg(g, types, dark)).map_err(|e| e.to_string())
}

/// Shown wherever entities flagged by [`Graph::shared`] are listed.
pub const SHARED_NOTE: &str = "Many different things lead to these entities. If they are shared, such as a hosting provider's IP address, a CDN or a large mail server, links through them do not show that the entities are related.";

pub fn export_html(
    path: &Path,
    g: &Graph,
    types: &HashMap<String, EntityType>,
    title: &str,
    shared_min: usize,
) -> Result<(), String> {
    let mut by_type: BTreeMap<String, Vec<&crate::model::Entity>> = BTreeMap::new();
    for e in g.entities.values() {
        by_type
            .entry(type_name(types, &e.etype))
            .or_default()
            .push(e);
    }
    let mut s = String::new();
    let _ = write!(
        s,
        "<!DOCTYPE html><html><head><meta charset=\"utf-8\"><title>{t}</title><style>
body{{font-family:Segoe UI,DejaVu Sans,Arial,sans-serif;margin:32px;color:#222;max-width:1200px}}
h1{{margin-bottom:4px}} .meta{{color:#666;margin-bottom:24px}}
table{{border-collapse:collapse;width:100%;margin:8px 0 28px}} th,td{{border:1px solid #ddd;padding:6px 8px;text-align:left;vertical-align:top;font-size:13px}}
th{{background:#f3f4f6}} .graph{{border:1px solid #ddd;overflow:auto;max-height:800px;margin-bottom:24px}} .graph svg{{max-width:100%;height:auto}}
.props{{color:#555;font-size:12px;white-space:pre-wrap}} .chip{{display:inline-block;padding:2px 8px;border-radius:10px;background:#eef;margin:2px;font-size:12px}}
</style></head><body><h1>{t}</h1><div class=\"meta\">Generated {d} · {n} entities · {m} links</div>",
        t = xml(title),
        d = chrono::Local::now().format("%Y-%m-%d %H:%M"),
        n = g.entities.len(),
        m = g.links.len()
    );
    s.push_str("<h2>Summary</h2><div>");
    for (t, v) in &by_type {
        let _ = write!(s, "<span class=\"chip\">{}: {}</span>", xml(t), v.len());
    }
    s.push_str("</div><h2>Graph</h2><div class=\"graph\">");
    s.push_str(&svg(g, types, false));
    s.push_str("</div>");
    let bookmarked: Vec<_> = g
        .entities
        .values()
        .filter(|e| e.bookmark.is_some() || !e.notes.is_empty())
        .collect();
    if !bookmarked.is_empty() {
        s.push_str("<h2>Bookmarked &amp; annotated</h2><table><tr><th>Type</th><th>Value</th><th>Bookmark</th><th>Notes</th></tr>");
        for e in bookmarked {
            let _ = write!(
                s,
                "<tr><td>{}</td><td>{}</td><td>{}</td><td class=\"props\">{}</td></tr>",
                xml(&type_name(types, &e.etype)),
                xml(&e.value),
                e.bookmark.map(|b| BOOKMARKS[b % 5].0).unwrap_or(""),
                xml(&e.notes)
            );
        }
        s.push_str("</table>");
    }
    let shared = g.shared(shared_min);
    if !shared.is_empty() {
        let _ = write!(
            s,
            "<h2>Shared entities</h2><p>{}</p><table><tr><th>Type</th><th>Value</th><th>Linked to</th></tr>",
            SHARED_NOTE
        );
        for (id, n) in &shared {
            let e = &g.entities[id];
            let _ = write!(
                s,
                "<tr><td>{}</td><td>{}</td><td>{} different entities</td></tr>",
                xml(&type_name(types, &e.etype)),
                xml(&e.value),
                n
            );
        }
        s.push_str("</table>");
    }
    s.push_str("<h2>Entities</h2>");
    for (t, mut v) in by_type {
        v.sort_by_key(|e| e.value.to_lowercase());
        let _ = write!(
            s,
            "<h3>{} ({})</h3><table><tr><th>Value</th><th>Properties</th><th>Notes</th></tr>",
            xml(&t),
            v.len()
        );
        for e in v {
            let props = e
                .props
                .iter()
                .map(|(k, v)| format!("{}: {}", k, v))
                .collect::<Vec<_>>()
                .join("\n");
            let _ = write!(
                s,
                "<tr><td>{}</td><td class=\"props\">{}</td><td class=\"props\">{}</td></tr>",
                xml(&e.value),
                xml(&props),
                xml(&e.notes)
            );
        }
        s.push_str("</table>");
    }
    s.push_str("<h2>Links</h2><table><tr><th>From</th><th>Relationship</th><th>To</th><th>Source</th></tr>");
    for l in g.links.values() {
        let (Some(a), Some(b)) = (g.entities.get(&l.from), g.entities.get(&l.to)) else {
            continue;
        };
        let _ = write!(
            s,
            "<tr><td>{} <small>({})</small></td><td>{}</td><td>{} <small>({})</small></td><td class=\"props\">{}</td></tr>",
            xml(&a.value),
            xml(&type_name(types, &a.etype)),
            xml(&l.label),
            xml(&b.value),
            xml(&type_name(types, &b.etype)),
            xml(&l.sources_text())
        );
    }
    s.push_str("</table></body></html>");
    std::fs::write(path, s).map_err(|e| e.to_string())
}

pub fn read_csv(path: &Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    let mut r = csv::ReaderBuilder::new()
        .flexible(true)
        .has_headers(false)
        .from_path(path)
        .map_err(|e| e.to_string())?;
    let mut rows: Vec<Vec<String>> = vec![];
    for rec in r.records() {
        let rec = rec.map_err(|e| e.to_string())?;
        rows.push(rec.iter().map(|x| x.to_string()).collect());
    }
    if rows.is_empty() {
        return Err("empty file".into());
    }
    let headers = rows.remove(0);
    Ok((headers, rows))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Source;

    #[test]
    fn gexf_export_parses_with_nodes_and_edges() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Domain", "a&b.example", [1.5, 2.5]);
        let (b, _) = g.add_entity("IPv4", "192.0.2.1", [0.0, 0.0]);
        g.add_link_from(a, b, "A <record>", false, Source::default());
        let types: HashMap<String, EntityType> = crate::model::builtin_types()
            .into_iter()
            .map(|t| (t.id.clone(), t))
            .collect();
        let path = std::env::temp_dir().join(format!("mthreads_gexf_{}.gexf", std::process::id()));
        export_gexf(&path, &g, &types).unwrap();
        let text = std::fs::read_to_string(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        let doc = roxmltree::Document::parse(&text).unwrap();
        let ns = "http://gexf.net/1.3";
        let nodes = doc.descendants().filter(|n| n.has_tag_name((ns, "node"))).count();
        let edges = doc.descendants().filter(|n| n.has_tag_name((ns, "edge"))).count();
        assert_eq!(nodes, 2);
        assert_eq!(edges, 1);
        assert!(text.contains("label=\"a&amp;b.example\""));
    }

    #[test]
    fn project_save_load_round_trip() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Domain", "example.com", [1.0, 2.0]);
        let (b, _) = g.add_entity("IPv4", "192.0.2.1", [0.0, 0.0]);
        let source = Source {
            name: "To IP Address [DNS]".into(),
            via: "dns.google".into(),
            first: "2026-12-01T10:00:00Z".into(),
            last: "2027-01-02T02:07:14Z".into(),
            ..Default::default()
        };
        g.add_link_from(a, b, "A record", false, source);
        let p = Project {
            app: "mThreads".into(),
            version: 1,
            graph: g,
            pan: [3.0, 4.0],
            zoom: 0.5,
            custom_types: vec![],
        };
        let path = std::env::temp_dir().join(format!("mthreads_test_{}.mthx", std::process::id()));
        save(&path, &p).unwrap();
        let back = load(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(back.graph.entities.len(), 2);
        assert_eq!(back.graph.links, p.graph.links);
        assert_eq!(back.pan, [3.0, 4.0]);
    }

    #[test]
    fn graphs_without_sources_still_open() {
        let link: Link =
            serde_json::from_str(r#"{"id":3,"from":1,"to":2,"label":"A record"}"#).unwrap();
        assert!(link.sources.is_empty());
        assert_eq!(link.sources_text(), "Source not recorded");
        assert_eq!(link.source_cells(), ["", "", "", ""]);
    }

    #[test]
    fn link_exports_include_sources() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Domain", "example.com", [0.0, 0.0]);
        let (b, _) = g.add_entity("DNSName", "www.example.com", [0.0, 0.0]);
        let source = Source {
            name: "Certificates".into(),
            via: "crt.sh".into(),
            first: "2027-01-02T02:07:14Z".into(),
            last: "2027-01-02T02:07:14Z".into(),
            observed: "certificates valid 2019-01-02 to 2020-01-02".into(),
            ..Default::default()
        };
        g.add_link_from(a, b, "Certificate", false, source);
        let base = std::env::temp_dir().join(format!("mthreads_links_{}", std::process::id()));
        let (csv, html, graphml) = (
            base.with_extension("csv"),
            base.with_extension("html"),
            base.with_extension("graphml"),
        );
        export_links_csv(&csv, &g).unwrap();
        export_html(&html, &g, &HashMap::new(), "t", 1).unwrap();
        export_graphml(&graphml, &g).unwrap();
        let read = |p: &Path| {
            let t = std::fs::read_to_string(p).unwrap();
            let _ = std::fs::remove_file(p);
            t
        };
        let t = read(&csv);
        assert!(t.contains("Certificates,crt.sh,2027-01-02T02:07:14Z,certificates valid 2019"));
        let t = read(&html);
        assert!(t.contains("via crt.sh, retrieved 2027-01-02 02:07:14 UTC, certificates valid"));
        assert!(t.contains("<h2>Shared entities</h2>"));
        let back = crate::formats::maltego::read_graphml(&read(&graphml), &Default::default());
        let back = back.unwrap().graph;
        assert_eq!(
            back.links.values().next().unwrap().sources,
            g.links.values().next().unwrap().sources
        );
    }

    #[test]
    fn svg_escapes_values() {
        let mut g = Graph::default();
        g.add_entity("Phrase", "<script>&", [0.0, 0.0]);
        let s = svg(&g, &HashMap::new(), false);
        assert!(s.contains("&lt;script&gt;&amp;"));
        assert!(!s.contains("<script>"));
    }
}
