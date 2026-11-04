//! Une source : un fichier (ou un flux reçu par le réseau, voir [`crate::stream`]) lu de façon
//! incrémentale et découpé en évènements par un [`LineDecoder`]. Repris de Loginu
//! (`crates/loginu-core/src/source.rs`, 6e6cf01) ; différences : l'avancement et l'annulation
//! passent par [`ReadProgress`] (la barre de progression de Loginu), et
//! [`detect_format`] (début d'un fichier ou d'un flux) vient de `loginu-core/src/detect.rs`.

use std::fmt;
use std::fs::File;
use std::io::{self, Read, Seek, SeekFrom};
use std::marker::PhantomData;
use std::path::{Path, PathBuf};

use bestiaire_logparse::{Column, FormatKind, ParserConfig, Result, detect_format_bytes};
pub use bestiaire_logparse::{Entry, LineDecoder};

use crate::stream;

/// Taille maximale lue d'un coup, pour limiter le pic mémoire sur les gros fichiers.
const READ_CHUNK: u64 = 8 * 1024 * 1024;
/// Taille lue au début d'un fichier ou d'un flux pour en détecter le format (celle de
/// `detect_format_bytes`).
const SAMPLE_BYTES: u64 = 64 * 1024;

/// Avancement d'une lecture longue et son annulation, pour l'interface d'une application.
/// Des fonctions sans `self` : une application les branche sur son propre état (Loginu : sa
/// barre de progression, annulable fil par fil), sans rien stocker dans la source.
pub trait ReadProgress {
    /// Lecture à abandonner entre deux blocs (ouverture annulée par l'utilisateur).
    fn cancelled() -> bool {
        false
    }

    /// Octets lus et décodés de la source `name`.
    fn advance(_bytes: u64, _name: &str) {}
}

/// Sans barre de progression ni annulation.
#[derive(Debug, Clone, Copy, Default)]
pub struct NoProgress;

impl ReadProgress for NoProgress {}

/// Ce qui a changé lors d'une lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SourceChange {
    /// Les évènements `first_changed..` sont nouveaux ou modifiés.
    pub first_changed: usize,
    /// Nombre d'évènements avant la lecture.
    pub old_len: usize,
    /// Le fichier a été tronqué ou remplacé : tout a été relu.
    pub reset: bool,
    pub columns_changed: bool,
}

pub struct Source<P: ReadProgress = NoProgress> {
    path: PathBuf,
    name: String,
    decoder: LineDecoder,
    offset: u64,
    size: u64,
    /// Flux réseau : génération du tampon lu (voir `stream::read`).
    stream_generation: u64,
    progress: PhantomData<fn() -> P>,
}

impl<P: ReadProgress> fmt::Debug for Source<P> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Source")
            .field("path", &self.path)
            .field("name", &self.name)
            .field("decoder", &self.decoder)
            .field("offset", &self.offset)
            .field("size", &self.size)
            .field("stream_generation", &self.stream_generation)
            .finish()
    }
}

impl<P: ReadProgress> Source<P> {
    /// Prépare la source (sans lire le fichier : voir [`Source::poll`]).
    pub fn new(path: impl Into<PathBuf>, config: &ParserConfig) -> Result<Self> {
        let path = path.into();
        let decoder = LineDecoder::new(config)?;
        let name = path
            .file_name()
            .map_or_else(|| path.display().to_string(), |n| n.to_string_lossy().into());
        Ok(Self {
            path,
            name,
            decoder,
            offset: 0,
            size: 0,
            stream_generation: 0,
            progress: PhantomData,
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn config(&self) -> &ParserConfig {
        self.decoder.config()
    }

    pub fn columns(&self) -> &[Column] {
        self.decoder.columns()
    }

    pub fn column_index(&self, name: &str) -> Option<usize> {
        self.decoder.column_index(name)
    }

    pub fn entries(&self) -> &[Entry] {
        self.decoder.entries()
    }

    /// Décodeur de la source (colonnes, évènements), pour une vue qui garde ses propres index.
    pub fn decoder(&self) -> &LineDecoder {
        &self.decoder
    }

    pub fn line_count(&self) -> u32 {
        self.decoder.line_count()
    }

    pub fn size(&self) -> u64 {
        self.size
    }

    /// Lit ce qui a été ajouté au fichier (ou au flux) depuis le dernier appel.
    pub fn poll(&mut self) -> io::Result<Option<SourceChange>> {
        if let Some(name) = self.path.to_str().and_then(stream::stream_name) {
            let name = name.to_owned();
            return self.poll_stream(&name);
        }
        if matches!(self.config().format, FormatKind::CpuProfile | FormatKind::Har) {
            return self.poll_profile();
        }
        let mut file = File::open(&self.path)?;
        let len = file.metadata()?.len();
        let mut reset = false;
        if len < self.offset {
            // Fichier tronqué ou remplacé (rotation) : on repart de zéro.
            self.clear()?;
            reset = true;
        }
        self.size = len;
        let old_len = self.entries().len();
        let columns_before = self.columns().len();
        if len == self.offset {
            return Ok(reset.then_some(SourceChange {
                first_changed: 0,
                old_len: 0,
                reset,
                columns_changed: true,
            }));
        }

        let mut first_changed = old_len.min(self.decoder.retract_provisional());

        file.seek(SeekFrom::Start(self.offset))?;
        let mut buffer = Vec::new();
        while self.offset < len {
            // Ouverture annulée par l'utilisateur : la source, incomplète, est abandonnée.
            if P::cancelled() {
                return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
            }
            let want = (len - self.offset).min(READ_CHUNK);
            buffer.clear();
            let read = (&mut file).take(want).read_to_end(&mut buffer)?;
            if read == 0 {
                break;
            }
            self.offset += read as u64;
            first_changed = first_changed.min(self.decoder.feed(&buffer));
            P::advance(read as u64, &self.name);
        }
        first_changed = first_changed.min(self.decoder.show_pending());

        let changed = first_changed < self.entries().len() || self.entries().len() != old_len;
        Ok((changed || reset).then_some(SourceChange {
            first_changed: if reset { 0 } else { first_changed },
            old_len: if reset { 0 } else { old_len },
            reset,
            columns_changed: reset || self.columns().len() != columns_before,
        }))
    }

    /// Profil CPU : un document JSON, relu en entier quand il change, puis converti en
    /// lignes JSON (une par pile et fenêtre de temps) lues comme un fichier JSON.
    fn poll_profile(&mut self) -> io::Result<Option<SourceChange>> {
        let mut file = File::open(&self.path)?;
        let len = file.metadata()?.len();
        if len == self.size && self.offset > 0 {
            return Ok(None);
        }
        let had = self.offset > 0;
        self.clear()?;
        let mut data = Vec::with_capacity(len as usize);
        let mut buffer = Vec::new();
        loop {
            if P::cancelled() {
                return Err(io::Error::new(io::ErrorKind::Interrupted, "cancelled"));
            }
            buffer.clear();
            let read = (&mut file).take(READ_CHUNK).read_to_end(&mut buffer)?;
            if read == 0 {
                break;
            }
            data.extend_from_slice(&buffer);
            P::advance(read as u64, &self.name);
        }
        let lines = if self.config().format == FormatKind::Har {
            bestiaire_logparse::har::convert(&data)
        } else {
            bestiaire_logparse::cpu_profile::convert(&data)
        }
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        self.size = len;
        self.offset = len.max(1);
        self.decoder.push_text_lines(lines);
        Ok(Some(SourceChange {
            first_changed: 0,
            old_len: 0,
            reset: had,
            columns_changed: true,
        }))
    }

    /// Lit ce qui a été ajouté à un flux réseau ; repart de zéro si son début a été oublié.
    fn poll_stream(&mut self, name: &str) -> io::Result<Option<SourceChange>> {
        let read = stream::read(name, self.stream_generation, self.offset as usize)
            .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "stream not found"))?;
        let mut reset = false;
        if read.generation != self.stream_generation {
            self.clear()?;
            self.stream_generation = read.generation;
            reset = true;
        }
        self.size = read.len as u64;
        let old_len = self.entries().len();
        let columns_before = self.columns().len();
        if read.data.is_empty() {
            return Ok(reset.then_some(SourceChange {
                first_changed: 0,
                old_len: 0,
                reset,
                columns_changed: true,
            }));
        }
        let mut first_changed = old_len.min(self.decoder.retract_provisional());
        self.offset += read.data.len() as u64;
        first_changed = first_changed.min(self.decoder.feed(&read.data));
        first_changed = first_changed.min(self.decoder.show_pending());
        Ok(Some(SourceChange {
            first_changed: if reset { 0 } else { first_changed },
            old_len: if reset { 0 } else { old_len },
            reset,
            columns_changed: reset || self.columns().len() != columns_before,
        }))
    }

    /// Change de format et relit le fichier.
    pub fn set_parser(&mut self, config: &ParserConfig) -> Result<()> {
        *self = Self::new(self.path.clone(), config)?;
        Ok(())
    }

    fn clear(&mut self) -> io::Result<()> {
        let fresh =
            Self::new(self.path.clone(), self.config()).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
        *self = fresh;
        Ok(())
    }
}

/// Index du profil le plus adapté au fichier, ou `None` si aucun ne convient (l'appelant
/// utilise alors un profil « texte brut »). Lit le début du fichier, ou du flux reçu
/// (`stream://nom`), puis `detect_format_bytes`.
pub fn detect_format(path: &Path, candidates: &[ParserConfig]) -> io::Result<Option<usize>> {
    let mut bytes = Vec::new();
    match path.to_str().and_then(stream::stream_name) {
        Some(name) => {
            let read = stream::read(name, u64::MAX, 0)
                .ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "stream not found"))?;
            bytes = read.data;
            bytes.truncate(SAMPLE_BYTES as usize);
        }
        None => {
            File::open(path)?.take(SAMPLE_BYTES).read_to_end(&mut bytes)?;
        }
    }
    Ok(detect_format_bytes(&bytes, candidates))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use std::io::Write;

    fn regex_config(multiline: bool) -> ParserConfig {
        ParserConfig {
            pattern: r"^(?<timestamp>\S+ \S+) (?<level>INFO|WARN|ERROR) (?<message>.*)$".into(),
            multiline,
            ..Default::default()
        }
    }

    fn append(path: &Path, text: &str) {
        let mut f = std::fs::OpenOptions::new().append(true).open(path).unwrap();
        f.write_all(text.as_bytes()).unwrap();
    }

    fn message(source: &Source, entry: usize) -> String {
        source.entries()[entry]
            .field(source.column_index("message").unwrap())
            .to_owned()
    }

    #[test]
    fn tails_a_file_and_reads_it_again_after_a_truncation() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        std::fs::write(&path, "2024-01-01 10:00:00 INFO un\n2024-01-01 10:00:01 WARN de").unwrap();
        let mut source: Source = Source::new(&path, &regex_config(true)).unwrap();
        let change = source.poll().unwrap().unwrap();
        assert_eq!((change.first_changed, change.old_len, change.reset), (0, 0, false));
        // La dernière ligne, incomplète, est provisoire puis complétée.
        assert_eq!(message(&source, 1), "de");
        assert_eq!(source.poll().unwrap(), None);
        append(&path, "ux\n2024-01-01 10:00:02 ERROR trois\n");
        let change = source.poll().unwrap().unwrap();
        assert_eq!((change.first_changed, change.old_len), (1, 2));
        assert_eq!(message(&source, 1), "deux");
        assert_eq!(source.entries().len(), 3);

        std::fs::write(&path, "2024-01-01 11:00:00 INFO autre\n").unwrap();
        assert!(source.poll().unwrap().unwrap().reset);
        assert_eq!(source.entries().len(), 1);
        assert_eq!(message(&source, 0), "autre");
    }

    #[test]
    fn reads_a_stream_and_starts_again_when_its_start_is_forgotten() {
        let name = "test-source-flux";
        stream::append(name, FormatKind::Json, "http", "127.0.0.1", b"{\"@m\":\"un\"}\n", 1);
        let config = ParserConfig {
            format: FormatKind::Json,
            ..Default::default()
        };
        let path = format!("{}{name}", stream::STREAM_SCHEME);
        let mut source: Source = Source::new(&path, &config).unwrap();
        source.poll().unwrap();
        assert_eq!(source.entries().len(), 1);
        stream::append(name, FormatKind::Json, "http", "127.0.0.1", b"{\"@m\":\"deux\"}\n", 1);
        let change = source.poll().unwrap().unwrap();
        assert_eq!((change.first_changed, change.reset), (1, false));
        assert_eq!(source.decoder().entries().len(), 2);
        assert_eq!(detect_format(Path::new(&path), &[config]).unwrap(), Some(0));
        assert!(stream::remove(name));
        assert!(source.poll().is_err());
    }

    thread_local! {
        static READ: Cell<u64> = const { Cell::new(0) };
        static CANCEL: Cell<bool> = const { Cell::new(false) };
    }

    struct Counted;

    impl ReadProgress for Counted {
        fn cancelled() -> bool {
            CANCEL.with(Cell::get)
        }

        fn advance(bytes: u64, _name: &str) {
            READ.with(|r| r.set(r.get() + bytes));
        }
    }

    #[test]
    fn reports_progress_and_stops_when_cancelled() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("app.log");
        let text = "2024-01-01 10:00:00 INFO un\n";
        std::fs::write(&path, text).unwrap();
        let mut source: Source<Counted> = Source::new(&path, &regex_config(false)).unwrap();
        source.poll().unwrap();
        assert_eq!(READ.with(Cell::get), text.len() as u64);
        append(&path, text);
        CANCEL.with(|c| c.set(true));
        let error = source.poll().unwrap_err();
        assert_eq!(error.kind(), io::ErrorKind::Interrupted);
    }
}
