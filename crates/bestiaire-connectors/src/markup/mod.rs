//! Conversions de texte riche entre Markdown et les formats d'Atlassian, sans réseau :
//!
//! - Jira Cloud (API REST v3) : ADF, l'« Atlassian Document Format » en JSON
//!   ([`adf_to_markdown`], [`markdown_to_adf`]) ;
//! - Jira Server / Data Center (API REST v2) : balisage wiki ([`wiki_to_markdown`],
//!   [`markdown_to_wiki`]) ;
//! - Confluence : format de stockage XHTML ([`storage_to_markdown`], [`markdown_to_storage`]
//!   pour les commentaires).
//!
//! Chaque format est lu vers un même arbre ([`Block`], [`Inline`]), rendu ensuite en Markdown
//! (CommonMark et GFM : tableaux, cases à cocher, barré, alertes `> [!NOTE]`). Ce qu'un format
//! a de plus que Markdown (macros, médias, extensions) devient un repère opaque `` `{nom}` ``,
//! jamais un texte traduit. Le Markdown saisi est lu par `pulldown-cmark`.

mod adf;
mod html;
mod markdown;
mod storage;
mod wiki;

pub use adf::{adf_plain_text, adf_to_markdown, markdown_to_adf};
pub use storage::{StorageLinks, markdown_to_storage, storage_to_markdown};
pub use wiki::{markdown_to_wiki, wiki_to_markdown};

/// Bloc d'un document.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Block {
    Paragraph(Vec<Inline>),
    /// Niveau 1 à 6.
    Heading(u8, Vec<Inline>),
    Code {
        lang: String,
        text: String,
    },
    Quote(Vec<Block>),
    /// Encadré (panneau Confluence ou ADF, `{panel}`) : alerte GFM, titre facultatif.
    Alert {
        kind: AlertKind,
        title: Vec<Inline>,
        blocks: Vec<Block>,
    },
    List {
        ordered: bool,
        start: u64,
        items: Vec<Item>,
    },
    Rule,
    /// Tableau : en-tête facultatif (la première ligne en tient lieu), puis les lignes.
    Table {
        head: Option<Vec<Vec<Inline>>>,
        rows: Vec<Vec<Vec<Inline>>>,
    },
}

#[derive(Debug, Clone, PartialEq)]
pub(crate) struct Item {
    /// Case à cocher : `Some(true)` cochée.
    pub checked: Option<bool>,
    pub blocks: Vec<Block>,
}

/// Type d'alerte GFM.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl AlertKind {
    fn name(self) -> &'static str {
        match self {
            Self::Note => "NOTE",
            Self::Tip => "TIP",
            Self::Important => "IMPORTANT",
            Self::Warning => "WARNING",
            Self::Caution => "CAUTION",
        }
    }
}

/// Élément d'une ligne de texte.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Inline {
    Text(String),
    Code(String),
    Strong(Vec<Inline>),
    Emph(Vec<Inline>),
    Strike(Vec<Inline>),
    Link {
        href: String,
        children: Vec<Inline>,
    },
    Image {
        src: String,
        alt: String,
    },
    /// Retour à la ligne forcé.
    Break,
    /// Case à cocher lue dans le Markdown (rattachée ensuite à l'élément de liste).
    Task(bool),
}

/// Repère opaque d'une macro ou d'un contenu sans équivalent : `` `{nom}` ``.
pub(crate) fn placeholder(name: &str) -> Inline {
    let name = name.trim();
    Inline::Code(format!("{{{}}}", if name.is_empty() { "?" } else { name }))
}

/// Ajoute un élément en fusionnant deux textes, ou deux mises en forme identiques, voisins.
pub(crate) fn push_inline(out: &mut Vec<Inline>, inline: Inline) {
    match (out.last_mut(), inline) {
        (_, Inline::Text(text)) if text.is_empty() => {}
        (Some(Inline::Text(last)), Inline::Text(text)) => last.push_str(&text),
        (Some(Inline::Strong(last)), Inline::Strong(children))
        | (Some(Inline::Emph(last)), Inline::Emph(children))
        | (Some(Inline::Strike(last)), Inline::Strike(children)) => {
            for child in children {
                push_inline(last, child);
            }
        }
        (
            Some(Inline::Link {
                href: last_href,
                children: last,
            }),
            Inline::Link { href, children },
        ) if *last_href == href => {
            for child in children {
                push_inline(last, child);
            }
        }
        (_, inline) => out.push(inline),
    }
}

/// Texte d'éléments, sans mise en forme.
pub(crate) fn inline_text(inlines: &[Inline]) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(text) | Inline::Code(text) => out.push_str(text),
            Inline::Strong(children) | Inline::Emph(children) | Inline::Strike(children) => {
                out.push_str(&inline_text(children))
            }
            Inline::Link { children, .. } => out.push_str(&inline_text(children)),
            Inline::Image { alt, .. } => out.push_str(alt),
            Inline::Break => out.push(' '),
            Inline::Task(_) => {}
        }
    }
    out
}

/// Texte brut d'un document : les mots de chaque bloc, séparés par une espace.
pub(crate) fn plain_text(blocks: &[Block]) -> String {
    let mut parts = Vec::new();
    collect_text(blocks, &mut parts);
    parts.join(" ").split_whitespace().collect::<Vec<_>>().join(" ")
}

fn collect_text(blocks: &[Block], parts: &mut Vec<String>) {
    for block in blocks {
        match block {
            Block::Paragraph(inlines) | Block::Heading(_, inlines) => parts.push(inline_text(inlines)),
            Block::Code { text, .. } => parts.push(text.clone()),
            Block::Quote(blocks) => collect_text(blocks, parts),
            Block::Alert { title, blocks, .. } => {
                parts.push(inline_text(title));
                collect_text(blocks, parts);
            }
            Block::List { items, .. } => {
                for item in items {
                    collect_text(&item.blocks, parts);
                }
            }
            Block::Rule => {}
            Block::Table { head, rows } => {
                for row in head.iter().chain(rows) {
                    for cell in row {
                        parts.push(inline_text(cell));
                    }
                }
            }
        }
    }
}

/// Aplatit des blocs en une ligne (cellule de tableau, titre) : paragraphes séparés par un
/// retour à la ligne, éléments de liste précédés d'une puce.
pub(crate) fn flatten(blocks: Vec<Block>) -> Vec<Inline> {
    let mut out = Vec::new();
    for block in blocks {
        let inlines = match block {
            Block::Paragraph(inlines) | Block::Heading(_, inlines) => inlines,
            Block::Code { text, .. } => vec![Inline::Code(text.split_whitespace().collect::<Vec<_>>().join(" "))],
            Block::Quote(blocks) => flatten(blocks),
            Block::Alert { title, blocks, .. } => {
                let mut inlines = title;
                if !inlines.is_empty() {
                    inlines.push(Inline::Text(" ".into()));
                }
                inlines.extend(flatten(blocks));
                inlines
            }
            Block::List { items, .. } => {
                let mut inlines = Vec::new();
                for item in items {
                    if !inlines.is_empty() {
                        inlines.push(Inline::Break);
                    }
                    inlines.push(Inline::Text("• ".into()));
                    inlines.extend(flatten(item.blocks));
                }
                inlines
            }
            Block::Rule => continue,
            Block::Table { head, rows } => {
                let mut inlines = Vec::new();
                for row in head.into_iter().chain(rows) {
                    if !inlines.is_empty() {
                        inlines.push(Inline::Break);
                    }
                    for (i, cell) in row.into_iter().enumerate() {
                        if i > 0 {
                            inlines.push(Inline::Text(" · ".into()));
                        }
                        inlines.extend(cell);
                    }
                }
                inlines
            }
        };
        if inlines.is_empty() {
            continue;
        }
        if !out.is_empty() {
            out.push(Inline::Break);
        }
        for inline in inlines {
            push_inline(&mut out, inline);
        }
    }
    out
}

/// Fusionne les textes voisins, réduit les blancs (HTML) et retire ceux des extrémités et des
/// retours à la ligne.
pub(crate) fn tidy(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut merged: Vec<Inline> = Vec::new();
    for inline in inlines {
        let inline = match inline {
            Inline::Text(text) => Inline::Text(collapse(&text)),
            Inline::Strong(children) => Inline::Strong(tidy_inner(children)),
            Inline::Emph(children) => Inline::Emph(tidy_inner(children)),
            Inline::Strike(children) => Inline::Strike(tidy_inner(children)),
            Inline::Link { href, children } => Inline::Link {
                href,
                children: tidy_inner(children),
            },
            other => other,
        };
        push_inline(&mut merged, inline);
    }
    // Blancs doublés d'un nœud à l'autre, et autour des retours à la ligne.
    let mut out: Vec<Inline> = Vec::new();
    for inline in merged {
        let previous_space = out
            .last()
            .is_none_or(|last| ends_with_space(last) || *last == Inline::Break);
        match inline {
            Inline::Text(text) => {
                let text = if previous_space {
                    text.trim_start().to_owned()
                } else {
                    text
                };
                push_inline(&mut out, Inline::Text(text));
            }
            Inline::Break => {
                trim_end(&mut out);
                if !out.is_empty() {
                    out.push(Inline::Break);
                }
            }
            mut other => {
                if previous_space {
                    trim_start_inline(&mut other);
                }
                out.push(other);
            }
        }
    }
    trim_end(&mut out);
    while out.last() == Some(&Inline::Break) {
        out.pop();
        trim_end(&mut out);
    }
    out
}

/// Comme [`tidy`], sans retirer les blancs des extrémités (ils séparent des mots voisins).
fn tidy_inner(inlines: Vec<Inline>) -> Vec<Inline> {
    let mut out = Vec::new();
    for inline in inlines {
        let inline = match inline {
            Inline::Text(text) => Inline::Text(collapse(&text)),
            other => other,
        };
        push_inline(&mut out, inline);
    }
    out
}

/// Retire les blancs du début d'une mise en forme (après un blanc ou en début de ligne).
fn trim_start_inline(inline: &mut Inline) {
    if let Inline::Strong(children)
    | Inline::Emph(children)
    | Inline::Strike(children)
    | Inline::Link { children, .. } = inline
    {
        if let Some(first) = children.first_mut() {
            match first {
                Inline::Text(text) => *text = text.trim_start().to_owned(),
                other => trim_start_inline(other),
            }
        }
    }
}

fn ends_with_space(inline: &Inline) -> bool {
    match inline {
        Inline::Text(text) => text.ends_with(' '),
        _ => false,
    }
}

fn trim_end(out: &mut Vec<Inline>) {
    if let Some(Inline::Text(text)) = out.last_mut() {
        let trimmed = text.trim_end().len();
        text.truncate(trimmed);
        if text.is_empty() {
            out.pop();
        }
    }
}

/// Suite de blancs → une espace.
fn collapse(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut space = false;
    for c in text.chars() {
        if c.is_whitespace() && c != '\u{a0}' {
            if !space {
                out.push(' ');
            }
            space = true;
        } else {
            out.push(if c == '\u{a0}' { ' ' } else { c });
            space = false;
        }
    }
    out
}

/* --- Rendu Markdown ------------------------------------------------------------------- */

/// Rend un document en Markdown (blocs séparés par une ligne vide).
pub(crate) fn render(blocks: &[Block]) -> String {
    blocks
        .iter()
        .map(render_block)
        .filter(|b| !b.trim().is_empty())
        .collect::<Vec<_>>()
        .join("\n\n")
}

fn render_block(block: &Block) -> String {
    match block {
        Block::Paragraph(inlines) => guard_lines(&render_inlines(inlines, Context::Text)),
        Block::Heading(level, inlines) => {
            let text = render_inlines(inlines, Context::Line);
            if text.is_empty() {
                return String::new();
            }
            format!("{} {text}", "#".repeat((*level).clamp(1, 6) as usize))
        }
        Block::Code { lang, text } => {
            let text = text.trim_end_matches('\n');
            let longest = longest_run(text, '`');
            let fence = "`".repeat(longest.max(2) + 1);
            let lang = lang.split_whitespace().next().unwrap_or_default();
            format!("{fence}{lang}\n{text}\n{fence}")
        }
        Block::Quote(blocks) => prefix_lines(&render(blocks), "> "),
        Block::Alert { kind, title, blocks } => {
            let mut inner = Vec::new();
            let title = render_inlines(title, Context::Line);
            if !title.is_empty() {
                inner.push(format!("**{title}**"));
            }
            let body = render(blocks);
            if !body.is_empty() {
                inner.push(body);
            }
            let mut out = format!("> [!{}]", kind.name());
            if !inner.is_empty() {
                out.push('\n');
                out.push_str(&prefix_lines(&inner.join("\n\n"), "> "));
            }
            out
        }
        Block::List { ordered, start, items } => {
            let mut out = Vec::new();
            for (i, item) in items.iter().enumerate() {
                let mut marker = if *ordered {
                    format!("{}. ", start + i as u64)
                } else {
                    "- ".to_owned()
                };
                let indent = " ".repeat(marker.len());
                if let Some(checked) = item.checked {
                    marker.push_str(if checked { "[x] " } else { "[ ] " });
                }
                // Sous-liste collée à son élément (sinon la liste deviendrait « aérée »).
                let mut body = String::new();
                for block in &item.blocks {
                    let text = render_block(block);
                    if text.trim().is_empty() {
                        continue;
                    }
                    if !body.is_empty() {
                        body.push_str(if matches!(block, Block::List { .. }) {
                            "\n"
                        } else {
                            "\n\n"
                        });
                    }
                    body.push_str(&text);
                }
                let mut lines = body.lines();
                let first = lines.next().unwrap_or_default();
                let mut text = format!("{marker}{first}").trim_end().to_owned();
                for line in lines {
                    text.push('\n');
                    if !line.is_empty() {
                        text.push_str(&indent);
                        text.push_str(line);
                    }
                }
                out.push(text);
            }
            out.join("\n")
        }
        Block::Rule => "---".into(),
        Block::Table { head, rows } => render_table(head.as_ref(), rows),
    }
}

fn render_table(head: Option<&Vec<Vec<Inline>>>, rows: &[Vec<Vec<Inline>>]) -> String {
    let (head, rows) = match head {
        Some(head) => (head.as_slice(), rows),
        None => match rows.split_first() {
            Some((first, rest)) => (first.as_slice(), rest),
            None => return String::new(),
        },
    };
    let width = rows.iter().map(Vec::len).chain([head.len()]).max().unwrap_or(0).max(1);
    let line = |cells: &[Vec<Inline>]| {
        let mut out = String::from("|");
        for i in 0..width {
            let cell = cells
                .get(i)
                .map(|c| render_inlines(c, Context::Cell))
                .unwrap_or_default();
            out.push_str(&format!(" {cell} |"));
        }
        out
    };
    let mut out = vec![line(head), format!("|{}", " --- |".repeat(width))];
    out.extend(rows.iter().map(|row| line(row)));
    out.join("\n")
}

/// Où se trouve le texte rendu : il ne doit pas y produire de structure.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Context {
    /// Paragraphe : les retours à la ligne sont gardés.
    Text,
    /// Titre : une seule ligne.
    Line,
    /// Cellule de tableau : une seule ligne, `|` échappé.
    Cell,
}

fn render_inlines(inlines: &[Inline], context: Context) -> String {
    render_inner(inlines, context).trim().to_owned()
}

/// Comme [`render_inlines`], blancs des extrémités gardés (contenu d'une mise en forme).
fn render_inner(inlines: &[Inline], context: Context) -> String {
    let mut out = String::new();
    for inline in inlines {
        match inline {
            Inline::Text(text) => out.push_str(&escape(text, context)),
            Inline::Code(code) => out.push_str(&code_span(code, context)),
            Inline::Strong(children) => out.push_str(&wrap("**", &render_inner(children, context))),
            Inline::Emph(children) => out.push_str(&wrap("*", &render_inner(children, context))),
            Inline::Strike(children) => out.push_str(&wrap("~~", &render_inner(children, context))),
            Inline::Link { href, children } => {
                let text = render_inner(children, context).trim().to_owned();
                let href = href.trim();
                if href.is_empty() {
                    out.push_str(&text);
                } else if text.is_empty() || (text == escape(href, context) && href.contains("://")) {
                    out.push_str(&format!("<{}>", href.replace(['<', '>', ' '], "")));
                } else {
                    out.push_str(&format!("[{text}]({})", destination(href)));
                }
            }
            Inline::Image { src, alt } => {
                out.push_str(&format!("![{}]({})", escape(alt, context), destination(src)));
            }
            Inline::Break => match context {
                Context::Text => {
                    let trimmed = out.trim_end_matches(' ').len();
                    out.truncate(trimmed);
                    if !out.is_empty() {
                        out.push_str("\\\n");
                    }
                }
                Context::Line | Context::Cell => {
                    if !out.ends_with(' ') && !out.is_empty() {
                        out.push(' ');
                    }
                }
            },
            Inline::Task(checked) => out.push_str(if *checked { "[x] " } else { "[ ] " }),
        }
    }
    out
}

/// `**texte**` : les blancs des extrémités restent à l'extérieur (sinon pas de mise en forme).
fn wrap(marker: &str, inner: &str) -> String {
    let trimmed = inner.trim();
    if trimmed.is_empty() {
        return inner.to_owned();
    }
    let start = &inner[..inner.len() - inner.trim_start().len()];
    let end = &inner[inner.trim_end().len()..];
    format!("{start}{marker}{trimmed}{marker}{end}")
}

fn destination(href: &str) -> String {
    if href.contains([' ', '(', ')', '<', '>']) {
        format!("<{}>", href.replace('<', "%3C").replace('>', "%3E"))
    } else {
        href.to_owned()
    }
}

fn code_span(code: &str, context: Context) -> String {
    let code = code.replace('\n', " ");
    let code = if context == Context::Cell {
        code.replace('|', "\\|")
    } else {
        code
    };
    if code.is_empty() {
        return String::new();
    }
    let fence = "`".repeat(longest_run(&code, '`') + 1);
    let pad = if code.starts_with('`') || code.ends_with('`') {
        " "
    } else {
        ""
    };
    format!("{fence}{pad}{code}{pad}{fence}")
}

fn longest_run(text: &str, c: char) -> usize {
    let (mut longest, mut current) = (0, 0);
    for ch in text.chars() {
        if ch == c {
            current += 1;
            longest = longest.max(current);
        } else {
            current = 0;
        }
    }
    longest
}

/// Échappe ce qui ferait du texte une mise en forme Markdown.
fn escape(text: &str, context: Context) -> String {
    let chars: Vec<char> = text.chars().collect();
    let mut out = String::with_capacity(text.len());
    for (i, &c) in chars.iter().enumerate() {
        let previous = i.checked_sub(1).map(|p| chars[p]);
        let next = chars.get(i + 1).copied();
        let word = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let escaped = match c {
            '\\' | '`' | '*' | '[' | ']' | '~' => true,
            // `snake_case` n'est jamais mis en forme : seuls les `_` en bord de mot comptent.
            '_' => !(word(previous) && word(next)),
            '<' => next.is_some_and(|n| n.is_ascii_alphabetic() || matches!(n, '/' | '!' | '?')),
            '|' => context == Context::Cell,
            '\n' => {
                out.push(if context == Context::Text { '\n' } else { ' ' });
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

/// Début de ligne qui deviendrait un titre, une citation, une liste ou une barre : échappé.
fn guard_lines(text: &str) -> String {
    text.split('\n').map(guard_line).collect::<Vec<_>>().join("\n")
}

fn guard_line(line: &str) -> String {
    let trimmed = line.trim_start();
    let indent = &line[..line.len() - trimmed.len()];
    let first = trimmed.chars().next();
    let rest = &trimmed[first.map_or(0, char::len_utf8)..];
    let digits = trimmed.chars().take_while(char::is_ascii_digit).count();
    let guarded = match first {
        Some('#' | '>') => format!("\\{trimmed}"),
        Some('-' | '+' | '=') if rest.is_empty() || rest.starts_with(' ') || rest.chars().all(|c| Some(c) == first) => {
            format!("\\{trimmed}")
        }
        Some(_) if digits > 0 && digits <= 9 => {
            let after = &trimmed[digits..];
            match after.chars().next() {
                Some(c @ ('.' | ')')) if after[1..].is_empty() || after[1..].starts_with(' ') => {
                    format!("{}\\{c}{}", &trimmed[..digits], &after[1..])
                }
                _ => return line.to_owned(),
            }
        }
        _ => return line.to_owned(),
    };
    format!("{indent}{guarded}")
}

fn prefix_lines(text: &str, prefix: &str) -> String {
    text.lines()
        .map(|line| {
            if line.is_empty() {
                prefix.trim_end().to_owned()
            } else {
                format!("{prefix}{line}")
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Date `AAAA-MM-JJ` (UTC) d'un instant en millisecondes depuis l'époque Unix.
pub(crate) fn date_from_millis(millis: i64) -> String {
    let days = millis.div_euclid(86_400_000);
    // Algorithme « civil from days » de Howard Hinnant.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    format!("{year:04}-{month:02}-{day:02}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(t: &str) -> Inline {
        Inline::Text(t.into())
    }

    #[test]
    fn rendu_des_blocs() {
        let doc = vec![
            Block::Heading(2, vec![text("Contexte")]),
            Block::Paragraph(vec![
                text("Voir "),
                Inline::Strong(vec![text("le code ")]),
                text("et "),
                Inline::Link {
                    href: "https://x.test/a b".into(),
                    children: vec![text("la doc")],
                },
                Inline::Break,
                text("1. pas une liste"),
            ]),
            Block::List {
                ordered: true,
                start: 1,
                items: vec![
                    Item {
                        checked: None,
                        blocks: vec![
                            Block::Paragraph(vec![text("un")]),
                            Block::List {
                                ordered: false,
                                start: 1,
                                items: vec![Item {
                                    checked: Some(true),
                                    blocks: vec![Block::Paragraph(vec![text("fait")])],
                                }],
                            },
                        ],
                    },
                    Item {
                        checked: None,
                        blocks: vec![Block::Paragraph(vec![text("deux")])],
                    },
                ],
            },
            Block::Code {
                lang: "rust".into(),
                text: "let x = 1;\n".into(),
            },
            Block::Alert {
                kind: AlertKind::Warning,
                title: vec![text("Attention")],
                blocks: vec![Block::Paragraph(vec![text("chaud")])],
            },
            Block::Table {
                head: None,
                rows: vec![
                    vec![vec![text("a|b")], vec![text("c")]],
                    vec![vec![Inline::Code("x".into())]],
                ],
            },
        ];
        assert_eq!(
            render(&doc),
            "## Contexte\n\nVoir **le code** et [la doc](<https://x.test/a b>)\\\n1\\. pas une liste\n\n\
             1. un\n   - [x] fait\n2. deux\n\n```rust\nlet x = 1;\n```\n\n\
             > [!WARNING]\n> **Attention**\n>\n> chaud\n\n| a\\|b | c |\n| --- | --- |\n| `x` |  |"
        );
    }

    #[test]
    fn echappements() {
        assert_eq!(
            escape("a *b* snake_case _x_ [l] <div> 3 < 4", Context::Text),
            "a \\*b\\* snake_case \\_x\\_ \\[l\\] \\<div> 3 < 4"
        );
        assert_eq!(
            guard_lines("# pas un titre\n- pas une puce\n10) non\nnormal"),
            "\\# pas un titre\n\\- pas une puce\n10\\) non\nnormal"
        );
        assert_eq!(code_span("a`b", Context::Text), "``a`b``");
        assert_eq!(wrap("**", " gras "), " **gras** ");
    }

    #[test]
    fn nettoyage_des_blancs() {
        let inlines = tidy(vec![
            text("  Bonjour \n "),
            Inline::Strong(vec![text("  tout")]),
            text("  le monde "),
            Inline::Break,
            text(" suite  "),
        ]);
        assert_eq!(
            render_inlines(&inlines, Context::Text),
            "Bonjour **tout** le monde\\\nsuite"
        );
    }

    /// Entrées malformées ou tronquées : jamais de panique, quel que soit le format.
    #[test]
    fn entrees_malmenees() {
        let samples = [
            "",
            "{",
            "{{",
            "}}{{x",
            "[",
            "[|",
            "!",
            "!!",
            "*",
            "**_-+^~??",
            "h1.",
            "h7. x",
            "||",
            "|a||b",
            "# * - ##*",
            "{code",
            "{code:",
            "{panel:title=",
            "\\",
            "\\\\",
            "<",
            "<a",
            "<a href=\"",
            "<a b='",
            "</",
            "<!--",
            "<![CDATA[",
            "&",
            "&#",
            "&#xZZ;",
            "&#1114112;",
            "<p><table><tr><td>",
            "é{é[é!é*é",
            "```",
            "> > >",
            "- [ ]",
            "1)",
            "<ac:link><ri:page/></ac:link>",
            "<ac:structured-macro/>",
        ];
        for sample in samples {
            let _ = wiki_to_markdown(sample);
            let _ = markdown_to_wiki(sample);
            let _ = adf_to_markdown(&markdown_to_adf(sample));
            let _ = storage_to_markdown(sample, &StorageLinks::default());
        }
        let _ = adf_to_markdown(
            &serde_json::json!({ "type": "doc", "content": [{ "type": "table" }, { "type": "listItem" }, 3, { "type": "text" }] }),
        );
    }

    #[test]
    fn dates() {
        assert_eq!(date_from_millis(0), "1970-01-01");
        assert_eq!(date_from_millis(1_793_404_800_000), "2026-10-31");
        assert_eq!(date_from_millis(951_782_400_000), "2000-02-29");
    }
}
