//! Sévérité commune des résultats d'analyse (SARIF, SonarQube, alertes de GitHub), de la moins
//! grave à la plus grave, pour trier, filtrer et décider d'un seuil.

use serde::{Deserialize, Serialize};

/// De `note` (informative) à `critical`. `Ord` suit la gravité.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    #[default]
    Note,
    Low,
    Medium,
    High,
    Critical,
}

impl Severity {
    /// Toutes les sévérités, de la moins grave à la plus grave.
    pub const ALL: [Severity; 5] = [Self::Note, Self::Low, Self::Medium, Self::High, Self::Critical];

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Note => "note",
            Self::Low => "low",
            Self::Medium => "medium",
            Self::High => "high",
            Self::Critical => "critical",
        }
    }

    /// Rang de 0 (`note`) à 4 (`critical`).
    pub fn rank(self) -> u8 {
        self as u8
    }

    /// Sévérité écrite par GitHub ou dans un SARIF : `critical`, `high` / `error`, `medium` /
    /// `moderate` / `warning`, `low` ; tout le reste (`note`, `none`, inconnu) : `note`. Même
    /// lecture que l'action GHAS de Makeneko.
    pub fn parse(text: &str) -> Self {
        match text.trim().to_ascii_lowercase().as_str() {
            "critical" => Self::Critical,
            "high" | "error" => Self::High,
            "medium" | "moderate" | "warning" => Self::Medium,
            "low" => Self::Low,
            _ => Self::Note,
        }
    }

    /// Score `security-severity` (CVSS, 0 à 10) selon les seuils de GitHub : 9,0 et plus
    /// `critical`, 7,0 `high`, 4,0 `medium`, au-dessus de 0 `low`.
    pub fn from_score(score: f64) -> Self {
        match score {
            s if s >= 9.0 => Self::Critical,
            s if s >= 7.0 => Self::High,
            s if s >= 4.0 => Self::Medium,
            s if s > 0.0 => Self::Low,
            _ => Self::Note,
        }
    }

    /// Sévérité de SonarQube : ancienne (`BLOCKER`, `CRITICAL`, `MAJOR`, `MINOR`, `INFO`) ou
    /// d'impact (`BLOCKER`, `HIGH`, `MEDIUM`, `LOW`, `INFO`), et probabilité d'un hotspot
    /// (`HIGH`, `MEDIUM`, `LOW`). Attention : `CRITICAL` de SonarQube est le deuxième niveau.
    pub fn from_sonar(text: &str) -> Self {
        match text.trim().to_ascii_uppercase().as_str() {
            "BLOCKER" => Self::Critical,
            "CRITICAL" | "HIGH" => Self::High,
            "MAJOR" | "MEDIUM" => Self::Medium,
            "MINOR" | "LOW" => Self::Low,
            _ => Self::Note,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lectures() {
        assert_eq!(Severity::parse("Error"), Severity::High);
        assert_eq!(Severity::parse("moderate"), Severity::Medium);
        assert_eq!(Severity::parse("none"), Severity::Note);
        assert_eq!(Severity::from_score(9.8), Severity::Critical);
        assert_eq!(Severity::from_score(7.5), Severity::High);
        assert_eq!(Severity::from_score(6.1), Severity::Medium);
        assert_eq!(Severity::from_score(0.5), Severity::Low);
        assert_eq!(Severity::from_score(0.0), Severity::Note);
        assert_eq!(Severity::from_sonar("BLOCKER"), Severity::Critical);
        assert_eq!(Severity::from_sonar("CRITICAL"), Severity::High);
        assert_eq!(Severity::from_sonar("info"), Severity::Note);
        assert!(Severity::Critical > Severity::High);
        assert_eq!(Severity::High.rank(), 3);
        assert_eq!(serde_json::to_value(Severity::Medium).unwrap(), "medium");
    }
}
