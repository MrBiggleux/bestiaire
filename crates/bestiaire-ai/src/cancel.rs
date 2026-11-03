//! Annulation des demandes : [`Cancel`] (drapeau partagé qui réveille aussi la demande en
//! attente) et [`AiJobs`] (demandes en cours, annulables par leur identifiant d'opération).
//!
//! Écart avec les copies des applications (un `AtomicBool` lu à chaque morceau reçu) :
//! l'annulation interrompt aussi l'attente de la réponse (modèle local qui se charge en
//! mémoire, service muet, reprise après un 429), pas seulement la lecture du flux.

use std::collections::HashMap;
use std::future::Future;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

use tokio::sync::Notify;

#[derive(Debug, Default)]
struct Inner {
    flag: AtomicBool,
    notify: Notify,
}

/// Demande d'arrêt d'une demande, partagée par l'interface et la tâche qui la lit.
#[derive(Debug, Clone, Default)]
pub struct Cancel(Arc<Inner>);

impl Cancel {
    pub fn new() -> Self {
        Self::default()
    }

    /// Demande l'arrêt : le texte déjà reçu est gardé.
    pub fn cancel(&self) {
        self.0.flag.store(true, Ordering::SeqCst);
        self.0.notify.notify_waiters();
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.flag.load(Ordering::SeqCst)
    }

    /// Se termine dès que l'arrêt est demandé (tout de suite s'il l'est déjà).
    pub async fn cancelled(&self) {
        loop {
            let notified = self.0.notify.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.is_cancelled() {
                return;
            }
            notified.await;
        }
    }
}

/// Demandes en cours, annulables par leur identifiant d'opération (`opId` de l'interface).
#[derive(Debug, Default)]
pub struct AiJobs(Mutex<HashMap<String, Cancel>>);

impl AiJobs {
    fn start(&self, op_id: &str) -> Cancel {
        let cancel = Cancel::new();
        if let Ok(mut jobs) = self.0.lock() {
            jobs.insert(op_id.to_owned(), cancel.clone());
        }
        cancel
    }

    fn finish(&self, op_id: &str) {
        if let Ok(mut jobs) = self.0.lock() {
            jobs.remove(op_id);
        }
    }

    /// Arrête la demande `op_id`, si elle est en cours.
    pub fn cancel(&self, op_id: &str) {
        if let Some(cancel) = self.0.lock().ok().and_then(|jobs| jobs.get(op_id).cloned()) {
            cancel.cancel();
        }
    }

    /// Demandes en cours.
    pub fn len(&self) -> usize {
        self.0.lock().map(|jobs| jobs.len()).unwrap_or_default()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Lance `work` comme demande `op_id` (annulable par [`Self::cancel`]), puis l'oublie.
    pub async fn run<T, F>(&self, op_id: &str, work: impl FnOnce(Cancel) -> F) -> T
    where
        F: Future<Output = T>,
    {
        let cancel = self.start(op_id);
        let result = work(cancel).await;
        self.finish(op_id);
        result
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[tokio::test]
    async fn annulation_reveille_l_attente() {
        let cancel = Cancel::new();
        let waiting = tokio::spawn({
            let cancel = cancel.clone();
            async move { cancel.cancelled().await }
        });
        tokio::time::sleep(Duration::from_millis(10)).await;
        cancel.cancel();
        tokio::time::timeout(Duration::from_secs(2), waiting)
            .await
            .unwrap()
            .unwrap();
        // Déjà annulée : se termine tout de suite.
        tokio::time::timeout(Duration::from_millis(50), cancel.cancelled())
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn demandes_par_identifiant() {
        let jobs = AiJobs::default();
        let shared = &jobs;
        let result = jobs
            .run("op-1", |cancel| async move {
                assert_eq!(shared.len(), 1);
                shared.cancel("op-1");
                shared.cancel("inconnue");
                cancel.is_cancelled()
            })
            .await;
        assert!(result);
        assert!(jobs.is_empty());
    }
}
