//! Reconnaissance des adresses de pages Confluence.

use bestiaire_net::reqwest::Url;

/// Page désignée par une adresse : par son identifiant, ou par son espace et son titre
/// (anciennes adresses `/display/ESPACE/Titre` de l'auto-hébergé).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PageRef {
    Id(String),
    Title { space: String, title: String },
}

fn numeric(segment: &str) -> Option<String> {
    (!segment.is_empty() && segment.chars().all(|c| c.is_ascii_digit())).then(|| segment.to_owned())
}

/// Identifiant de page seul (`123456`), tel que l'enregistrent les blocs.
pub fn parse_page_id(input: &str) -> Option<String> {
    numeric(input.trim())
}

/// Page désignée par une adresse Confluence :
/// - `…/spaces/ESPACE/pages/123456/Titre` (Cloud et Data Center récents), `…/pages/edit-v2/123456` ;
/// - `…/spaces/ESPACE/blog/2026/10/30/123456/Titre` (billets) ;
/// - `…/pages/viewpage.action?pageId=123456` (auto-hébergé) ;
/// - `…/display/ESPACE/Titre+de+la+page`.
pub fn page_from_url(url: &Url) -> Option<PageRef> {
    if let Some((_, id)) = url.query_pairs().find(|(name, _)| name == "pageId") {
        return numeric(&id).map(PageRef::Id);
    }
    let segments: Vec<String> = url
        .path_segments()?
        .map(|s| percent_decode(s).replace('+', " "))
        .collect();
    let position = |name: &str| segments.iter().position(|s| s == name);
    if let Some(i) = position("pages") {
        return segments[i + 1..]
            .iter()
            .take(2)
            .find_map(|s| numeric(s))
            .map(PageRef::Id);
    }
    if let Some(i) = position("blog") {
        // Année, mois, jour, puis l'identifiant.
        return segments.get(i + 4).and_then(|s| numeric(s)).map(PageRef::Id);
    }
    if let Some(i) = position("display") {
        let space = segments.get(i + 1)?.clone();
        let title = segments.get(i + 2).filter(|t| !t.is_empty())?.clone();
        return Some(PageRef::Title { space, title });
    }
    None
}

/// Décodage `%XX` des segments d'adresse (UTF-8), sans dépendance de plus.
fn percent_decode(segment: &str) -> String {
    let bytes = segment.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = bytes.get(i + 1..i + 3).and_then(|h| std::str::from_utf8(h).ok());
        if let (b'%', Some(Ok(byte))) = (bytes[i], hex.map(|h| u8::from_str_radix(h, 16))) {
            out.push(byte);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(u: &str) -> Option<PageRef> {
        page_from_url(&Url::parse(u).unwrap())
    }

    #[test]
    fn page_urls() {
        let id = |s: &str| Some(PageRef::Id(s.into()));
        assert_eq!(
            page("https://acme.atlassian.net/wiki/spaces/DOC/pages/123456/Guide+de+d%C3%A9marrage"),
            id("123456")
        );
        assert_eq!(
            page("https://acme.atlassian.net/wiki/spaces/DOC/pages/edit-v2/987"),
            id("987")
        );
        assert_eq!(
            page("https://acme.atlassian.net/wiki/spaces/DOC/blog/2026/10/30/555/Nouveaut%C3%A9s"),
            id("555")
        );
        assert_eq!(
            page("https://intranet.fr/confluence/pages/viewpage.action?pageId=42"),
            id("42")
        );
        assert_eq!(
            page("https://intranet.fr/display/OPS/Proc%C3%A9dure+d%27astreinte"),
            Some(PageRef::Title {
                space: "OPS".into(),
                title: "Procédure d'astreinte".into()
            })
        );
        assert_eq!(page("https://acme.atlassian.net/wiki/spaces/DOC/overview"), None);
        assert_eq!(page("https://acme.atlassian.net/wiki/x/AbCd"), None);
        assert_eq!(parse_page_id(" 123 "), Some("123".into()));
        assert_eq!(parse_page_id("12a"), None);
    }
}
