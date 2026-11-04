//! ADF (« Atlassian Document Format », Jira Cloud, API REST v3) ↔ Markdown.
//!
//! Lecture : paragraphes, titres, listes (et listes de tâches ou de décisions), code,
//! citations, panneaux (alertes GFM), tableaux, barres, cartes (liens), mentions (`@Nom`),
//! émojis, dates, statuts ; marques gras, italique, barré, code et lien. Médias et extensions
//! deviennent un repère opaque (`` `{media}` ``, `` `{clé de l'extension}` ``).
//!
//! Écriture : ce que Markdown sait dire, dans les contraintes du schéma ADF (un élément de
//! liste commence par un paragraphe, une cellule ne contient que des paragraphes, la marque
//! `code` ne se combine qu'avec un lien). Une case à cocher devient `[x]` / `[ ]` en tête de
//! l'élément ; une image, un lien vers elle.

use serde_json::{Value, json};

use super::{AlertKind, Block, Inline, Item, flatten, markdown, placeholder, push_inline, render};

/// Markdown d'un document ADF (`{ "type": "doc", … }`), ou d'un texte s'il en est un (champ
/// déjà en texte).
pub fn adf_to_markdown(doc: &Value) -> String {
    render(&read(doc))
}

/// Texte brut d'un document ADF (aperçu d'une description).
pub fn adf_plain_text(doc: &Value) -> String {
    super::plain_text(&read(doc))
}

pub(crate) fn read(doc: &Value) -> Vec<Block> {
    match doc {
        Value::String(text) => text
            .split("\n\n")
            .filter(|p| !p.trim().is_empty())
            .map(|p| Block::Paragraph(vec![Inline::Text(p.to_owned())]))
            .collect(),
        Value::Object(_) if doc["type"] == "doc" => blocks(&doc["content"]),
        Value::Object(_) => blocks(&json!([doc])),
        _ => Vec::new(),
    }
}

fn content(node: &Value) -> &[Value] {
    node["content"].as_array().map_or(&[], Vec::as_slice)
}

fn attr<'a>(node: &'a Value, name: &str) -> &'a Value {
    &node["attrs"][name]
}

fn blocks(nodes: &Value) -> Vec<Block> {
    let mut out = Vec::new();
    let mut pending: Vec<Inline> = Vec::new();
    for node in nodes.as_array().into_iter().flatten() {
        if is_inline(node) {
            inline(node, &mut pending);
            continue;
        }
        if !pending.is_empty() {
            out.push(Block::Paragraph(std::mem::take(&mut pending)));
        }
        block(node, &mut out);
    }
    if !pending.is_empty() {
        out.push(Block::Paragraph(pending));
    }
    out
}

fn is_inline(node: &Value) -> bool {
    matches!(
        node["type"].as_str().unwrap_or_default(),
        "text"
            | "hardBreak"
            | "mention"
            | "emoji"
            | "inlineCard"
            | "date"
            | "status"
            | "mediaInline"
            | "inlineExtension"
    )
}

fn inlines(node: &Value) -> Vec<Inline> {
    let mut out = Vec::new();
    for child in content(node) {
        if is_inline(child) {
            inline(child, &mut out);
        } else {
            // Bloc dans un contexte de texte : aplati.
            let mut nested = Vec::new();
            block(child, &mut nested);
            for inline in flatten(nested) {
                push_inline(&mut out, inline);
            }
        }
    }
    out
}

fn block(node: &Value, out: &mut Vec<Block>) {
    let kind = node["type"].as_str().unwrap_or_default();
    match kind {
        "paragraph" => {
            let inlines = inlines(node);
            if !inlines.is_empty() {
                out.push(Block::Paragraph(inlines));
            }
        }
        "heading" => {
            let level = attr(node, "level").as_u64().unwrap_or(1).clamp(1, 6) as u8;
            out.push(Block::Heading(level, inlines(node)));
        }
        "bulletList" | "orderedList" => out.push(Block::List {
            ordered: kind == "orderedList",
            start: attr(node, "order").as_u64().unwrap_or(1),
            items: content(node)
                .iter()
                .map(|item| Item {
                    checked: None,
                    blocks: blocks(&item["content"]),
                })
                .collect(),
        }),
        "taskList" | "decisionList" => {
            let mut items: Vec<Item> = Vec::new();
            for child in content(node) {
                match child["type"].as_str() {
                    Some("taskList" | "decisionList") => {
                        let mut nested = Vec::new();
                        block(child, &mut nested);
                        match items.last_mut() {
                            Some(last) => last.blocks.extend(nested),
                            None => out.extend(nested),
                        }
                    }
                    _ => {
                        let text = inlines(child);
                        items.push(Item {
                            checked: (kind == "taskList").then(|| attr(child, "state") == "DONE"),
                            blocks: if text.is_empty() {
                                Vec::new()
                            } else {
                                vec![Block::Paragraph(text)]
                            },
                        });
                    }
                }
            }
            if !items.is_empty() {
                out.push(Block::List {
                    ordered: false,
                    start: 1,
                    items,
                });
            }
        }
        "codeBlock" => out.push(Block::Code {
            lang: attr(node, "language").as_str().unwrap_or_default().to_owned(),
            text: content(node)
                .iter()
                .filter_map(|t| t["text"].as_str())
                .collect::<String>(),
        }),
        "blockquote" => out.push(Block::Quote(blocks(&node["content"]))),
        "rule" => out.push(Block::Rule),
        "panel" => out.push(Block::Alert {
            kind: panel_kind(attr(node, "panelType").as_str().unwrap_or_default()),
            title: Vec::new(),
            blocks: blocks(&node["content"]),
        }),
        "table" => {
            let mut rows: Vec<Vec<Vec<Inline>>> = Vec::new();
            let mut header = false;
            for (i, row) in content(node).iter().enumerate() {
                let cells = content(row);
                if i == 0 {
                    header = !cells.is_empty() && cells.iter().all(|c| c["type"] == "tableHeader");
                }
                rows.push(cells.iter().map(|cell| flatten(blocks(&cell["content"]))).collect());
            }
            let head = if header && !rows.is_empty() {
                Some(rows.remove(0))
            } else {
                None
            };
            out.push(Block::Table { head, rows });
        }
        "expand" | "nestedExpand" => {
            if let Some(title) = attr(node, "title").as_str().filter(|t| !t.trim().is_empty()) {
                out.push(Block::Paragraph(vec![Inline::Strong(vec![Inline::Text(
                    title.to_owned(),
                )])]));
            }
            out.extend(blocks(&node["content"]));
        }
        "blockCard" | "embedCard" => {
            if let Some(url) = attr(node, "url").as_str() {
                out.push(Block::Paragraph(vec![link(url)]));
            }
        }
        "mediaSingle" | "mediaGroup" | "media" => out.push(Block::Paragraph(vec![placeholder("media")])),
        "extension" | "bodiedExtension" | "multiBodiedExtension" => {
            out.push(Block::Paragraph(vec![placeholder(extension_name(node))]))
        }
        "layoutSection" | "layoutColumn" | "doc" => out.extend(blocks(&node["content"])),
        _ if node["content"].is_array() => out.extend(blocks(&node["content"])),
        "" => {}
        other => out.push(Block::Paragraph(vec![placeholder(other)])),
    }
}

fn extension_name(node: &Value) -> &str {
    attr(node, "extensionKey")
        .as_str()
        .filter(|k| !k.is_empty())
        .unwrap_or("extension")
}

/// Panneau ADF → alerte GFM (`note`, violet dans Jira, est une remarque importante).
pub(crate) fn panel_kind(kind: &str) -> AlertKind {
    match kind {
        "note" => AlertKind::Important,
        "success" | "tip" => AlertKind::Tip,
        "warning" => AlertKind::Warning,
        "error" => AlertKind::Caution,
        _ => AlertKind::Note,
    }
}

fn link(url: &str) -> Inline {
    Inline::Link {
        href: url.to_owned(),
        children: vec![Inline::Text(url.to_owned())],
    }
}

fn inline(node: &Value, out: &mut Vec<Inline>) {
    let inline = match node["type"].as_str().unwrap_or_default() {
        "text" => {
            let text = node["text"].as_str().unwrap_or_default().to_owned();
            if text.is_empty() {
                return;
            }
            marked(text, node["marks"].as_array().map_or(&[], Vec::as_slice))
        }
        "hardBreak" => Inline::Break,
        "mention" => {
            let name = attr(node, "text").as_str().unwrap_or_default().trim_start_matches('@');
            Inline::Text(format!("@{}", if name.is_empty() { "user" } else { name }))
        }
        "emoji" => Inline::Text(
            attr(node, "text")
                .as_str()
                .or_else(|| attr(node, "shortName").as_str())
                .unwrap_or_default()
                .to_owned(),
        ),
        "inlineCard" => match attr(node, "url").as_str() {
            Some(url) => link(url),
            None => return,
        },
        "date" => {
            let millis = match attr(node, "timestamp") {
                Value::String(s) => s.parse().ok(),
                other => other.as_i64(),
            };
            match millis {
                Some(millis) => Inline::Text(super::date_from_millis(millis)),
                None => return,
            }
        }
        "status" => Inline::Code(attr(node, "text").as_str().unwrap_or_default().to_owned()),
        "inlineExtension" => placeholder(extension_name(node)),
        _ => placeholder("media"),
    };
    push_inline(out, inline);
}

/// Texte et ses marques : code (seul, sauf un lien), puis barré, italique, gras, lien.
fn marked(text: String, marks: &[Value]) -> Inline {
    let has = |name: &str| marks.iter().any(|m| m["type"] == name);
    let mut inline = if has("code") {
        Inline::Code(text)
    } else {
        let mut inline = Inline::Text(text);
        if has("strike") {
            inline = Inline::Strike(vec![inline]);
        }
        if has("em") {
            inline = Inline::Emph(vec![inline]);
        }
        if has("strong") {
            inline = Inline::Strong(vec![inline]);
        }
        inline
    };
    if let Some(href) = marks
        .iter()
        .find(|m| m["type"] == "link")
        .and_then(|m| m["attrs"]["href"].as_str())
    {
        inline = Inline::Link {
            href: href.to_owned(),
            children: vec![inline],
        };
    }
    inline
}

/* --- Écriture ------------------------------------------------------------------------- */

/// Document ADF d'un texte Markdown (commentaire, description).
pub fn markdown_to_adf(text: &str) -> Value {
    let content: Vec<Value> = markdown::parse(text)
        .into_iter()
        .flat_map(|b| write_block(b, true))
        .collect();
    json!({ "type": "doc", "version": 1, "content": content })
}

fn paragraph(inlines: Vec<Inline>) -> Value {
    json!({ "type": "paragraph", "content": write_inlines(inlines) })
}

/// Bloc ADF ; `top` : au premier niveau (titres, tableaux, citations permis).
fn write_block(block: Block, top: bool) -> Vec<Value> {
    match block {
        Block::Paragraph(inlines) => vec![paragraph(inlines)],
        Block::Heading(level, inlines) if top => {
            vec![json!({ "type": "heading", "attrs": { "level": level }, "content": write_inlines(inlines) })]
        }
        Block::Heading(_, inlines) => vec![paragraph(vec![Inline::Strong(inlines)])],
        Block::Code { lang, text } => {
            let text = text.trim_end_matches('\n');
            let mut node = json!({ "type": "codeBlock", "content": [] });
            if !lang.is_empty() {
                node["attrs"] = json!({ "language": lang });
            }
            if !text.is_empty() {
                node["content"] = json!([{ "type": "text", "text": text }]);
            }
            vec![node]
        }
        Block::Quote(blocks) if top => {
            let content: Vec<Value> = blocks.into_iter().flat_map(|b| write_block(b, false)).collect();
            vec![json!({ "type": "blockquote", "content": content })]
        }
        Block::Alert { kind, title, blocks } => {
            let panel = match kind {
                AlertKind::Note => "info",
                AlertKind::Tip => "success",
                AlertKind::Important => "note",
                AlertKind::Warning => "warning",
                AlertKind::Caution => "error",
            };
            let mut content = Vec::new();
            if !title.is_empty() {
                content.push(paragraph(vec![Inline::Strong(title)]));
            }
            content.extend(blocks.into_iter().flat_map(|b| write_block(b, false)));
            vec![json!({ "type": "panel", "attrs": { "panelType": panel }, "content": content })]
        }
        // Citation dans une citation ou une liste : son contenu.
        Block::Quote(blocks) => blocks.into_iter().flat_map(|b| write_block(b, false)).collect(),
        Block::List { ordered, start, items } => {
            let items: Vec<Value> = items
                .into_iter()
                .map(|item| {
                    let mut content: Vec<Value> = Vec::new();
                    for block in item.blocks {
                        content.extend(write_block(block, false));
                    }
                    if content.first().is_none_or(|first| first["type"] != "paragraph") {
                        content.insert(0, json!({ "type": "paragraph", "content": [] }));
                    }
                    if let Some(checked) = item.checked {
                        let mark = if checked { "[x] " } else { "[ ] " };
                        if let Some(inline) = content[0]["content"].as_array_mut() {
                            match inline.first_mut() {
                                Some(first) if first["type"] == "text" && first.get("marks").is_none() => {
                                    let text = format!("{mark}{}", first["text"].as_str().unwrap_or_default());
                                    first["text"] = Value::String(text);
                                }
                                _ => inline.insert(0, json!({ "type": "text", "text": mark })),
                            }
                        }
                    }
                    json!({ "type": "listItem", "content": content })
                })
                .collect();
            let mut node = json!({ "type": if ordered { "orderedList" } else { "bulletList" }, "content": items });
            if ordered {
                node["attrs"] = json!({ "order": start });
            }
            vec![node]
        }
        Block::Rule if top => vec![json!({ "type": "rule" })],
        Block::Rule => Vec::new(),
        Block::Table { head, rows } if top => {
            let row = |cells: Vec<Vec<Inline>>, kind: &str| {
                let cells: Vec<Value> = cells
                    .into_iter()
                    .map(|cell| json!({ "type": kind, "attrs": {}, "content": [paragraph(cell)] }))
                    .collect();
                json!({ "type": "tableRow", "content": cells })
            };
            let mut content = Vec::new();
            if let Some(head) = head {
                content.push(row(head, "tableHeader"));
            }
            content.extend(rows.into_iter().map(|r| row(r, "tableCell")));
            vec![json!({
                "type": "table",
                "attrs": { "isNumberColumnEnabled": false, "layout": "default" },
                "content": content,
            })]
        }
        // Tableau dans une liste ou une citation : ses lignes en paragraphes.
        table @ Block::Table { .. } => vec![paragraph(flatten(vec![table]))],
    }
}

fn write_inlines(inlines: Vec<Inline>) -> Vec<Value> {
    let mut out = Vec::new();
    for inline in inlines {
        write_inline(inline, &[], &mut out);
    }
    out
}

fn write_inline(inline: Inline, marks: &[Value], out: &mut Vec<Value>) {
    let with = |mark: Value| {
        let mut marks = marks.to_vec();
        if !marks.iter().any(|m| m["type"] == mark["type"]) {
            marks.push(mark);
        }
        marks
    };
    match inline {
        Inline::Text(text) => text_node(text, marks.to_vec(), out),
        Inline::Code(code) => {
            // `code` ne se combine qu'avec un lien.
            let mut kept: Vec<Value> = marks.iter().filter(|m| m["type"] == "link").cloned().collect();
            kept.push(json!({ "type": "code" }));
            text_node(code, kept, out);
        }
        Inline::Strong(children) => {
            let marks = with(json!({ "type": "strong" }));
            children.into_iter().for_each(|c| write_inline(c, &marks, out));
        }
        Inline::Emph(children) => {
            let marks = with(json!({ "type": "em" }));
            children.into_iter().for_each(|c| write_inline(c, &marks, out));
        }
        Inline::Strike(children) => {
            let marks = with(json!({ "type": "strike" }));
            children.into_iter().for_each(|c| write_inline(c, &marks, out));
        }
        Inline::Link { href, children } => {
            let marks: Vec<Value> = marks
                .iter()
                .filter(|m| m["type"] != "link")
                .cloned()
                .chain([json!({ "type": "link", "attrs": { "href": href } })])
                .collect();
            let children = if children.is_empty() {
                vec![Inline::Text(href.clone())]
            } else {
                children
            };
            children.into_iter().for_each(|c| write_inline(c, &marks, out));
        }
        Inline::Image { src, alt } => {
            let text = if alt.trim().is_empty() { src.clone() } else { alt };
            let marks = with(json!({ "type": "link", "attrs": { "href": src } }));
            text_node(text, marks, out);
        }
        Inline::Break => out.push(json!({ "type": "hardBreak" })),
        Inline::Task(checked) => text_node(if checked { "[x] " } else { "[ ] " }.into(), marks.to_vec(), out),
    }
}

/// Nœud de texte (jamais vide, exigé par ADF) ; deux nœuds voisins de mêmes marques fusionnent.
fn text_node(text: String, marks: Vec<Value>, out: &mut Vec<Value>) {
    if text.is_empty() {
        return;
    }
    let marks = Value::Array(marks);
    if let Some(last) = out.last_mut()
        && last["type"] == "text"
        && last.get("marks").unwrap_or(&json!([])) == &marks
    {
        let merged = format!("{}{text}", last["text"].as_str().unwrap_or_default());
        last["text"] = Value::String(merged);
        return;
    }
    let mut node = json!({ "type": "text", "text": text });
    if marks.as_array().is_some_and(|m| !m.is_empty()) {
        node["marks"] = marks;
    }
    out.push(node);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lecture_d_un_document_adf() {
        let doc = json!({
            "type": "doc", "version": 1,
            "content": [
                { "type": "heading", "attrs": { "level": 2 }, "content": [{ "type": "text", "text": "Étapes" }] },
                { "type": "paragraph", "content": [
                    { "type": "text", "text": "Voir " },
                    { "type": "text", "text": "la doc", "marks": [{ "type": "strong" }, { "type": "link", "attrs": { "href": "https://doc.test/x" } }] },
                    { "type": "text", "text": " et " },
                    { "type": "mention", "attrs": { "id": "5b10", "text": "@Camille Martin" } },
                    { "type": "hardBreak" },
                    { "type": "text", "text": "OrderService", "marks": [{ "type": "code" }] },
                    { "type": "text", "text": " le " },
                    { "type": "date", "attrs": { "timestamp": "1793404800000" } },
                    { "type": "text", "text": " " },
                    { "type": "status", "attrs": { "text": "EN COURS", "color": "blue" } }
                ]},
                { "type": "orderedList", "attrs": { "order": 1 }, "content": [
                    { "type": "listItem", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "ouvrir" }] }] },
                    { "type": "listItem", "content": [
                        { "type": "paragraph", "content": [{ "type": "text", "text": "payer" }] },
                        { "type": "bulletList", "content": [{ "type": "listItem", "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "carte" }] }] }] }
                    ]}
                ]},
                { "type": "taskList", "attrs": { "localId": "t" }, "content": [
                    { "type": "taskItem", "attrs": { "localId": "a", "state": "DONE" }, "content": [{ "type": "text", "text": "reproduire" }] },
                    { "type": "taskItem", "attrs": { "localId": "b", "state": "TODO" }, "content": [{ "type": "text", "text": "corriger" }] }
                ]},
                { "type": "codeBlock", "attrs": { "language": "csharp" }, "content": [{ "type": "text", "text": "var x = 1;" }] },
                { "type": "panel", "attrs": { "panelType": "warning" }, "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "Prod seulement" }] }] },
                { "type": "table", "attrs": { "isNumberColumnEnabled": false, "layout": "default" }, "content": [
                    { "type": "tableRow", "content": [
                        { "type": "tableHeader", "attrs": {}, "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "Navigateur" }] }] },
                        { "type": "tableHeader", "attrs": {}, "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "Résultat" }] }] }
                    ]},
                    { "type": "tableRow", "content": [
                        { "type": "tableCell", "attrs": {}, "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "Firefox" }] }] },
                        { "type": "tableCell", "attrs": {}, "content": [{ "type": "paragraph", "content": [{ "type": "text", "text": "KO | 500" }] }] }
                    ]}
                ]},
                { "type": "mediaSingle", "attrs": { "layout": "center" }, "content": [{ "type": "media", "attrs": { "id": "abc", "type": "file", "collection": "" } }] },
                { "type": "extension", "attrs": { "extensionType": "com.atlassian.x", "extensionKey": "roadmap" } },
                { "type": "rule" }
            ]
        });
        assert_eq!(
            adf_to_markdown(&doc),
            "## Étapes\n\n\
             Voir [**la doc**](https://doc.test/x) et @Camille Martin\\\n`OrderService` le 2026-10-31 `EN COURS`\n\n\
             1. ouvrir\n2. payer\n   - carte\n\n\
             - [x] reproduire\n- [ ] corriger\n\n\
             ```csharp\nvar x = 1;\n```\n\n\
             > [!WARNING]\n> Prod seulement\n\n\
             | Navigateur | Résultat |\n| --- | --- |\n| Firefox | KO \\| 500 |\n\n\
             `{media}`\n\n`{roadmap}`\n\n---"
        );
        assert_eq!(
            adf_plain_text(&doc).split(' ').take(4).collect::<Vec<_>>(),
            ["Étapes", "Voir", "la", "doc"]
        );
        assert_eq!(adf_to_markdown(&Value::Null), "");
    }

    #[test]
    fn ecriture_en_adf() {
        let doc = markdown_to_adf(
            "Corrigé dans **`OrderService`** : voir [la PR](https://github.com/o/r/pull/7).\nDéployé.\n\n- [x] test\n- ~~ancien~~\n\n> cité\n\n```sql\nselect 1;\n```",
        );
        assert_eq!(doc["type"], "doc");
        assert_eq!(doc["version"], 1);
        let content = doc["content"].as_array().unwrap();
        assert_eq!(
            content[0]["content"],
            json!([
                { "type": "text", "text": "Corrigé dans " },
                { "type": "text", "text": "OrderService", "marks": [{ "type": "code" }] },
                { "type": "text", "text": " : voir " },
                { "type": "text", "text": "la PR", "marks": [{ "type": "link", "attrs": { "href": "https://github.com/o/r/pull/7" } }] },
                { "type": "text", "text": "." },
                { "type": "hardBreak" },
                { "type": "text", "text": "Déployé." }
            ])
        );
        assert_eq!(content[1]["type"], "bulletList");
        assert_eq!(content[1]["content"][0]["content"][0]["content"][0]["text"], "[x] test");
        assert_eq!(
            content[1]["content"][1]["content"][0]["content"][0]["marks"],
            json!([{ "type": "strike" }])
        );
        assert_eq!(content[2]["type"], "blockquote");
        assert_eq!(
            content[3],
            json!({ "type": "codeBlock", "attrs": { "language": "sql" }, "content": [{ "type": "text", "text": "select 1;" }] })
        );
        // Aller-retour.
        assert_eq!(
            adf_to_markdown(&doc),
            "Corrigé dans `OrderService` : voir [la PR](https://github.com/o/r/pull/7).\\\nDéployé.\n\n\
             - \\[x\\] test\n- ~~ancien~~\n\n> cité\n\n```sql\nselect 1;\n```"
        );
        assert_eq!(
            markdown_to_adf(""),
            json!({ "type": "doc", "version": 1, "content": [] })
        );
    }
}
