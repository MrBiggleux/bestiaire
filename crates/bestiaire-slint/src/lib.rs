//! Kit Slint de la suite Bestiaire (docs/KIT.md, section « Slint kit ») : composants,
//! jetons de thème et icônes en `.slint`, repris de Vigil, plus les aides Rust qui vont
//! avec (tracés des graphiques).
//!
//! Une application déclare la bibliothèque dans son `build.rs` :
//!
//! ```ignore
//! let config = slint_build::CompilerConfiguration::new()
//!     .with_library_paths(bestiaire_slint::library_paths());
//! slint_build::compile_with_config("ui/app.slint", config).unwrap();
//! ```
//!
//! puis importe `import { Card, Button, Theme } from "@bestiaire/kit.slint";`.
//! Les fichiers `.slint` sont compilés par l'application : ce crate ne dépend pas de Slint.
//!
//! Aucun texte visible dans le kit : les libellés arrivent par les propriétés, traduits
//! par l'application.

use std::collections::HashMap;
use std::path::PathBuf;

pub mod chart;

/// Nom de la bibliothèque Slint : les imports s'écrivent `"@bestiaire/kit.slint"`.
pub const LIBRARY: &str = "bestiaire";

/// Dossier `ui/` du kit (point d'entrée `kit.slint`), à déclarer comme bibliothèque.
pub fn library_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("ui")
}

/// La table attendue par `slint_build::CompilerConfiguration::with_library_paths`.
pub fn library_paths() -> HashMap<String, PathBuf> {
    HashMap::from([(LIBRARY.to_string(), library_path())])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn le_point_d_entree_existe() {
        assert!(library_path().join("kit.slint").is_file());
        assert!(library_paths().contains_key("bestiaire"));
    }
}
