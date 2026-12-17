//! Terminaux ouverts d'une application, par identifiant (ce que l'interface connaît). Un
//! terminal dont le programme s'est terminé est retiré de lui-même.

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, MutexGuard};

use crate::{Command, ErrorCode, Event, Result, Size, Terminal};

/// Emplacement d'un terminal : réservé pendant son lancement, puis occupé.
type Slots = HashMap<u64, Option<Arc<Terminal>>>;

#[derive(Debug, Default)]
pub struct Terminals {
    next: AtomicU64,
    slots: Arc<Mutex<Slots>>,
}

fn lock(m: &Mutex<Slots>) -> MutexGuard<'_, Slots> {
    m.lock().unwrap_or_else(|e| e.into_inner())
}

impl Terminals {
    pub fn new() -> Self {
        Self::default()
    }

    /// Lance `command` et rend son identifiant ; `sink` reçoit ses événements.
    pub fn open(&self, command: Command, size: Size, mut sink: impl FnMut(Event) + Send + 'static) -> Result<u64> {
        let id = self.next.fetch_add(1, Ordering::Relaxed) + 1;
        lock(&self.slots).insert(id, None);
        let slots = self.slots.clone();
        let spawned = Terminal::spawn(command, size, move |event| {
            let exit = matches!(event, Event::Exit(_));
            sink(event);
            if exit {
                let gone = lock(&slots).remove(&id);
                drop(gone);
            }
        });
        let mut slots = lock(&self.slots);
        match spawned {
            Ok(terminal) => {
                // Déjà terminé (programme très court) : son emplacement a été libéré.
                if let Some(slot) = slots.get_mut(&id) {
                    *slot = Some(Arc::new(terminal));
                }
                Ok(id)
            }
            Err(e) => {
                slots.remove(&id);
                Err(e)
            }
        }
    }

    fn get(&self, id: u64) -> Result<Arc<Terminal>> {
        lock(&self.slots)
            .get(&id)
            .cloned()
            .flatten()
            .ok_or_else(|| ErrorCode::Closed.into())
    }

    pub fn write(&self, id: u64, bytes: &[u8]) -> Result<()> {
        self.get(id)?.write(bytes)
    }

    pub fn resize(&self, id: u64, size: Size) -> Result<()> {
        self.get(id)?.resize(size)
    }

    /// Arrête le programme (sans erreur s'il est déjà terminé).
    pub fn close(&self, id: u64) {
        let terminal = lock(&self.slots).remove(&id).flatten();
        if let Some(t) = terminal {
            t.kill();
        }
    }

    /// Arrête tous les programmes (fermeture de l'application).
    pub fn close_all(&self) {
        let all: Vec<_> = lock(&self.slots).drain().filter_map(|(_, t)| t).collect();
        for t in all {
            t.kill();
        }
    }

    /// Terminaux ouverts.
    pub fn len(&self) -> usize {
        lock(&self.slots).len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }
}
