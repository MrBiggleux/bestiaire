//! Petits outils communs aux lecteurs XML (Cobertura, OpenCover) sur quick-xml.

use std::borrow::Cow;

use quick_xml::XmlVersion;
use quick_xml::events::{BytesRef, BytesStart, BytesText};

use crate::{Error, Result};

/// Lecteur en flux d'un texte XML, sans BOM. Les espaces des textes restent : quick-xml
/// coupe un texte à chaque entité, [`Text::take`] retire ceux du texte entier.
pub fn reader(text: &str) -> quick_xml::Reader<&[u8]> {
    let text = text.trim_start_matches('\u{feff}');
    let mut reader = quick_xml::Reader::from_reader(text.as_bytes());
    reader.config_mut().trim_text(false);
    reader
}

/// Valeur de l'attribut `name` (sans préfixe d'espace de noms), entités résolues.
pub fn attribute<'a>(element: &'a BytesStart<'a>, name: &str) -> Option<Cow<'a, str>> {
    element
        .attributes()
        .flatten()
        .find(|a| a.key.local_name().as_ref() == name)
        .and_then(|a| a.normalized_value(XmlVersion::Implicit1_0).ok())
}

/// Attribut numérique entier ; une valeur décimale (`1.0`) est tronquée, une valeur négative
/// ou illisible donne `None`.
pub fn number(element: &BytesStart<'_>, name: &str) -> Option<u64> {
    let value = attribute(element, name)?;
    let value = value.trim();
    value
        .parse::<u64>()
        .ok()
        .or_else(|| value.parse::<f64>().ok().filter(|v| *v >= 0.0).map(|v| v as u64))
}

/// Nom local d'un élément (`p8:type` → `type`).
pub fn local_name(element: &BytesStart<'_>) -> Vec<u8> {
    element.local_name().as_ref().as_bytes().to_vec()
}

/// Texte d'un élément, entités comprises (quick-xml les donne à part).
#[derive(Default)]
pub struct Text(String);

impl Text {
    pub fn push(&mut self, text: &BytesText<'_>) {
        self.0.push_str(&text.xml10_content());
    }

    pub fn push_ref(&mut self, reference: &BytesRef<'_>) {
        let raw = format!("&{};", reference.xml10_content());
        match quick_xml::escape::unescape(&raw) {
            Ok(text) => self.0.push_str(&text),
            Err(_) => self.0.push_str(&raw),
        }
    }

    pub fn take(&mut self) -> String {
        std::mem::take(&mut self.0).trim().to_owned()
    }
}

/// Erreur de lecture XML, avec la position.
pub fn invalid(error: impl std::fmt::Display, position: u64) -> Error {
    Error::invalid(format!("{error} (octet {position})"))
}

/// Échappe un texte pour un attribut ou un contenu XML.
pub fn escape(text: &str) -> Cow<'_, str> {
    quick_xml::escape::escape(text)
}

pub type Reader<'a> = quick_xml::Reader<&'a [u8]>;

/// Lit l'évènement suivant, ou l'erreur avec sa position.
pub fn next<'a>(reader: &mut Reader<'a>) -> Result<quick_xml::events::Event<'a>> {
    reader.read_event().map_err(|e| invalid(e, reader.error_position()))
}
