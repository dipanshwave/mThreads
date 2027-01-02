//! Minimal .xlsx writer (two sheets: Entities and Links) using inline strings.

use crate::io::xml;
use crate::model::{EntityType, Graph, BOOKMARKS};
use std::collections::HashMap;
use std::io::Write;
use std::path::Path;

fn col(mut n: usize) -> String {
    let mut s = String::new();
    n += 1;
    while n > 0 {
        let r = (n - 1) % 26;
        s.insert(0, (b'A' + r as u8) as char);
        n = (n - 1) / 26;
    }
    s
}

fn clean(s: &str) -> String {
    // strip characters XML 1.0 forbids; Excel caps a cell at 32767 chars
    let t: String = s
        .chars()
        .filter(|c| matches!(*c, '\t' | '\n' | '\r') || *c >= ' ')
        .take(32000)
        .collect();
    xml(&t)
}

fn sheet(rows: &[Vec<String>]) -> String {
    let mut s = String::from("<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<worksheet xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\"><sheetData>");
    for (ri, row) in rows.iter().enumerate() {
        s.push_str(&format!("<row r=\"{}\">", ri + 1));
        for (ci, v) in row.iter().enumerate() {
            s.push_str(&format!(
                "<c r=\"{}{}\" t=\"inlineStr\"><is><t xml:space=\"preserve\">{}</t></is></c>",
                col(ci),
                ri + 1,
                clean(v)
            ));
        }
        s.push_str("</row>");
    }
    s.push_str("</sheetData></worksheet>");
    s
}

pub fn write(path: &Path, g: &Graph, types: &HashMap<String, EntityType>) -> Result<(), String> {
    let tname = |t: &str| {
        types
            .get(t)
            .map(|x| x.name.clone())
            .unwrap_or_else(|| t.to_string())
    };
    let mut ents = vec![vec![
        "Type".to_string(),
        "Value".into(),
        "Properties".into(),
        "Notes".into(),
        "Bookmark".into(),
        "Weight".into(),
        "Created".into(),
    ]];
    for e in g.entities.values() {
        ents.push(vec![
            tname(&e.etype),
            e.value.clone(),
            e.props
                .iter()
                .map(|(k, v)| format!("{}={}", k, v))
                .collect::<Vec<_>>()
                .join("; "),
            e.notes.clone(),
            e.bookmark
                .map(|b| BOOKMARKS[b % 5].0.to_string())
                .unwrap_or_default(),
            e.weight.to_string(),
            e.created.clone(),
        ]);
    }
    let mut links = vec![vec![
        "From type".to_string(),
        "From".into(),
        "Relationship".into(),
        "To type".into(),
        "To".into(),
        "Source".into(),
        "Via".into(),
        "Retrieved (UTC)".into(),
        "Dates in data".into(),
    ]];
    for l in g.links.values() {
        let (Some(a), Some(b)) = (g.entities.get(&l.from), g.entities.get(&l.to)) else {
            continue;
        };
        let mut row = vec![
            tname(&a.etype),
            a.value.clone(),
            l.label.clone(),
            tname(&b.etype),
            b.value.clone(),
        ];
        row.extend(l.source_cells());
        links.push(row);
    }
    let files: Vec<(&str, String)> = vec![
        ("[Content_Types].xml", "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Types xmlns=\"http://schemas.openxmlformats.org/package/2006/content-types\"><Default Extension=\"rels\" ContentType=\"application/vnd.openxmlformats-package.relationships+xml\"/><Default Extension=\"xml\" ContentType=\"application/xml\"/><Override PartName=\"/xl/workbook.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml\"/><Override PartName=\"/xl/worksheets/sheet1.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/><Override PartName=\"/xl/worksheets/sheet2.xml\" ContentType=\"application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml\"/></Types>".into()),
        ("_rels/.rels", "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument\" Target=\"xl/workbook.xml\"/></Relationships>".into()),
        ("xl/workbook.xml", "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<workbook xmlns=\"http://schemas.openxmlformats.org/spreadsheetml/2006/main\" xmlns:r=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships\"><sheets><sheet name=\"Entities\" sheetId=\"1\" r:id=\"rId1\"/><sheet name=\"Links\" sheetId=\"2\" r:id=\"rId2\"/></sheets></workbook>".into()),
        ("xl/_rels/workbook.xml.rels", "<?xml version=\"1.0\" encoding=\"UTF-8\" standalone=\"yes\"?>\n<Relationships xmlns=\"http://schemas.openxmlformats.org/package/2006/relationships\"><Relationship Id=\"rId1\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet1.xml\"/><Relationship Id=\"rId2\" Type=\"http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet\" Target=\"worksheets/sheet2.xml\"/></Relationships>".into()),
        ("xl/worksheets/sheet1.xml", sheet(&ents)),
        ("xl/worksheets/sheet2.xml", sheet(&links)),
    ];
    let f = std::fs::File::create(path).map_err(|e| e.to_string())?;
    let mut z = zip::ZipWriter::new(f);
    let opt = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    for (name, data) in files {
        z.start_file(name, opt).map_err(|e| e.to_string())?;
        z.write_all(data.as_bytes()).map_err(|e| e.to_string())?;
    }
    z.finish().map_err(|e| e.to_string())?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn column_letters() {
        assert_eq!(col(0), "A");
        assert_eq!(col(25), "Z");
        assert_eq!(col(26), "AA");
        assert_eq!(col(701), "ZZ");
        assert_eq!(col(702), "AAA");
    }

    #[test]
    fn written_workbook_reads_back() {
        let mut g = Graph::default();
        let (a, _) = g.add_entity("Domain", "example.com", [0.0, 0.0]);
        let (b, _) = g.add_entity("Phrase", "tab\tand <xml> & \u{1} control", [0.0, 0.0]);
        g.add_link(a, b, "mentions", false);
        let path = std::env::temp_dir().join(format!("mthreads_test_{}.xlsx", std::process::id()));
        write(&path, &g, &HashMap::new()).unwrap();
        let (headers, rows) = crate::formats::read_spreadsheet(&path).unwrap();
        let _ = std::fs::remove_file(&path);
        assert_eq!(headers[1], "Value");
        assert_eq!(rows.len(), 2);
        assert!(rows.iter().any(|r| r[1].contains("<xml> &")));
    }
}
