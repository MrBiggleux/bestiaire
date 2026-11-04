//! Secrets (clés d'API, jetons) au trousseau du système, avec un cache mémoire pour ne pas le
//! solliciter à chaque requête. Rien n'est écrit en clair sur le disque.
//!
//! Repris d'Inkoi `crates/bestiaire-secrets` (d5ddf2a), lui-même repris de Gitsune
//! `src-tauri/src/secrets.rs` (ae2c599) ; écarts : nom du service passé au constructeur (commun
//! à la suite), erreur propre au crate, `MemoryStore` public pour les tests des applications.

use std::collections::HashMap;
use std::sync::Mutex;

#[derive(Debug, thiserror::Error)]
pub enum SecretError {
    /// Trousseau absent ou verrouillé (Linux sans Secret Service, accès refusé…).
    #[error("trousseau du système indisponible : {0}")]
    Unavailable(String),
}

pub type Result<T> = std::result::Result<T, SecretError>;

/// Stockage de secrets : `KeyringStore` dans l'application, `MemoryStore` dans les tests.
pub trait SecretStore: Send + Sync {
    fn get(&self, key: &str) -> Result<Option<String>>;
    fn set(&self, key: &str, value: &str) -> Result<()>;
    /// Efface un secret ; sans erreur s'il n'existe pas.
    fn delete(&self, key: &str) -> Result<()>;
}

/// Trousseau du système (Windows : gestionnaire d'identification, macOS : trousseau,
/// Linux : Secret Service), sous le service `service`.
pub struct KeyringStore {
    service: String,
    cache: Mutex<HashMap<String, Option<String>>>,
}

impl KeyringStore {
    pub fn new(service: impl Into<String>) -> Self {
        Self {
            service: service.into(),
            cache: Mutex::new(HashMap::new()),
        }
    }

    fn entry(&self, key: &str) -> Result<keyring::Entry> {
        keyring::Entry::new(&self.service, key).map_err(unavailable)
    }

    fn remember(&self, key: &str, value: Option<String>) {
        if let Ok(mut cache) = self.cache.lock() {
            cache.insert(key.to_owned(), value);
        }
    }
}

fn unavailable(e: keyring::Error) -> SecretError {
    SecretError::Unavailable(e.to_string())
}

impl SecretStore for KeyringStore {
    fn get(&self, key: &str) -> Result<Option<String>> {
        if let Some(value) = self.cache.lock().ok().and_then(|c| c.get(key).cloned()) {
            return Ok(value);
        }
        let value = match self.entry(key)?.get_password() {
            Ok(v) => Some(v),
            Err(keyring::Error::NoEntry) => None,
            Err(e) => return Err(unavailable(e)),
        };
        self.remember(key, value.clone());
        Ok(value)
    }

    fn set(&self, key: &str, value: &str) -> Result<()> {
        self.entry(key)?.set_password(value).map_err(unavailable)?;
        self.remember(key, Some(value.to_owned()));
        Ok(())
    }

    fn delete(&self, key: &str) -> Result<()> {
        match self.entry(key)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => {}
            Err(e) => return Err(unavailable(e)),
        }
        self.remember(key, None);
        Ok(())
    }
}

/// Secrets en mémoire, pour les tests (rien ne sort du processus).
#[derive(Default)]
pub struct MemoryStore(Mutex<HashMap<String, String>>);

impl MemoryStore {
    /// Clés présentes, triées (pour vérifier ce qui a été écrit).
    pub fn keys(&self) -> Vec<String> {
        let mut keys: Vec<_> = self.0.lock().map(|m| m.keys().cloned().collect()).unwrap_or_default();
        keys.sort();
        keys
    }
}

impl SecretStore for MemoryStore {
    fn get(&self, key: &str) -> Result<Option<String>> {
        Ok(self.0.lock().ok().and_then(|m| m.get(key).cloned()))
    }
    fn set(&self, key: &str, value: &str) -> Result<()> {
        if let Ok(mut m) = self.0.lock() {
            m.insert(key.to_owned(), value.to_owned());
        }
        Ok(())
    }
    fn delete(&self, key: &str) -> Result<()> {
        if let Ok(mut m) = self.0.lock() {
            m.remove(key);
        }
        Ok(())
    }
}

/// Trousseau toujours indisponible, pour tester les replis.
pub struct UnavailableStore;

impl SecretStore for UnavailableStore {
    fn get(&self, _: &str) -> Result<Option<String>> {
        Err(SecretError::Unavailable("test".into()))
    }
    fn set(&self, _: &str, _: &str) -> Result<()> {
        Err(SecretError::Unavailable("test".into()))
    }
    fn delete(&self, _: &str) -> Result<()> {
        Err(SecretError::Unavailable("test".into()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memoire() {
        let store = MemoryStore::default();
        assert_eq!(store.get("a").unwrap(), None);
        store.set("a", "secret").unwrap();
        assert_eq!(store.get("a").unwrap().as_deref(), Some("secret"));
        store.delete("a").unwrap();
        store.delete("a").unwrap();
        assert_eq!(store.get("a").unwrap(), None);
        assert!(store.keys().is_empty());
    }

    #[test]
    fn indisponible() {
        assert!(UnavailableStore.get("a").is_err());
        assert!(UnavailableStore.set("a", "b").is_err());
    }
}
