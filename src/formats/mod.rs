//! Interoperability with other tools' file formats.
//!
//! Maltego's formats are not publicly specified. Import is tolerant (it reads
//! whatever entities, properties, positions and links it can find); export is
//! best-effort and written to the structure Maltego graphs are known to use.

pub mod maltego;
pub mod pdf;
pub mod xlsx;

use crate::model::{EntityType, Graph};

/// Result of reading a foreign file.
pub struct Imported {
    pub graph: Graph,
    /// Entity types the file defines or uses that mThreads doesn't know yet.
    pub types: Vec<EntityType>,
    pub messages: Vec<String>,
}

/// Error returned when a zip entry is encrypted and no/incorrect password was given.
pub const PASSWORD_REQUIRED: &str = "PASSWORD_REQUIRED";

/// Extensions mThreads can open, grouped for the file dialog.
pub const NATIVE_EXT: &[&str] = &["mthx", "madhu"];
pub const OPEN_EXT: &[&str] = &[
    "mthx", "madhu", "mtgx", "mtgl", "mtz", "graphml", "zip", "csv", "tsv", "txt", "xlsx", "xls",
    "xlsm", "ods", "lattice", "json",
];

/// Read a spreadsheet (xlsx/xls/xlsm/ods) as header row + data rows (first sheet).
pub fn read_spreadsheet(path: &std::path::Path) -> Result<(Vec<String>, Vec<Vec<String>>), String> {
    use calamine::{open_workbook_auto, Reader};
    let mut wb = open_workbook_auto(path).map_err(|e| format!("cannot open spreadsheet: {}", e))?;
    let names = wb.sheet_names().to_owned();
    let first = names.first().ok_or("spreadsheet has no sheets")?;
    let range = wb.worksheet_range(first).map_err(|e| e.to_string())?;
    let mut rows: Vec<Vec<String>> = range
        .rows()
        .map(|r| r.iter().map(|c| c.to_string()).collect::<Vec<_>>())
        .filter(|r: &Vec<String>| r.iter().any(|c| !c.trim().is_empty()))
        .collect();
    if rows.is_empty() {
        return Err("the first sheet is empty".into());
    }
    let headers = rows.remove(0);
    Ok((headers, rows))
}
