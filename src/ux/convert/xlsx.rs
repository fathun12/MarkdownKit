use roxmltree::{Document, Node};

use super::util::{attr, is, markdown_table, texts};
use super::{numbered, read_entry, Archive};

pub fn convert(archive: &mut Archive) -> Result<String, String> {
    let shared: Vec<String> = match read_entry(archive, "xl/sharedStrings.xml") {
        Ok(xml) => {
            let doc = Document::parse(&xml).map_err(|e| e.to_string())?;
            doc.descendants()
                .filter(|n| is(*n, "si"))
                .map(|si| texts(si, "t"))
                .collect()
        }
        Err(_) => Vec::new(),
    };

    let workbook = read_entry(archive, "xl/workbook.xml")?;
    let workbook = Document::parse(&workbook).map_err(|e| e.to_string())?;
    let names: Vec<String> = workbook
        .descendants()
        .filter(|n| is(*n, "sheet"))
        .filter_map(|n| attr(n, "name"))
        .map(String::from)
        .collect();

    let mut out = String::new();
    for (i, (_, file)) in numbered(archive, "xl/worksheets/sheet").iter().enumerate() {
        let xml = read_entry(archive, file)?;
        let doc = Document::parse(&xml).map_err(|e| e.to_string())?;
        let rows = sheet_rows(&doc, &shared);
        if rows.is_empty() {
            continue;
        }
        let name = names
            .get(i)
            .cloned()
            .unwrap_or_else(|| format!("Sheet{}", i + 1));
        out.push_str(&format!("## {name}\n\n{}\n", markdown_table(&rows)));
    }
    Ok(out)
}

fn sheet_rows(doc: &Document, shared: &[String]) -> Vec<Vec<String>> {
    doc.descendants()
        .filter(|n| is(*n, "row"))
        .map(|row| {
            let mut cells: Vec<String> = Vec::new();
            for cell in row.children().filter(|n| is(*n, "c")) {
                let col = attr(cell, "r").map_or(cells.len(), column_index);
                if cells.len() <= col {
                    cells.resize(col + 1, String::new());
                }
                cells[col] = cell_value(cell, shared);
            }
            cells
        })
        .filter(|cells| cells.iter().any(|c| !c.is_empty()))
        .collect()
}

/// "B3" -> 1, "AA10" -> 26
fn column_index(reference: &str) -> usize {
    reference
        .chars()
        .take_while(char::is_ascii_alphabetic)
        .fold(0, |acc, c| acc * 26 + (c.to_ascii_uppercase() as usize - 'A' as usize + 1))
        .saturating_sub(1)
}

fn cell_value(cell: Node, shared: &[String]) -> String {
    let value = cell
        .children()
        .find(|n| is(*n, "v"))
        .and_then(|n| n.text())
        .unwrap_or("");

    match attr(cell, "t") {
        Some("s") => value
            .parse::<usize>()
            .ok()
            .and_then(|i| shared.get(i))
            .cloned()
            .unwrap_or_default(),
        Some("inlineStr") => texts(cell, "t"),
        Some("b") => if value == "1" { "TRUE" } else { "FALSE" }.to_string(),
        _ => value.to_string(),
    }
}