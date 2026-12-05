use roxmltree::{Document, Node};

use super::util::{attr, child, is, markdown_table, texts};
use super::{numbered, read_entry, Archive};

pub fn convert(archive: &mut Archive) -> Result<String, String> {
    let mut out = String::new();
    for (num, name) in numbered(archive, "ppt/slides/slide") {
        let xml = read_entry(archive, &name)?;
        out.push_str(&slide(num, &xml)?);
    }
    Ok(out)
}

fn slide(num: u32, xml: &str) -> Result<String, String> {
    let doc = Document::parse(xml).map_err(|e| e.to_string())?;
    let mut title = None;
    let mut body = String::new();

    for shape in doc.descendants().filter(|n| is(*n, "sp")) {
        let is_title = shape.descendants().any(|n| {
            is(n, "ph") && matches!(attr(n, "type"), Some("title" | "ctrTitle"))
        });

        let paragraphs: Vec<(usize, String)> = shape
            .descendants()
            .filter(|n| is(*n, "p"))
            .filter_map(|p| {
                let text = texts(p, "t");
                (!text.trim().is_empty()).then(|| (level(p), text))
            })
            .collect();

        if is_title {
            let joined: Vec<&str> = paragraphs.iter().map(|(_, t)| t.trim()).collect();
            title = Some(joined.join(" "));
        } else {
            for (depth, text) in paragraphs {
                body.push_str(&format!("{}- {}\n", "  ".repeat(depth), text.trim()));
            }
        }
    }

    for tbl in doc.descendants().filter(|n| is(*n, "tbl")) {
        body.push('\n');
        body.push_str(&table(tbl));
    }

    let title = title.unwrap_or_else(|| format!("Slide {num}"));
    Ok(format!("## {title}\n\n{body}\n"))
}

fn level(p: Node) -> usize {
    child(p, "pPr")
        .and_then(|n| attr(n, "lvl"))
        .and_then(|v| v.parse().ok())
        .unwrap_or(0)
}

fn table(tbl: Node) -> String {
    let rows: Vec<Vec<String>> = tbl
        .children()
        .filter(|n| is(*n, "tr"))
        .map(|tr| {
            tr.children()
                .filter(|n| is(*n, "tc"))
                .map(|tc| texts(tc, "t"))
                .collect()
        })
        .collect();
    markdown_table(&rows)
}