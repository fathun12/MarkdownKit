use roxmltree::Node;

pub fn is(node: Node, name: &str) -> bool {
    node.is_element() && node.tag_name().name() == name
}

pub fn child<'a, 'i>(node: Node<'a, 'i>, name: &str) -> Option<Node<'a, 'i>> {
    node.children().find(|n| is(*n, name))
}

pub fn attr<'a>(node: Node<'a, '_>, name: &str) -> Option<&'a str> {
    node.attributes()
        .find(|a| a.name() == name)
        .map(|a| a.value())
}

/// Gabungan teks semua turunan berelemen `name`.
pub fn texts(node: Node, name: &str) -> String {
    node.descendants()
        .filter(|n| is(*n, name))
        .filter_map(|n| n.text())
        .collect()
}

pub fn markdown_table(rows: &[Vec<String>]) -> String {
    let cols = rows.iter().map(Vec::len).max().unwrap_or(0);
    if cols == 0 {
        return String::new();
    }

    let line = |row: &Vec<String>| {
        let cells: Vec<String> = (0..cols)
            .map(|i| {
                row.get(i)
                    .map_or(String::new(), |c| c.trim().replace('\n', " ").replace('|', "\\|"))
            })
            .collect();
        format!("| {} |\n", cells.join(" | "))
    };

    let mut out = line(&rows[0]);
    out.push_str(&format!("|{}\n", " --- |".repeat(cols)));
    for row in &rows[1..] {
        out.push_str(&line(row));
    }
    out
}