//! Analyses de code de la suite Bestiaire, sans Tauri et sans texte traduit :
//!
//! - [`sarif`] : modèle SARIF 2.1.0 et lecture tolérante (règles et leur aide, niveaux,
//!   `security-severity`, emplacements, `codeFlows` / `threadFlows`, empreintes, suppressions),
//!   vue à plat des résultats pour une interface ([`sarif::SarifReport`]) ;
//! - [`codeql`] : lignes de commande de la CLI CodeQL (`database create` et `analyze`,
//!   `resolve languages`, `version`), suites de requêtes, recherche de la CLI (`codeql` du
//!   `PATH`, `gh codeql`) ;
//! - [`sonar`] : arguments des scanners (`dotnet-sonarscanner`, `sonar-scanner`), fichiers de
//!   réglages (`sonar-project.properties`, `SonarQube.Analysis.xml`, `report-task.txt`) et
//!   client de l'API Web de SonarQube / SonarCloud par `bestiaire-net` ([`sonar::SonarClient`] :
//!   issues, hotspots, quality gate, tâche d'analyse, transitions, règles) ;
//! - [`Severity`] : sévérité commune (de `note` à `critical`) ;
//! - [`Error`] : erreurs codées `{ code, subject?, detail? }` ([`ErrorCode`]).
//!
//! Aucun outil n'est fourni ni téléchargé : l'application pilote la CLI CodeQL et les scanners
//! installés (et licenciés) par l'utilisateur ; le serveur SonarQube passe par son API Web.
//! Les alertes « code scanning » de GitHub et l'envoi SARIF sont dans `bestiaire-connectors`
//! (module `github`).
//!
//! Repris de Makeneko (`crates/makeneko-core/src/actions/quality.rs` : `sarif_alerts`,
//! `default_suite`, `sonar_arguments`, lignes de commande de l'action CodeQL). Nouveau : modèle
//! SARIF complet, recherche de la CLI, API Web de SonarQube. Corriger ici, puis monter le
//! sous-module dans chaque application (docs/KIT.md).

pub mod codeql;
mod error;
mod lenient;
pub mod sarif;
mod severity;
pub mod sonar;
#[cfg(test)]
mod testing;

pub use error::{Error, ErrorCode, Result};
pub use severity::Severity;
