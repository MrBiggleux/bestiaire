//! Lecture du Markdown saisi par l'utilisateur (CommonMark + tableaux, barré, cases à cocher
//! de GFM) vers l'arbre commun, par `pulldown-cmark`.

use std::iter::Peekable;

use pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag};

use super::{Block, Inline, Item, push_inline};

type Events<'a> = Peekable<Parser<'a>>;

/// Blocs d'un texte Markdown. Un retour à la ligne simple est gardé comme tel : un
/// commentaire tapé dans une zone de texte garde ses lignes.
pub(crate) fn parse(text: &str) -> Vec<Block> {
    let options = Options::ENABLE_TABLES | Options::ENABLE_STRIKETHROUGH | Options::ENABLE_TASKLISTS;
    let mut events = Parser::new_ext(text, options).peekable();
    blocks(&mut events)
}

fn is_block(tag: &Tag) -> bool {
    !matches!(
        tag,
        Tag::Emphasis
            | Tag::Strong
            | Tag::Strikethrough
            | Tag::Superscript
            | Tag::Subscript
            | Tag::Link { .. }
            | Tag::Image { .. }
    )
}

/// Blocs jusqu'à la fin du conteneur ouvert (consommée) ou du texte.
fn blocks(events: &mut Events) -> Vec<Block> {
    let mut out = Vec::new();
    loop {
        match events.peek() {
            None => break,
            Some(Event::End(_)) => {
                events.next();
                break;
            }
            Some(Event::Start(tag)) if is_block(tag) => {
                let Some(Event::Start(tag)) = events.next() else {
                    unreachable!()
                };
                out.extend(block(tag, events));
            }
            Some(Event::Rule) => {
                events.next();
                out.push(Block::Rule);
            }
            // Texte direct d'un élément de liste serré : un paragraphe implicite.
            _ => {
                let mut inlines = Vec::new();
                while let Some(event) = events.peek() {
                    match event {
                        Event::End(_) | Event::Rule => break,
                        Event::Start(tag) if is_block(tag) => break,
                        _ => {
                            let event = events.next().expect("évènement lu");
                            inline_event(event, events, &mut inlines);
                        }
                    }
                }
                if !inlines.is_empty() {
                    out.push(Block::Paragraph(inlines));
                }
            }
        }
    }
    out
}

fn block(tag: Tag, events: &mut Events) -> Vec<Block> {
    vec![match tag {
        Tag::Paragraph => Block::Paragraph(inlines(events)),
        Tag::Heading { level, .. } => Block::Heading(level as u8, inlines(events)),
        Tag::BlockQuote(_) => Block::Quote(blocks(events)),
        Tag::CodeBlock(kind) => {
            let lang = match kind {
                CodeBlockKind::Fenced(info) => info.split_whitespace().next().unwrap_or_default().to_owned(),
                CodeBlockKind::Indented => String::new(),
            };
            Block::Code {
                lang,
                text: raw_text(events),
            }
        }
        Tag::HtmlBlock => Block::Paragraph(vec![Inline::Text(raw_text(events).trim().to_owned())]),
        Tag::List(start) => {
            let mut items = Vec::new();
            loop {
                match events.next() {
                    Some(Event::Start(Tag::Item)) => items.push(item(events)),
                    Some(Event::End(_)) | None => break,
                    Some(_) => {}
                }
            }
            Block::List {
                ordered: start.is_some(),
                start: start.unwrap_or(1),
                items,
            }
        }
        Tag::Item => {
            let item = item(events);
            return item.blocks;
        }
        Tag::Table(_) => {
            let mut head = None;
            let mut rows = Vec::new();
            loop {
                match events.next() {
                    Some(Event::Start(Tag::TableHead)) => head = Some(cells(events)),
                    Some(Event::Start(Tag::TableRow)) => rows.push(cells(events)),
                    Some(Event::End(_)) | None => break,
                    Some(_) => {}
                }
            }
            Block::Table { head, rows }
        }
        // Notes de bas de page, listes de définitions, métadonnées : leur contenu seul.
        _ => return blocks(events),
    }]
}

fn item(events: &mut Events) -> Item {
    let mut blocks = blocks(events);
    let mut checked = None;
    if let Some(Block::Paragraph(inlines)) = blocks.first_mut()
        && let Some(Inline::Task(done)) = inlines.first()
    {
        checked = Some(*done);
        inlines.remove(0);
        if let Some(Inline::Text(text)) = inlines.first_mut() {
            *text = text.trim_start().to_owned();
        }
    }
    Item { checked, blocks }
}

fn cells(events: &mut Events) -> Vec<Vec<Inline>> {
    let mut cells = Vec::new();
    loop {
        match events.next() {
            Some(Event::Start(Tag::TableCell)) => cells.push(inlines(events)),
            Some(Event::End(_)) | None => return cells,
            Some(_) => {}
        }
    }
}

/// Texte brut jusqu'à la fin du bloc (code, HTML).
fn raw_text(events: &mut Events) -> String {
    let mut text = String::new();
    for event in events.by_ref() {
        match event {
            Event::Text(t) | Event::Html(t) | Event::Code(t) => text.push_str(&t),
            Event::End(_) => break,
            _ => {}
        }
    }
    text
}

/// Éléments jusqu'à la fin de la mise en forme ou du bloc ouvert (consommée).
fn inlines(events: &mut Events) -> Vec<Inline> {
    let mut out = Vec::new();
    while let Some(event) = events.next() {
        if matches!(event, Event::End(_)) {
            break;
        }
        inline_event(event, events, &mut out);
    }
    out
}

fn inline_event(event: Event, events: &mut Events, out: &mut Vec<Inline>) {
    let inline = match event {
        Event::Text(text) => Inline::Text(text.into_string()),
        Event::Code(code) | Event::InlineMath(code) | Event::DisplayMath(code) => Inline::Code(code.into_string()),
        Event::SoftBreak | Event::HardBreak => Inline::Break,
        Event::Html(html) | Event::InlineHtml(html) => {
            let tag = html.trim().to_ascii_lowercase();
            if matches!(tag.as_str(), "<br>" | "<br/>" | "<br />") {
                Inline::Break
            } else {
                Inline::Text(html.into_string())
            }
        }
        Event::TaskListMarker(done) => Inline::Task(done),
        Event::FootnoteReference(label) => Inline::Text(format!("[^{label}]")),
        Event::Rule => Inline::Text("---".into()),
        Event::Start(tag) => match tag {
            Tag::Strong => Inline::Strong(inlines(events)),
            Tag::Emphasis => Inline::Emph(inlines(events)),
            Tag::Strikethrough => Inline::Strike(inlines(events)),
            Tag::Link { dest_url, .. } => Inline::Link {
                href: dest_url.into_string(),
                children: inlines(events),
            },
            Tag::Image { dest_url, .. } => Inline::Image {
                src: dest_url.into_string(),
                alt: super::inline_text(&inlines(events)),
            },
            // Exposant, indice, ou bloc inattendu : le contenu seul.
            _ => {
                for inline in inlines(events) {
                    push_inline(out, inline);
                }
                return;
            }
        },
        Event::End(_) => return,
    };
    push_inline(out, inline);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lecture_du_markdown() {
        let doc = parse(
            "# Titre\n\nUn **gras** et `code`\nligne 2\n\n- [x] fait\n- à faire\n  1. sous\n\n```js\nx\n```\n\n| a | b |\n|---|---|\n| 1 | 2 |",
        );
        assert_eq!(doc[0], Block::Heading(1, vec![Inline::Text("Titre".into())]));
        assert_eq!(
            doc[1],
            Block::Paragraph(vec![
                Inline::Text("Un ".into()),
                Inline::Strong(vec![Inline::Text("gras".into())]),
                Inline::Text(" et ".into()),
                Inline::Code("code".into()),
                Inline::Break,
                Inline::Text("ligne 2".into()),
            ])
        );
        let Block::List {
            items, ordered: false, ..
        } = &doc[2]
        else {
            panic!("{:?}", doc[2])
        };
        assert_eq!(items[0].checked, Some(true));
        assert_eq!(
            items[0].blocks,
            vec![Block::Paragraph(vec![Inline::Text("fait".into())])]
        );
        assert_eq!(items[1].checked, None);
        assert!(matches!(items[1].blocks[1], Block::List { ordered: true, .. }));
        assert_eq!(
            doc[3],
            Block::Code {
                lang: "js".into(),
                text: "x\n".into()
            }
        );
        let Block::Table { head: Some(head), rows } = &doc[4] else {
            panic!("{:?}", doc[4])
        };
        assert_eq!(head.len(), 2);
        assert_eq!(rows[0][1], vec![Inline::Text("2".into())]);
    }
}
