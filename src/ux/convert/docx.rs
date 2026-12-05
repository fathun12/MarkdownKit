use roxmltree::{Document, Node};

use super::util::{attr, child, is, markdown_table};
use super::{read_entry, Archive};

pub fn convert(archive: &mut Archive) -> Result<String, String> {
    let xml = read_entry(archive, "word/document.xml")?;
    let doc = Document::parse(&xml).map_err(|e| e.to_string())?;
    let body = doc
        .descendants()
        .find(|n| is(*n, "body"))
        .ok_or("document.xml tidak valid")?;

    let mut out = String::new();
    let mut in_list = false;

    for node in body.children() {
        if is(node, "p") {
            let Some((line, list)) = paragraph(node) else {
                continue;
            };
            if in_list && !list {
                out.push('\n');
            }
            out.push_str(&line);
            out.push_str(if list { "\n" } else { "\n\n" });
            in_list = list;
        } else if is(node, "tbl") {
            if in_list {
                out.push('\n');
                in_list = false;
            }
            out.push_str(&table(node));
            out.push('\n');
        }
    }
    Ok(out)
}

/// Mengembalikan (teks markdown, apakah item list). None jika paragraf kosong.
fn paragraph(p: Node) -> Option<(String, bool)> {
    let props = child(p, "pPr");
    let style = props
        .and_then(|n| child(n, "pStyle"))
        .and_then(|n| attr(n, "val"))
        .unwrap_or("");
    let heading = heading_level(style);

    let text = runs(p, heading.is_none());
    let text = text.trim();
    if text.is_empty() {
        return None;
    }

    if let Some(level) = heading {
        return Some((format!("{} {text}", "#".repeat(level)), false));
    }
    if let Some(num) = props.and_then(|n| child(n, "numPr")) {
        let depth = child(num, "ilvl")
            .and_then(|n| attr(n, "val"))
            .and_then(|v| v.parse().ok())
            .unwrap_or(0);
        return Some((format!("{}- {text}", "  ".repeat(depth)), true));
    }
    Some((text.to_string(), false))
}

fn heading_level(style: &str) -> Option<usize> {
    let style = style.to_lowercase();
    if style == "title" {
        return Some(1);
    }
    let digits = style.strip_prefix("heading")?.trim();
    digits.parse::<usize>().ok().map(|n| n.clamp(1, 6))
}

fn runs(p: Node, styled: bool) -> String {
    let mut out = String::new();
    for run in p.descendants().filter(|n| is(*n, "r")) {
        let mut text = String::new();
        for n in run.children() {
            if is(n, "t") {
                text.push_str(n.text().unwrap_or(""));
            } else if is(n, "tab") {
                text.push(' ');
            } else if is(n, "br") {
                text.push_str("  \n");
            }
        }
        if styled && !text.trim().is_empty() {
            out.push_str(&emphasize(run, &text));
        } else {
            out.push_str(&text);
        }
    }
    // Run bold bersebelahan: **a****b** -> **ab**
    out.replace("****", "")
}

fn emphasize(run: Node, text: &str) -> String {
    let props = child(run, "rPr");
    let core = text.trim();
    let lead = &text[..text.len() - text.trim_start().len()];
    let trail = &text[text.trim_end().len()..];

    let mut core = core.to_string();
    if flag(props, "i") {
        core = format!("*{core}*");
    }
    if flag(props, "b") {
        core = format!("**{core}**");
    }
    format!("{lead}{core}{trail}")
}

fn flag(props: Option<Node>, name: &str) -> bool {
    props
        .and_then(|p| child(p, name))
        .is_some_and(|n| !matches!(attr(n, "val"), Some("0" | "false")))
}

fn table(tbl: Node) -> String {
    let rows: Vec<Vec<String>> = tbl
        .children()
        .filter(|n| is(*n, "tr"))
        .map(|tr| {
            tr.children()
                .filter(|n| is(*n, "tc"))
                .map(|tc| {
                    tc.descendants()
                        .filter(|n| is(*n, "p"))
                        .map(|p| runs(p, false))
                        .collect::<Vec<_>>()
                        .join(" ")
                })
                .collect()
        })
        .collect();
    markdown_table(&rows)
}