//! Séquences d'échappement ANSI des sorties de terminal (npm, Angular CLI, `tsc --pretty`,
//! `dotnet build`…) : retirées du texte avant l'analyse, les couleurs et styles gardés en
//! plages ([`AnsiSpan`]) pour l'affichage.
//!
//! Reconnu : SGR (`ESC [ … m`) avec les 16 couleurs, les 256 couleurs (`38;5;n`), les
//! couleurs 24 bits (`38;2;r;g;b`, aussi avec `:`), gras, atténué, italique, souligné. Les
//! autres séquences (curseur, effacement, titres et liens OSC) sont retirées sans effet.
//! Même lecture côté interface : `ansiToSpans` de `@bestiaire/log-render`.

use std::borrow::Cow;

use serde::{Serialize, Serializer};

const ESC: char = '\u{1b}';

/// Couleur d'une plage : une des 256 couleurs de la palette du terminal (0 à 15 : couleurs
/// du thème, `--ansi-black` à `--ansi-bright-white`), ou une couleur 24 bits.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AnsiColor {
    Indexed(u8),
    Rgb(u8, u8, u8),
}

/// Sérialisée en nombre (index de la palette) ou en `#rrggbb`.
impl Serialize for AnsiColor {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match *self {
            Self::Indexed(index) => serializer.serialize_u8(index),
            Self::Rgb(r, g, b) => serializer.serialize_str(&format!("#{r:02x}{g:02x}{b:02x}")),
        }
    }
}

/// Style courant (attributs SGR).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnsiStyle {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub fg: Option<AnsiColor>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bg: Option<AnsiColor>,
    #[serde(skip_serializing_if = "is_false")]
    pub bold: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub dim: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub italic: bool,
    #[serde(skip_serializing_if = "is_false")]
    pub underline: bool,
}

fn is_false(value: &bool) -> bool {
    !value
}

impl AnsiStyle {
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    /// Applique les paramètres d'une séquence SGR (`ESC [ params m`).
    fn apply(&mut self, params: &str) {
        let number = |p: &str| p.parse::<u16>().unwrap_or(0);
        let mut groups = params.split(';');
        while let Some(group) = groups.next() {
            // Forme à deux-points (`38:5:n`, `38:2::r:g:b`) : la couleur est dans le groupe.
            let mut parts = group.split(':');
            let code = number(parts.next().unwrap_or(""));
            match code {
                0 => *self = Self::default(),
                1 => self.bold = true,
                2 => self.dim = true,
                3 => self.italic = true,
                4 => self.underline = true,
                21 | 22 => {
                    self.bold = false;
                    self.dim = false;
                }
                23 => self.italic = false,
                24 => self.underline = false,
                30..=37 => self.fg = Some(AnsiColor::Indexed((code - 30) as u8)),
                39 => self.fg = None,
                40..=47 => self.bg = Some(AnsiColor::Indexed((code - 40) as u8)),
                49 => self.bg = None,
                90..=97 => self.fg = Some(AnsiColor::Indexed((code - 90 + 8) as u8)),
                100..=107 => self.bg = Some(AnsiColor::Indexed((code - 100 + 8) as u8)),
                38 | 48 => {
                    let sub: Vec<u16> = parts.map(number).collect();
                    let mut next = |i: usize| match sub.is_empty() {
                        true => groups.next().map_or(0, number),
                        false => sub.get(i).copied().unwrap_or(0),
                    };
                    let color = match next(0) {
                        5 => Some(AnsiColor::Indexed(next(1).min(255) as u8)),
                        2 => {
                            // `38:2:cs:r:g:b` : l'espace de couleurs (souvent vide) est sauté.
                            let skip = usize::from(sub.len() >= 5);
                            let channel = |v: u16| v.min(255) as u8;
                            let (r, g, b) = (next(1 + skip), next(2 + skip), next(3 + skip));
                            Some(AnsiColor::Rgb(channel(r), channel(g), channel(b)))
                        }
                        _ => None,
                    };
                    if code == 38 {
                        self.fg = color;
                    } else {
                        self.bg = color;
                    }
                }
                _ => {}
            }
        }
    }
}

/// Plage colorée `[start, end)`, en octets du texte sans séquences.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AnsiSpan {
    pub start: u32,
    pub end: u32,
    #[serde(flatten)]
    pub style: AnsiStyle,
}

/// Texte sans ses séquences d'échappement (sans copie s'il n'en a pas).
pub fn strip(text: &str) -> Cow<'_, str> {
    if !text.contains(ESC) {
        return Cow::Borrowed(text);
    }
    Cow::Owned(parse(text).0)
}

/// Texte sans ses séquences d'échappement, et ses plages stylées (les plages sans style
/// ne sont pas rendues ; deux plages voisines de même style sont réunies).
pub fn parse(text: &str) -> (String, Vec<AnsiSpan>) {
    if !text.contains(ESC) {
        return (text.to_owned(), Vec::new());
    }
    let mut out = String::with_capacity(text.len());
    let mut spans: Vec<AnsiSpan> = Vec::new();
    let mut style = AnsiStyle::default();
    let mut rest = text;
    while let Some(at) = rest.find(ESC) {
        push_text(&mut out, &mut spans, style, &rest[..at]);
        let after = &rest[at + 1..];
        rest = match after.chars().next() {
            // CSI : paramètres puis un octet final entre `@` et `~`.
            Some('[') => {
                let body = &after[1..];
                match body.find(|c: char| ('@'..='~').contains(&c)) {
                    Some(end) => {
                        if body[end..].starts_with('m') {
                            style.apply(&body[..end]);
                        }
                        &body[end + 1..]
                    }
                    None => "",
                }
            }
            // OSC (titre, lien) : jusqu'à BEL ou `ESC \`.
            Some(']') => {
                let body = &after[1..];
                match (body.find('\u{7}'), body.find("\u{1b}\\")) {
                    (Some(bel), Some(st)) if st < bel => &body[st + 2..],
                    (Some(bel), _) => &body[bel + 1..],
                    (None, Some(st)) => &body[st + 2..],
                    (None, None) => "",
                }
            }
            Some(c) => &after[c.len_utf8()..],
            None => "",
        };
    }
    push_text(&mut out, &mut spans, style, rest);
    (out, spans)
}

fn push_text(out: &mut String, spans: &mut Vec<AnsiSpan>, style: AnsiStyle, text: &str) {
    if text.is_empty() {
        return;
    }
    let start = out.len() as u32;
    out.push_str(text);
    let end = out.len() as u32;
    if style.is_plain() {
        return;
    }
    match spans.last_mut() {
        Some(last) if last.end == start && last.style == style => last.end = end,
        _ => spans.push(AnsiSpan { start, end, style }),
    }
}

/// Plages en unités UTF-16 (indices des chaînes JavaScript) d'un texte sans séquences.
pub fn utf16_spans(text: &str, spans: &[AnsiSpan]) -> Vec<AnsiSpan> {
    let mut byte = 0usize;
    let mut unit = 0u32;
    let mut convert = |offset: u32| {
        let offset = (offset as usize).min(text.len());
        if offset >= byte {
            unit += text[byte..offset].encode_utf16().count() as u32;
        } else {
            unit -= text[offset..byte].encode_utf16().count() as u32;
        }
        byte = offset;
        unit
    };
    spans
        .iter()
        .map(|span| AnsiSpan {
            start: convert(span.start),
            end: convert(span.end),
            style: span.style,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn style(fg: Option<AnsiColor>, bold: bool) -> AnsiStyle {
        AnsiStyle {
            fg,
            bold,
            ..Default::default()
        }
    }

    #[test]
    fn strips_sequences_and_keeps_colours() {
        let (text, spans) = parse("\u{1b}[1;31merror\u{1b}[0m TS2322: \u{1b}[96msrc/a.ts\u{1b}[39m fin");
        assert_eq!(text, "error TS2322: src/a.ts fin");
        assert_eq!(
            spans,
            [
                AnsiSpan {
                    start: 0,
                    end: 5,
                    style: style(Some(AnsiColor::Indexed(1)), true)
                },
                AnsiSpan {
                    start: 14,
                    end: 22,
                    style: style(Some(AnsiColor::Indexed(14)), false)
                },
            ]
        );
        assert!(matches!(strip("sans couleur"), Cow::Borrowed("sans couleur")));
        assert_eq!(strip("\u{1b}[2K\u{1b}[1Gprêt"), "prêt");
    }

    #[test]
    fn reads_256_and_true_colours_and_styles() {
        let (text, spans) = parse("\u{1b}[38;5;208;48;2;10;20;30;3;4mx\u{1b}[23;24my\u{1b}[38:2::1:2:3mz");
        assert_eq!(text, "xyz");
        assert_eq!(spans[0].style.fg, Some(AnsiColor::Indexed(208)));
        assert_eq!(spans[0].style.bg, Some(AnsiColor::Rgb(10, 20, 30)));
        assert!(spans[0].style.italic && spans[0].style.underline);
        assert!(!spans[1].style.italic && !spans[1].style.underline);
        // `38:2::r:g:b` : forme à deux-points, espace de couleurs vide.
        assert_eq!(spans[2].style.fg, Some(AnsiColor::Rgb(1, 2, 3)));
        assert!(!spans[2].style.italic);
        assert_eq!(
            serde_json::to_string(&spans[0]).unwrap(),
            r##"{"start":0,"end":1,"fg":208,"bg":"#0a141e","italic":true,"underline":true}"##
        );
    }

    #[test]
    fn skips_osc_links_and_merges_neighbours() {
        let (text, spans) = parse("\u{1b}]8;;https://x\u{7}lien\u{1b}]8;;\u{1b}\\ \u{1b}[32ma\u{1b}[32mb\u{1b}[m");
        assert_eq!(text, "lien ab");
        assert_eq!(spans.len(), 1);
        assert_eq!((spans[0].start, spans[0].end), (5, 7));
    }

    #[test]
    fn converts_offsets_to_utf16() {
        let (text, spans) = parse("é🚀\u{1b}[31mrouge\u{1b}[0m");
        let utf16 = utf16_spans(&text, &spans);
        assert_eq!((utf16[0].start, utf16[0].end), (3, 8));
    }
}
