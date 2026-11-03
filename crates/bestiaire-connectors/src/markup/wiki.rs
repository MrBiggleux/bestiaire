//! Balisage wiki de Jira Server / Data Center (API REST v2) ↔ Markdown, aussi loin que
//! raisonnable.
//!
//! Lecture : titres `h1.`, citations `bq.` et `{quote}`, code `{code:langage}` et
//! `{noformat}`, panneaux `{panel:title=…}` (alertes), listes `*`, `-`, `#` (imbriquées,
//! mélangées), tableaux `||en-tête||` / `|cellule|`, barres `----` ; dans le texte `*gras*`,
//! `_italique_`, `-barré-`, `{{code}}`, `??citation??`, liens `[texte|adresse]`, mentions
//! `[~nom]` (`@nom`), images externes `!adresse!`, retours forcés `\\`. Couleurs, souligné,
//! exposants, ancres : leur texte seul. Pièce jointe (`!capture.png!`, `[^doc.pdf]`) : son nom
//! en code.
//!
//! Écriture : l'inverse, avec les caractères du balisage échappés (`\*`) quand ils
//! déclencheraient une mise en forme.

use super::{AlertKind, Block, Inline, Item, markdown, push_inline, render, tidy};

/// Markdown d'un texte en balisage wiki de Jira.
pub fn wiki_to_markdown(text: &str) -> String {
    render(&read(text))
}

pub(crate) fn read(text: &str) -> Vec<Block> {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let mut out = Vec::new();
    let mut rest = text.as_str();
    while !rest.is_empty() {
        match next_macro(rest) {
            Some((start, name, params, body_start)) => {
                lines(&rest[..start], &mut out);
                let after = &rest[body_start..];
                let close = format!("{{{name}}}");
                let (body, next) = match find_ci(after, &close) {
                    Some(end) => (&after[..end], &after[end + close.len()..]),
                    None => (after, ""),
                };
                macro_block(name, params, body, &mut out);
                rest = next;
            }
            None => {
                lines(rest, &mut out);
                break;
            }
        }
    }
    out
}

const BLOCK_MACROS: [&str; 4] = ["code", "noformat", "quote", "panel"];

/// Première macro de bloc : position, nom, paramètres, début du contenu.
fn next_macro(text: &str) -> Option<(usize, &'static str, &str, usize)> {
    let mut from = 0;
    while let Some(offset) = text[from..].find('{') {
        let start = from + offset;
        let bytes = text.as_bytes();
        // `\{code}` échappé, `{{code}}` en ligne : pas des macros.
        if start > 0 && matches!(bytes[start - 1], b'\\' | b'{') || bytes.get(start + 1) == Some(&b'{') {
            from = start + 1;
            continue;
        }
        let after = &text[start + 1..];
        for name in BLOCK_MACROS {
            if after
                .get(..name.len())
                .is_some_and(|start| start.eq_ignore_ascii_case(name))
            {
                let tail = &after[name.len()..];
                if let Some(end) = tail.find('}')
                    && (tail.starts_with('}') || tail.starts_with(':'))
                {
                    let params = tail[..end].trim_start_matches(':');
                    return Some((start, name, params, start + 1 + name.len() + end + 1));
                }
            }
        }
        from = start + 1;
    }
    None
}

fn find_ci(haystack: &str, needle: &str) -> Option<usize> {
    haystack.to_ascii_lowercase().find(&needle.to_ascii_lowercase())
}

/// Paramètres `{panel:title=Titre|borderStyle=dashed}` ou `{code:java}`.
fn param<'a>(params: &'a str, name: &str) -> Option<&'a str> {
    params.split('|').find_map(|p| {
        let (key, value) = p.split_once('=')?;
        key.trim().eq_ignore_ascii_case(name).then(|| value.trim())
    })
}

fn macro_block(name: &str, params: &str, body: &str, out: &mut Vec<Block>) {
    match name {
        "code" | "noformat" => {
            let lang = if name == "code" {
                param(params, "language")
                    .or_else(|| params.split('|').next().filter(|p| !p.contains('=')))
                    .unwrap_or_default()
            } else {
                ""
            };
            let text = body.strip_prefix('\n').unwrap_or(body);
            out.push(Block::Code {
                lang: lang.trim().to_ascii_lowercase(),
                text: text.trim_end_matches([' ', '\n']).to_owned(),
            });
        }
        "quote" => out.push(Block::Quote(read(body))),
        _ => out.push(Block::Alert {
            kind: AlertKind::Note,
            title: param(params, "title").map(inline).unwrap_or_default(),
            blocks: read(body),
        }),
    }
}

/// Blocs ligne à ligne : titres, listes, tableaux, barres, paragraphes.
fn lines(text: &str, out: &mut Vec<Block>) {
    let mut paragraph: Vec<&str> = Vec::new();
    let mut list: Vec<(String, Vec<Inline>)> = Vec::new();
    let mut table: Vec<&str> = Vec::new();
    let flush_paragraph = |paragraph: &mut Vec<&str>, out: &mut Vec<Block>| {
        if paragraph.is_empty() {
            return;
        }
        let mut inlines = Vec::new();
        for (i, line) in paragraph.drain(..).enumerate() {
            if i > 0 {
                inlines.push(Inline::Break);
            }
            inlines.extend(inline(line));
        }
        let inlines = tidy(inlines);
        if !inlines.is_empty() {
            out.push(Block::Paragraph(inlines));
        }
    };
    for line in text.split('\n') {
        let trimmed = line.trim();
        let marker = list_marker(trimmed);
        // Fin de liste : ligne ordinaire, ou autre type de liste au premier niveau.
        let other_kind = marker
            .zip(list.first())
            .is_some_and(|((m, _), (first, _))| m[..1] != first[..1]);
        if (marker.is_none() || other_kind) && !list.is_empty() {
            out.push(build_list(std::mem::take(&mut list)));
        }
        if !trimmed.starts_with('|') && !table.is_empty() {
            out.push(build_table(std::mem::take(&mut table)));
        }
        if let Some((marker, rest)) = marker {
            flush_paragraph(&mut paragraph, out);
            list.push((marker.to_owned(), tidy(inline(rest))));
            continue;
        }
        if trimmed.starts_with('|') {
            flush_paragraph(&mut paragraph, out);
            table.push(trimmed);
            continue;
        }
        if trimmed.is_empty() {
            flush_paragraph(&mut paragraph, out);
            continue;
        }
        if trimmed.len() >= 4 && trimmed.chars().all(|c| c == '-') {
            flush_paragraph(&mut paragraph, out);
            out.push(Block::Rule);
            continue;
        }
        if let Some((level, rest)) = heading(trimmed) {
            flush_paragraph(&mut paragraph, out);
            out.push(Block::Heading(level, tidy(inline(rest))));
            continue;
        }
        if let Some(rest) = trimmed.strip_prefix("bq. ") {
            flush_paragraph(&mut paragraph, out);
            out.push(Block::Quote(vec![Block::Paragraph(tidy(inline(rest)))]));
            continue;
        }
        paragraph.push(trimmed);
    }
    flush_paragraph(&mut paragraph, out);
    if !list.is_empty() {
        out.push(build_list(list));
    }
    if !table.is_empty() {
        out.push(build_table(table));
    }
}

fn heading(line: &str) -> Option<(u8, &str)> {
    let bytes = line.as_bytes();
    if bytes.len() >= 4 && bytes[0] == b'h' && (b'1'..=b'6').contains(&bytes[1]) && bytes[2] == b'.' && bytes[3] == b' '
    {
        return Some((bytes[1] - b'0', &line[4..]));
    }
    None
}

/// `** élément` → (`**`, `élément`). `-` seul marque une liste de premier niveau.
fn list_marker(line: &str) -> Option<(&str, &str)> {
    let end = line.find(|c| !matches!(c, '*' | '#' | '-'))?;
    let (marker, rest) = line.split_at(end);
    if marker.is_empty() || !rest.starts_with(' ') {
        return None;
    }
    if marker.contains('-') && marker != "-" {
        return None;
    }
    Some((marker, rest.trim_start()))
}

/// Liste imbriquée d'après la longueur des marqueurs ; le dernier caractère donne le type.
fn build_list(entries: Vec<(String, Vec<Inline>)>) -> Block {
    fn level(entries: &[(String, Vec<Inline>)], depth: usize) -> Block {
        let ordered = entries
            .first()
            .and_then(|(m, _)| m.chars().nth(depth.min(m.len().saturating_sub(1))))
            == Some('#');
        let mut items: Vec<Item> = Vec::new();
        let mut i = 0;
        while i < entries.len() {
            let (marker, text) = &entries[i];
            if marker.len() <= depth + 1 || items.is_empty() {
                items.push(Item {
                    checked: None,
                    blocks: if text.is_empty() {
                        Vec::new()
                    } else {
                        vec![Block::Paragraph(text.clone())]
                    },
                });
                i += 1;
            } else {
                let end = entries[i..]
                    .iter()
                    .position(|(m, _)| m.len() <= depth + 1)
                    .map_or(entries.len(), |p| i + p);
                let nested = level(&entries[i..end], depth + 1);
                items.last_mut().expect("élément parent").blocks.push(nested);
                i = end;
            }
        }
        Block::List {
            ordered,
            start: 1,
            items,
        }
    }
    level(&entries, 0)
}

fn build_table(lines: Vec<&str>) -> Block {
    let mut head = None;
    let mut rows = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let header = line.starts_with("||");
        let cells: Vec<Vec<Inline>> = split_cells(line).into_iter().map(|c| tidy(inline(c))).collect();
        if i == 0 && header {
            head = Some(cells);
        } else {
            rows.push(cells);
        }
    }
    Block::Table { head, rows }
}

/// Cellules d'une ligne : `|` hors des liens `[…]` et du code `{{…}}`.
fn split_cells(line: &str) -> Vec<&str> {
    let mut cells = Vec::new();
    let bytes = line.as_bytes();
    let (mut depth, mut start, mut i) = (0i32, 0usize, 0usize);
    while i < bytes.len() {
        match bytes[i] {
            b'\\' => i += 1,
            b'[' => depth += 1,
            b']' => depth = (depth - 1).max(0),
            b'{' if bytes.get(i + 1) == Some(&b'{') => {
                depth += 1;
                i += 1;
            }
            b'}' if bytes.get(i + 1) == Some(&b'}') => {
                depth = (depth - 1).max(0);
                i += 1;
            }
            b'|' if depth == 0 => {
                cells.push(&line[start..i]);
                start = i + 1;
            }
            _ => {}
        }
        i += 1;
    }
    cells.push(&line[start..]);
    // Séparateurs de bord (`|a|b|`, `||a||b||`) : cellules vides retirées.
    cells.into_iter().filter(|c| !c.is_empty()).collect()
}

/* --- Texte ----------------------------------------------------------------------------- */

/// Élément d'une mise en forme autour de son contenu.
type Wrap = fn(Vec<Inline>) -> Inline;

/// Mise en forme d'un marqueur ; `None` : souligné, exposant, indice (le texte seul).
fn emphasis(marker: &str) -> Option<Option<Wrap>> {
    Some(match marker {
        "*" => Some(Inline::Strong),
        "_" | "??" => Some(Inline::Emph),
        "-" => Some(Inline::Strike),
        "+" | "^" | "~" => None,
        _ => return None,
    })
}

fn is_boundary(c: Option<char>) -> bool {
    c.is_none_or(|c| !c.is_alphanumeric())
}

/// Éléments d'une ligne de balisage wiki.
fn inline(text: &str) -> Vec<Inline> {
    let chars: Vec<char> = text.chars().collect();
    let mut out: Vec<Inline> = Vec::new();
    let mut plain = String::new();
    let mut i = 0;
    let flush = |plain: &mut String, out: &mut Vec<Inline>| {
        if !plain.is_empty() {
            push_inline(out, Inline::Text(std::mem::take(plain)));
        }
    };
    while i < chars.len() {
        let c = chars[i];
        let previous = i.checked_sub(1).map(|p| chars[p]);
        match c {
            '\\' if chars.get(i + 1) == Some(&'\\') => {
                flush(&mut plain, &mut out);
                out.push(Inline::Break);
                i += 2;
                continue;
            }
            '\\' if i + 1 < chars.len() => {
                plain.push(chars[i + 1]);
                i += 2;
                continue;
            }
            '{' if chars.get(i + 1) == Some(&'{') => {
                if let Some(end) = find(&chars, i + 2, "}}") {
                    flush(&mut plain, &mut out);
                    out.push(Inline::Code(chars[i + 2..end].iter().collect()));
                    i = end + 2;
                    continue;
                }
            }
            // Macro de texte (`{color:red}`, `{anchor:x}`…) : retirée, son contenu gardé.
            '{' => {
                if let Some(end) = find(&chars, i + 1, "}") {
                    let name: String = chars[i + 1..end].iter().collect();
                    if name.chars().next().is_some_and(|c| c.is_ascii_alphabetic())
                        && name
                            .chars()
                            .take_while(|c| *c != ':')
                            .all(|c| c.is_ascii_alphanumeric())
                    {
                        i = end + 1;
                        continue;
                    }
                }
            }
            '[' => {
                if let Some(end) = find(&chars, i + 1, "]") {
                    let inner: String = chars[i + 1..end].iter().collect();
                    flush(&mut plain, &mut out);
                    link(&inner, &mut out);
                    i = end + 1;
                    continue;
                }
            }
            '!' if chars.get(i + 1).is_some_and(|n| !n.is_whitespace()) => {
                if let Some(end) = find(&chars, i + 1, "!") {
                    let inner: String = chars[i + 1..end].iter().collect();
                    if !inner.contains(char::is_whitespace) {
                        flush(&mut plain, &mut out);
                        let target = inner.split('|').next().unwrap_or_default();
                        out.push(if target.contains("://") {
                            Inline::Image {
                                src: target.to_owned(),
                                alt: String::new(),
                            }
                        } else {
                            Inline::Code(target.to_owned())
                        });
                        i = end + 1;
                        continue;
                    }
                }
            }
            _ => {}
        }
        // Mise en forme : ouvrante en bord de mot, suivie d'un non-blanc ; fermante sur la ligne.
        let marker = if c == '?' && chars.get(i + 1) == Some(&'?') {
            "??"
        } else {
            match c {
                '*' => "*",
                '_' => "_",
                '-' => "-",
                '+' => "+",
                '^' => "^",
                '~' => "~",
                _ => "",
            }
        };
        if let Some(make) = emphasis(marker) {
            let width = marker.len();
            let next = chars.get(i + width).copied();
            if is_boundary(previous) && next.is_some_and(|n| !n.is_whitespace() && n != c) {
                if let Some(end) = closing(&chars, i + width, marker) {
                    flush(&mut plain, &mut out);
                    let inner: String = chars[i + width..end].iter().collect();
                    let children = inline(&inner);
                    match make {
                        Some(make) => push_inline(&mut out, make(children)),
                        None => children.into_iter().for_each(|child| push_inline(&mut out, child)),
                    }
                    i = end + width;
                    continue;
                }
            }
        }
        plain.push(c);
        i += 1;
    }
    flush(&mut plain, &mut out);
    out
}

fn find(chars: &[char], from: usize, needle: &str) -> Option<usize> {
    let needle: Vec<char> = needle.chars().collect();
    (from..chars.len()).find(|&i| chars[i..].starts_with(&needle))
}

/// Fermante d'une mise en forme : précédée d'un non-blanc, suivie d'un bord de mot.
fn closing(chars: &[char], from: usize, marker: &str) -> Option<usize> {
    let marker: Vec<char> = marker.chars().collect();
    (from + 1..chars.len()).find(|&i| {
        chars[i..].starts_with(&marker)
            && !chars[i - 1].is_whitespace()
            && is_boundary(chars.get(i + marker.len()).copied())
    })
}

/// `[texte|adresse]`, `[adresse]`, `[~nom]`, `[^pièce jointe]`, `[PROJ-1]`, `[#ancre]`.
fn link(inner: &str, out: &mut Vec<Inline>) {
    let (text, target) = match inner.split_once('|') {
        Some((text, target)) => (Some(text.trim()), target.trim()),
        None => (None, inner.trim()),
    };
    let inline = if let Some(user) = target.strip_prefix('~') {
        let user = user.strip_prefix("accountid:").map_or(user, |_| "user");
        Inline::Text(format!("@{}", text.unwrap_or(user)))
    } else if let Some(file) = target.strip_prefix('^') {
        Inline::Code(file.to_owned())
    } else if target.contains("://") || target.starts_with("mailto:") {
        Inline::Link {
            href: target.to_owned(),
            children: match text {
                Some(text) if !text.is_empty() => inline(text),
                _ => vec![Inline::Text(target.to_owned())],
            },
        }
    } else {
        Inline::Text(text.unwrap_or(target.trim_start_matches('#')).to_owned())
    };
    push_inline(out, inline);
}

/* --- Écriture ------------------------------------------------------------------------- */

/// Balisage wiki de Jira d'un texte Markdown (commentaire, description).
pub fn markdown_to_wiki(text: &str) -> String {
    write_blocks(&markdown::parse(text))
}

fn write_blocks(blocks: &[Block]) -> String {
    blocks
        .iter()
        .map(|b| write_block(b, ""))
        .filter(|b| !b.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

/// Bloc ; `prefix` : marqueurs de la liste parente (`*#`).
fn write_block(block: &Block, prefix: &str) -> String {
    match block {
        Block::Paragraph(inlines) => guard(&write_inlines(inlines, Where::Text)),
        Block::Heading(level, inlines) => format!("h{level}. {}", write_inlines(inlines, Where::Line)),
        Block::Code { lang, text } => {
            let text = text.trim_end_matches('\n');
            if lang.is_empty() {
                format!("{{noformat}}\n{text}\n{{noformat}}")
            } else {
                format!("{{code:{lang}}}\n{text}\n{{code}}")
            }
        }
        Block::Quote(blocks) => format!("{{quote}}\n{}\n{{quote}}", write_blocks(&unquote(blocks))),
        Block::Alert { title, blocks, .. } => {
            let title = write_inlines(title, Where::Line).replace(['|', '}'], " ");
            let open = if title.is_empty() {
                "{panel}".to_owned()
            } else {
                format!("{{panel:title={title}}}")
            };
            format!("{open}\n{}\n{{panel}}", write_blocks(blocks))
        }
        Block::List { ordered, items, .. } => {
            let marker = format!("{prefix}{}", if *ordered { '#' } else { '*' });
            let mut lines = Vec::new();
            for item in items {
                let mut first = true;
                let mut line = format!("{marker} ");
                if let Some(checked) = item.checked {
                    line.push_str(if checked { "(/) " } else { "(x) " });
                }
                for block in &item.blocks {
                    match block {
                        Block::List { .. } => {
                            if !first || item.checked.is_some() || line.trim() != marker {
                                lines.push(std::mem::take(&mut line));
                            }
                            lines.push(write_block(block, &marker));
                        }
                        Block::Paragraph(inlines) => {
                            if !first {
                                line.push_str(" \\\\ ");
                            }
                            line.push_str(&write_inlines(inlines, Where::Line));
                        }
                        other => {
                            if !line.trim().is_empty() && line.trim() != marker {
                                lines.push(std::mem::take(&mut line));
                            }
                            lines.push(write_block(other, ""));
                        }
                    }
                    first = false;
                }
                if !line.trim().is_empty() && line.trim() != marker {
                    lines.push(line);
                }
            }
            lines.retain(|l| !l.trim().is_empty());
            lines.join("\n")
        }
        Block::Rule => "----".into(),
        Block::Table { head, rows } => {
            let mut out = Vec::new();
            if let Some(head) = head {
                let cells: Vec<String> = head.iter().map(|c| write_inlines(c, Where::Cell)).collect();
                out.push(format!("||{}||", cells.join("||")));
            }
            for row in rows {
                let cells: Vec<String> = row
                    .iter()
                    .map(|c| {
                        let text = write_inlines(c, Where::Cell);
                        if text.is_empty() { " ".to_owned() } else { text }
                    })
                    .collect();
                out.push(format!("|{}|", cells.join("|")));
            }
            out.join("\n")
        }
    }
}

/// Citation dans une citation : `{quote}` ne s'imbrique pas.
fn unquote(blocks: &[Block]) -> Vec<Block> {
    blocks
        .iter()
        .flat_map(|b| match b {
            Block::Quote(inner) => unquote(inner),
            other => vec![other.clone()],
        })
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Where {
    Text,
    Line,
    Cell,
}

fn write_inlines(inlines: &[Inline], place: Where) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(text) => out.push_str(&escape(text, place)),
            Inline::Code(code) => {
                let code = code.replace('\n', " ");
                if !code.is_empty() {
                    out.push_str(&format!("{{{{{}}}}}", escape_code(&code)));
                }
            }
            Inline::Strong(children) => out.push_str(&wrap('*', &write_inlines(children, place))),
            Inline::Emph(children) => out.push_str(&wrap('_', &write_inlines(children, place))),
            Inline::Strike(children) => out.push_str(&wrap('-', &write_inlines(children, place))),
            Inline::Link { href, children } => {
                let text = write_inlines(children, place);
                if text.is_empty() || text == escape(href, place) {
                    out.push_str(&format!("[{href}]"));
                } else {
                    out.push_str(&format!("[{}|{href}]", text.replace(['[', ']'], "")));
                }
            }
            Inline::Image { src, .. } => out.push_str(&format!("!{src}!")),
            Inline::Break => match place {
                Where::Text => out.push('\n'),
                Where::Line | Where::Cell => out.push_str(" \\\\ "),
            },
            Inline::Task(checked) => out.push_str(if *checked { "(/) " } else { "(x) " }),
        }
    }
    out.trim().to_owned()
}

fn wrap(marker: char, inner: &str) -> String {
    let trimmed = inner.trim();
    if trimmed.is_empty() {
        return inner.to_owned();
    }
    format!("{marker}{trimmed}{marker}")
}

/// Code en ligne : seules les accolades fermantes le couperaient.
fn escape_code(code: &str) -> String {
    code.replace('}', "\\}").replace('{', "\\{")
}

/// Échappe ce qui ferait du texte un balisage : `{ } [ ] |` toujours, `!` devant un
/// non-blanc, et `* _ - + ^ ~ ?` en bord de mot.
fn escape(text: &str, place: Where) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        let previous = i.checked_sub(1).map(|p| chars[p]);
        let next = chars.get(i + 1).copied();
        let space = |c: Option<char>| c.is_none_or(char::is_whitespace);
        let escaped = match c {
            '{' | '}' | '[' | ']' | '|' | '\\' => true,
            '!' => !space(next),
            '*' | '_' | '-' | '+' | '^' | '~' | '?' => {
                let opener = is_boundary(previous) && !space(next);
                let closer = !space(previous) && is_boundary(next);
                opener || closer
            }
            '\n' => {
                out.push_str(if place == Where::Text { "\n" } else { " \\\\ " });
                continue;
            }
            _ => false,
        };
        if escaped {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

/// Début de ligne qui ferait un titre, une citation ou une liste : échappé.
fn guard(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            if heading(line).is_some() || line.starts_with("bq. ") || line.starts_with('#') {
                format!("\\{line}")
            } else {
                line.to_owned()
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lecture_du_balisage_wiki() {
        let wiki = "h2. Contexte\n\
            Le paiement *échoue* pour _certains_ clients (-ancien- {{OrderService}}).\n\
            Voir [la doc|https://doc.test/paiement] et [~camille], cf. [PAY-12].\n\
            \n\
            * étape un\n\
            ** sous-étape\n\
            * étape {color:red}deux{color}\n\
            # premier\n\
            \n\
            ||Navigateur||Résultat||\n\
            |Firefox|KO|\n\
            |Chrome|[OK|https://ci.test/1]|\n\
            \n\
            {code:java}\nint x = 1;\n{code}\n\
            {quote}cité{quote}\n\
            {panel:title=Attention}Prod seulement{panel}\n\
            ----\n\
            Capture : !capture.png|thumbnail! ligne\\\\suite, my_var_name et 3 * 4 - 1";
        assert_eq!(
            wiki_to_markdown(wiki),
            "## Contexte\n\n\
             Le paiement **échoue** pour *certains* clients (~~ancien~~ `OrderService`).\\\n\
             Voir [la doc](https://doc.test/paiement) et @camille, cf. PAY-12.\n\n\
             - étape un\n  - sous-étape\n- étape deux\n\n1. premier\n\n\
             | Navigateur | Résultat |\n| --- | --- |\n| Firefox | KO |\n| Chrome | [OK](https://ci.test/1) |\n\n\
             ```java\nint x = 1;\n```\n\n> cité\n\n> [!NOTE]\n> **Attention**\n>\n> Prod seulement\n\n---\n\n\
             Capture : `capture.png` ligne\\\nsuite, my_var_name et 3 \\* 4 - 1"
        );
    }

    #[test]
    fn listes_melangees_et_code_sur_une_ligne() {
        assert_eq!(
            wiki_to_markdown("# un\n#* puce\n# deux\n- carré"),
            "1. un\n   - puce\n2. deux\n\n- carré"
        );
        assert_eq!(wiki_to_markdown("{code}let x = 1;{code}"), "```\nlet x = 1;\n```");
        assert_eq!(wiki_to_markdown("{noformat}\n  a\n{noformat}"), "```\n  a\n```");
        assert_eq!(wiki_to_markdown("pas de -fin et e-mail"), "pas de -fin et e-mail");
        assert_eq!(wiki_to_markdown(""), "");
        // Accolade suivie d'un caractère de plusieurs octets : pas une macro.
        assert_eq!(wiki_to_markdown("{été} et {€}"), "{été} et {€}");
    }

    #[test]
    fn ecriture_en_balisage_wiki() {
        let markdown = "## Correction\n\nCorrigé dans **`OrderService`** : voir [la PR](https://github.com/o/r/pull/7).\nDéployé *hier* ~~demain~~.\n\n- un\n  - deux\n1. trois\n\n> cité\n\n```sql\nselect 1;\n```\n\n| a | b |\n|---|---|\n| [x] | |\n\nPas *de* {macro} ni [lien] ni !image ni *étoile ni snake_case.";
        assert_eq!(
            markdown_to_wiki(markdown),
            "h2. Correction\n\n\
             Corrigé dans *{{OrderService}}* : voir [la PR|https://github.com/o/r/pull/7].\nDéployé _hier_ -demain-.\n\n\
             * un\n** deux\n\n# trois\n\n{quote}\ncité\n{quote}\n\n{code:sql}\nselect 1;\n{code}\n\n\
             ||a||b||\n|\\[x\\]| |\n\n\
             Pas _de_ \\{macro\\} ni \\[lien\\] ni \\!image ni \\*étoile ni snake_case."
        );
        // Aller-retour.
        assert_eq!(
            wiki_to_markdown(&markdown_to_wiki("Un **gras** et `code`\n\n- [x] fait")),
            "Un **gras** et `code`\n\n- (/) fait"
        );
    }
}
