//! Réponse à une invite : un secret écrit dans le terminal quand le programme le demande
//! (`Enter password:` de SQL*Plus), au lieu de le passer sur la ligne de commande, visible de
//! tous dans le gestionnaire des tâches ou `ps`. Le secret n'est jamais renvoyé à
//! l'interface : seul l'événement [`crate::Event::Answered`] dit qu'il est parti.

use std::time::Duration;

use zeroize::Zeroizing;

/// Invite attendue et réponse à y écrire, une seule fois.
pub struct Prompt {
    /// Fin du texte affiché qui déclenche la réponse, casse ignorée (`password:`).
    pub(crate) pattern: Vec<u8>,
    /// Réponse, suivie d'un retour chariot ; effacée de la mémoire une fois écrite.
    pub(crate) answer: Zeroizing<Vec<u8>>,
    /// Au-delà, l'invite n'est plus attendue (le programme a échoué avant, ou n'en a pas).
    pub(crate) within: Duration,
}

impl Prompt {
    /// `pattern` : fin du texte de l'invite (espaces de fin ignorés, casse ignorée) ;
    /// `answer` : le secret, sans retour à la ligne. Attendue 30 s par défaut.
    pub fn new(pattern: &str, answer: impl Into<String>) -> Self {
        let answer = Zeroizing::new(answer.into().into_bytes());
        let mut line = Zeroizing::new(Vec::with_capacity(answer.len() + 1));
        line.extend_from_slice(&answer);
        line.push(b'\r');
        Self {
            pattern: pattern.trim_end().to_ascii_lowercase().into_bytes(),
            answer: line,
            within: Duration::from_secs(30),
        }
    }

    /// Délai d'attente de l'invite.
    pub fn within(mut self, within: Duration) -> Self {
        self.within = within;
        self
    }
}

impl std::fmt::Debug for Prompt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // Jamais le secret, même dans un journal de débogage.
        f.debug_struct("Prompt")
            .field("pattern", &String::from_utf8_lossy(&self.pattern))
            .field("within", &self.within)
            .finish_non_exhaustive()
    }
}

/// État du lecteur de séquences d'échappement.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Escape {
    None,
    /// Après ESC.
    Start,
    /// CSI (`ESC [`) : jusqu'à l'octet final (0x40 à 0x7E).
    Csi,
    /// OSC, DCS… (`ESC ]`, `ESC P`) : jusqu'à BEL ou `ESC \`.
    String,
    /// ESC lu dans une chaîne : `\` la termine.
    StringEsc,
}

/// Texte visible des derniers octets affichés (séquences d'échappement retirées), pour
/// reconnaître une invite à la fin d'une sortie.
#[derive(Debug)]
pub(crate) struct PromptWatch {
    pattern: Vec<u8>,
    tail: Vec<u8>,
    escape: Escape,
}

/// Octets de texte visible gardés : assez pour toute invite.
const TAIL: usize = 512;

impl PromptWatch {
    pub(crate) fn new(pattern: &[u8]) -> Self {
        Self {
            pattern: pattern.to_ascii_lowercase(),
            tail: Vec::with_capacity(TAIL),
            escape: Escape::None,
        }
    }

    /// Lit une sortie ; vrai si le texte affiché se termine par l'invite (le programme
    /// l'a écrite et attend : elle est en fin de sortie, jamais au milieu).
    pub(crate) fn feed(&mut self, bytes: &[u8]) -> bool {
        for &b in bytes {
            self.escape = match (self.escape, b) {
                (Escape::None, 0x1b) => Escape::Start,
                (Escape::None, b'\r' | b'\n') => {
                    self.push(b'\n');
                    Escape::None
                }
                (Escape::None, b) if b >= 0x20 => {
                    self.push(b.to_ascii_lowercase());
                    Escape::None
                }
                (Escape::None, _) => Escape::None,
                (Escape::Start, b'[') => Escape::Csi,
                (Escape::Start, b']' | b'P' | b'X' | b'^' | b'_') => Escape::String,
                (Escape::Start, _) => Escape::None,
                (Escape::Csi, 0x40..=0x7e) => Escape::None,
                (Escape::Csi, _) => Escape::Csi,
                (Escape::String, 0x07) => Escape::None,
                (Escape::String, 0x1b) => Escape::StringEsc,
                (Escape::String, _) => Escape::String,
                (Escape::StringEsc, b'\\') => Escape::None,
                (Escape::StringEsc, _) => Escape::String,
            };
        }
        let end = self
            .tail
            .iter()
            .rposition(|b| !b.is_ascii_whitespace())
            .map_or(0, |i| i + 1);
        !self.pattern.is_empty() && self.tail[..end].ends_with(&self.pattern)
    }

    fn push(&mut self, b: u8) {
        if self.tail.len() == TAIL {
            self.tail.drain(..TAIL / 2);
        }
        self.tail.push(b);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invite_en_fin_de_sortie() {
        let mut watch = PromptWatch::new(b"password:");
        assert!(!watch.feed(b"SQL*Plus: Release 23.0.0.0.0\r\n\r\n"));
        assert!(watch.feed(b"Enter password: "));
    }

    #[test]
    fn invite_en_plusieurs_morceaux_et_couleurs() {
        let mut watch = PromptWatch::new(b"Password:");
        assert!(!watch.feed(b"\x1b[1mEnter pass"));
        assert!(watch.feed(b"word\x1b[0m:\x1b]0;titre\x07 "));
    }

    #[test]
    fn invite_au_milieu_ignoree() {
        let mut watch = PromptWatch::new(b"password:");
        assert!(!watch.feed(b"Enter password: \r\nERROR: ORA-01017\r\n"));
    }

    #[test]
    fn la_fin_gardee_reste_bornee() {
        let mut watch = PromptWatch::new(b"password:");
        for _ in 0..100 {
            watch.feed(b"une longue ligne de sortie sans invite\r\n");
        }
        assert!(watch.tail.len() <= TAIL);
        assert!(watch.feed(b"Password: "));
    }

    #[test]
    fn le_secret_ne_s_affiche_pas() {
        let prompt = Prompt::new("Enter password: ", "s3cret");
        let text = format!("{prompt:?}");
        assert!(!text.contains("s3cret"));
        assert_eq!(prompt.pattern, b"enter password:");
        assert_eq!(&prompt.answer[..], b"s3cret\r");
    }
}
