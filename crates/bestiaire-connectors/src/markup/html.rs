//! Lecture tolérante du XHTML du format de stockage de Confluence : balises `ac:` et `ri:`,
//! sections CDATA (corps des macros de code), entités HTML (`&nbsp;`, `&eacute;`…, que le
//! XML strict refuse), balises mal fermées. Jamais d'erreur : ce qui ne se lit pas reste du
//! texte.

/// Nœud d'un document.
#[derive(Debug, Clone, PartialEq)]
pub(crate) enum Node {
    Element {
        /// Nom en minuscules (`p`, `ac:structured-macro`, `ri:page`).
        name: String,
        attrs: Vec<(String, String)>,
        children: Vec<Node>,
    },
    Text(String),
    /// Section CDATA : texte brut, blancs gardés.
    Raw(String),
}

impl Node {
    pub fn name(&self) -> &str {
        match self {
            Node::Element { name, .. } => name,
            _ => "",
        }
    }

    pub fn attr(&self, key: &str) -> Option<&str> {
        match self {
            Node::Element { attrs, .. } => attrs
                .iter()
                .find(|(k, _)| k.eq_ignore_ascii_case(key))
                .map(|(_, v)| v.as_str()),
            _ => None,
        }
    }

    pub fn children(&self) -> &[Node] {
        match self {
            Node::Element { children, .. } => children,
            _ => &[],
        }
    }

    /// Premier enfant de ce nom.
    pub fn child(&self, name: &str) -> Option<&Node> {
        self.children().iter().find(|c| c.name() == name)
    }

    /// Texte de tout le contenu, blancs gardés.
    pub fn text(&self) -> String {
        match self {
            Node::Text(text) | Node::Raw(text) => text.clone(),
            Node::Element { children, .. } => children.iter().map(Node::text).collect(),
        }
    }
}

/// Attributs d'un élément : (nom en minuscules, valeur décodée).
type Attrs = Vec<(String, String)>;
/// Élément ouvert pendant la lecture : nom, attributs, enfants déjà lus.
type Open = (String, Attrs, Vec<Node>);
/// Balise ouvrante lue : nom, attributs, `/>`, longueur.
type Tag = (String, Attrs, bool, usize);

const VOID: [&str; 12] = [
    "br", "hr", "img", "col", "input", "meta", "link", "wbr", "area", "base", "source", "embed",
];

/// Nœuds d'un fragment XHTML.
pub(crate) fn parse(source: &str) -> Vec<Node> {
    // Pile des éléments ouverts : (nom, attributs, enfants).
    let mut stack: Vec<Open> = vec![(String::new(), Vec::new(), Vec::new())];
    let push = |stack: &mut Vec<Open>, node: Node| {
        if let Some((_, _, children)) = stack.last_mut() {
            children.push(node);
        }
    };
    let close_top = |stack: &mut Vec<Open>| {
        if stack.len() > 1 {
            let (name, attrs, children) = stack.pop().expect("élément ouvert");
            if let Some((_, _, parent)) = stack.last_mut() {
                parent.push(Node::Element { name, attrs, children });
            }
        }
    };
    let mut rest = source;
    while !rest.is_empty() {
        let Some(lt) = rest.find('<') else {
            push(&mut stack, Node::Text(decode(rest)));
            break;
        };
        if lt > 0 {
            push(&mut stack, Node::Text(decode(&rest[..lt])));
        }
        rest = &rest[lt..];
        if let Some(after) = rest.strip_prefix("<!--") {
            rest = after.find("-->").map_or("", |end| &after[end + 3..]);
        } else if let Some(after) = rest.strip_prefix("<![CDATA[") {
            let end = after.find("]]>").unwrap_or(after.len());
            push(&mut stack, Node::Raw(after[..end].to_owned()));
            rest = after.get(end + 3..).unwrap_or("");
        } else if rest.starts_with("<!") || rest.starts_with("<?") {
            rest = rest.find('>').map_or("", |end| &rest[end + 1..]);
        } else if let Some(after) = rest.strip_prefix("</") {
            let end = after.find('>').unwrap_or(after.len());
            let name = after[..end].trim().to_ascii_lowercase();
            if let Some(depth) = stack.iter().rposition(|(open, _, _)| *open == name)
                && depth > 0
            {
                while stack.len() > depth {
                    close_top(&mut stack);
                }
            }
            rest = after.get(end + 1..).unwrap_or("");
        } else if rest[1..].starts_with(|c: char| c.is_ascii_alphabetic()) {
            let Some((name, attrs, self_closing, length)) = tag(rest) else {
                push(&mut stack, Node::Text("<".into()));
                rest = &rest[1..];
                continue;
            };
            rest = &rest[length..];
            if self_closing || VOID.contains(&name.as_str()) {
                push(
                    &mut stack,
                    Node::Element {
                        name,
                        attrs,
                        children: Vec::new(),
                    },
                );
            } else {
                stack.push((name, attrs, Vec::new()));
            }
        } else {
            push(&mut stack, Node::Text("<".into()));
            rest = &rest[1..];
        }
    }
    while stack.len() > 1 {
        close_top(&mut stack);
    }
    stack.pop().map(|(_, _, children)| children).unwrap_or_default()
}

/// Balise ouvrante au début de `text` : nom, attributs, `/>`, longueur lue.
fn tag(text: &str) -> Option<Tag> {
    let bytes = text.as_bytes();
    let mut i = 1;
    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' && bytes[i] != b'/' {
        i += 1;
    }
    let name = text[1..i].to_ascii_lowercase();
    let mut attrs = Vec::new();
    loop {
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        match bytes.get(i)? {
            b'>' => return Some((name, attrs, false, i + 1)),
            b'/' => {
                i += 1;
                if bytes.get(i) == Some(&b'>') {
                    return Some((name, attrs, true, i + 1));
                }
                continue;
            }
            _ => {}
        }
        let start = i;
        while i < bytes.len() && !bytes[i].is_ascii_whitespace() && !matches!(bytes[i], b'=' | b'>' | b'/') {
            i += 1;
        }
        let key = text[start..i].to_ascii_lowercase();
        while i < bytes.len() && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        let mut value = String::new();
        if bytes.get(i) == Some(&b'=') {
            i += 1;
            while i < bytes.len() && bytes[i].is_ascii_whitespace() {
                i += 1;
            }
            match bytes.get(i) {
                Some(&quote @ (b'"' | b'\'')) => {
                    let end = text[i + 1..].find(quote as char).map(|e| i + 1 + e)?;
                    value = decode(&text[i + 1..end]);
                    i = end + 1;
                }
                _ => {
                    let start = i;
                    while i < bytes.len() && !bytes[i].is_ascii_whitespace() && bytes[i] != b'>' {
                        i += 1;
                    }
                    value = decode(&text[start..i]);
                }
            }
        }
        if key.is_empty() {
            i += 1;
        } else {
            attrs.push((key, value));
        }
    }
}

/// Entités nommées les plus courantes du HTML, et toutes les entités numériques.
fn decode(text: &str) -> String {
    if !text.contains('&') {
        return text.to_owned();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(amp) = rest.find('&') {
        out.push_str(&rest[..amp]);
        rest = &rest[amp..];
        let entity = rest[1..]
            .find(';')
            .filter(|&end| end <= 10)
            .and_then(|end| entity(&rest[1..=end]).map(|c| (c, end + 2)));
        match entity {
            Some((c, length)) => {
                out.push(c);
                rest = &rest[length..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

fn entity(name: &str) -> Option<char> {
    if let Some(number) = name.strip_prefix('#') {
        let code = match number.strip_prefix(['x', 'X']) {
            Some(hex) => u32::from_str_radix(hex, 16).ok()?,
            None => number.parse().ok()?,
        };
        return char::from_u32(code);
    }
    Some(match name {
        "amp" => '&',
        "lt" => '<',
        "gt" => '>',
        "quot" => '"',
        "apos" => '\'',
        "nbsp" => '\u{a0}',
        "ndash" => '–',
        "mdash" => '—',
        "hellip" => '…',
        "laquo" => '«',
        "raquo" => '»',
        "lsquo" => '‘',
        "rsquo" => '’',
        "ldquo" => '“',
        "rdquo" => '”',
        "bull" => '•',
        "middot" => '·',
        "copy" => '©',
        "reg" => '®',
        "trade" => '™',
        "euro" => '€',
        "deg" => '°',
        "times" => '×',
        "rarr" => '→',
        "larr" => '←',
        "agrave" => 'à',
        "acirc" => 'â',
        "auml" => 'ä',
        "ccedil" => 'ç',
        "eacute" => 'é',
        "egrave" => 'è',
        "ecirc" => 'ê',
        "euml" => 'ë',
        "icirc" => 'î',
        "iuml" => 'ï',
        "ocirc" => 'ô',
        "ouml" => 'ö',
        "ugrave" => 'ù',
        "ucirc" => 'û',
        "uuml" => 'ü',
        "Eacute" => 'É',
        "Egrave" => 'È',
        "Agrave" => 'À',
        "Ccedil" => 'Ç',
        "szlig" => 'ß',
        "scaron" => 'š',
        "Scaron" => 'Š',
        "ccaron" => 'č',
        "Ccaron" => 'Č',
        "zcaron" => 'ž',
        "Zcaron" => 'Ž',
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lecture_tolerante() {
        let nodes = parse(
            "<p>Bonjour&nbsp;<strong>à <em>tous</strong> &amp; &#233;t&eacute; &inconnu; 3 < 4</p>\
             <ac:structured-macro ac:name=\"code\"><ac:plain-text-body><![CDATA[if (a < b) {}]]></ac:plain-text-body></ac:structured-macro>\
             <br><ri:page ri:content-title='Accueil' /><!-- note --></div>",
        );
        assert_eq!(nodes.len(), 4, "{nodes:?}");
        assert_eq!(nodes[0].text(), "Bonjour\u{a0}à tous & été &inconnu; 3 < 4");
        let strong = &nodes[0].children()[1];
        assert_eq!(strong.name(), "strong");
        assert_eq!(strong.children()[1].name(), "em");
        assert_eq!(nodes[1].attr("ac:name"), Some("code"));
        assert_eq!(nodes[1].child("ac:plain-text-body").unwrap().text(), "if (a < b) {}");
        assert_eq!(nodes[2].name(), "br");
        assert_eq!(nodes[3].attr("ri:content-title"), Some("Accueil"));
    }
}
