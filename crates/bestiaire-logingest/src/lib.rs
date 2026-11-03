//! Réception des logs de la suite Bestiaire, reprise de Loginu (6e6cf01) : ce qui amène les
//! octets jusqu'au décodeur de `bestiaire-logparse`, et le registre des flux reçus.
//!
//! - [`source`] : [`Source`], un fichier ou un flux lu de façon incrémentale (fin de fichier
//!   suivie, troncature et rotation relues depuis le début, profils CPU et HAR relus en
//!   entier), avancement et annulation par [`ReadProgress`] ; [`detect_format`] ;
//! - [`folder`] : fichiers d'un dossier selon un motif (`*.log;*.txt`), les plus récents ;
//! - [`stream`] : flux reçus, tampons bornés en mémoire, lus comme des fichiers
//!   (`stream://nom`) ;
//! - [`listen`] (fonction `listen`, active par défaut) : écoute HTTP (`POST /ingest`,
//!   `/api/events/raw` compatible Seq), UDP (log4j XML de log4net et NLog), syslog en UDP et
//!   TCP (RFC 5424 et 3164) et OpenTelemetry (OTLP/HTTP, protobuf ou JSON, logs et traces).
//!   Rien n'écoute par défaut ; [`listen::IngestPorts`] n'ouvre que la boucle locale sauf
//!   demande ; envois et flux bornés.
//!
//! Pourquoi une crate à part plutôt que des modules de `bestiaire-logparse` : celle-ci reste
//! sans état global, sans fichier suivi et sans dépendance réseau (Gitsune et Makeneko n'en
//! veulent que le décodeur), alors que la réception tient un registre global des flux, suit
//! des fichiers et tire axum et tokio. Le moteur d'une application peut en prendre la lecture
//! seule (`default-features = false`) et laisser l'écoute à sa couche Tauri ou à son serveur.
//!
//! Corriger ici, puis monter le sous-module dans chaque application (docs/KIT.md).

pub mod folder;
#[cfg(feature = "listen")]
pub mod listen;
pub mod source;
pub mod stream;

pub use folder::{MAX_FILES_PER_FOLDER, NamePattern};
pub use source::{NoProgress, ReadProgress, Source, SourceChange, detect_format};
pub use stream::{STREAM_SCHEME, StreamInfo};
