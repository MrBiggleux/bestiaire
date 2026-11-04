//! Moteur d'analyse des logs de la suite Bestiaire, repris de Loginu (`crates/loginu-core`,
//! 0239938) : des octets lus aux évènements découpés en colonnes, quel que soit le format.
//! Sans fichier suivi, sans état global et sans texte traduit : Loginu y ajoute ses vues
//! (fusion, filtres, statistiques) ; Baku s'en sert pour ses panneaux de sortie.
//!
//! - [`LineDecoder`] : octets → [`Entry`] (`push` / `flush` pour une sortie de processus,
//!   `feed` / `entries` pour un fichier suivi), encodages (UTF-8, Windows-1252, UTF-16 par
//!   BOM), séquences ANSI retirées avec leurs couleurs gardées ([`ansi`]) ;
//! - formats : regex ligne à ligne (multi-lignes, colonnes personnalisées, groupes `nom__2`),
//!   log4j XML, W3C, JSON (CLEF, pino, GELF, Docker…), syslog RFC 5424, logfmt, CRI, export du
//!   journal systemd, profils CPU et HAR ([`ParserConfig`], [`FormatKind`]) ;
//! - [`level`] : niveaux harmonisés (TRACE à FATAL), [`time`] : horodatages ;
//! - [`detect_format_bytes`] : choix du profil d'un début de données ;
//! - [`profiles`] : profils intégrés (journaux) et des outils de build (`dotnet build`,
//!   `tsc`, npm / Angular CLI), copiés pour les interfaces dans `@bestiaire/log-render` ;
//! - [`query`] : recherche et filtres évalués évènement par évènement ;
//! - [`flame`] : graphe de flammes et arbre d'appels (spans cumulés par chemin d'appel, piles
//!   échantillonnées), statistiques par endpoint ;
//! - [`Error`] : erreurs codées `{ code, subject?, detail? }`.
//!
//! Corriger ici, puis monter le sous-module dans chaque application (docs/KIT.md).
//!
//! ```
//! use bestiaire_logparse::{LineDecoder, profiles::build_profiles};
//!
//! let tsc = build_profiles().into_iter().find(|p| p.id == "tsc").unwrap();
//! let mut decoder = LineDecoder::new(&tsc.parser).unwrap().with_ansi(true);
//! let mut entries = decoder.push(b"src/a.ts(3,7): error TS2322: Type 'string' is not assignable.\n");
//! entries.extend(decoder.flush());
//! let file = decoder.column_index("file").unwrap();
//! assert_eq!(entries[0].field(file), "src/a.ts");
//! ```

pub mod ansi;
pub mod cpu_profile;
pub mod decoder;
mod detect;
pub mod encoding;
pub mod error;
pub mod flame;
mod formats;
pub mod har;
pub mod level;
pub mod parser;
pub mod profiles;
pub mod query;
pub mod time;

pub use ansi::{AnsiColor, AnsiSpan, AnsiStyle};
pub use decoder::{Entry, LineDecoder};
pub use detect::{detect_format, detect_format_bytes};
pub use error::{Error, ErrorCode, Result};
pub use parser::{Column, ColumnKind, CustomColumn, FormatKind, ParserConfig, RAW_SOURCE, Span};
pub use profiles::{BuiltinProfile, RAW_PROFILE_ID, build_profiles, builtin_profiles};
pub use query::{
    ColumnFilter, CompiledQuery, FieldAccess, FilterOp, LINE_COLUMN, Query, Sort, TEXT_COLUMN, TIME_COLUMN,
};
