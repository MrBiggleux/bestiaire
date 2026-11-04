//! Nouvelles tentatives : attente exponentielle, `Retry-After` respecté sur 429 / 503 (et 403
//! de limite secondaire GitHub), nombre de tentatives borné.

use std::time::{Duration, SystemTime};

use reqwest::StatusCode;
use reqwest::header::{HeaderMap, RETRY_AFTER};

/// Règle des nouvelles tentatives d'un client.
///
/// Seules les requêtes idempotentes (`GET`, `HEAD`, `OPTIONS`, `PUT`, `DELETE`) sont reprises
/// par [`crate::HttpClient::send`] ; une requête `POST` qui ne modifie rien (lecture GraphQL)
/// passe par [`crate::HttpClient::send_retrying`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RetryPolicy {
    /// Tentatives au total, la première comprise (1 : aucune reprise).
    pub max_attempts: u32,
    /// Attente avant la deuxième tentative, doublée ensuite.
    pub base_delay: Duration,
    /// Attente maximale entre deux tentatives. Un `Retry-After` plus long n'est pas attendu :
    /// l'erreur ([`crate::ErrorCode::RateLimited`]) revient tout de suite à l'appelant, qui ne
    /// bloque pas l'affichage pour autant.
    pub max_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_attempts: 3,
            base_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(20),
        }
    }
}

impl RetryPolicy {
    /// Aucune nouvelle tentative.
    pub const NONE: Self = Self {
        max_attempts: 1,
        base_delay: Duration::ZERO,
        max_delay: Duration::ZERO,
    };

    /// Attente exponentielle avant la tentative `attempt + 1` (`attempt` ≥ 1 : tentatives déjà
    /// faites), avec un peu d'aléa pour que plusieurs clients ne repartent pas ensemble.
    pub fn backoff(&self, attempt: u32) -> Duration {
        let factor = 2u32.saturating_pow(attempt.saturating_sub(1));
        let delay = self.base_delay.saturating_mul(factor).min(self.max_delay);
        (delay + jitter(delay / 4)).min(self.max_delay)
    }

    /// Attente avant de reprendre une requête qui a reçu `status`, ou `None` s'il ne faut pas
    /// la reprendre (succès, erreur définitive, tentatives épuisées, `Retry-After` trop long).
    pub fn delay_after(&self, attempt: u32, status: StatusCode, headers: &HeaderMap) -> Option<Duration> {
        if attempt >= self.max_attempts {
            return None;
        }
        let retry_after = headers
            .get(RETRY_AFTER)
            .and_then(|v| v.to_str().ok())
            .map(|v| parse_retry_after(v, SystemTime::now()));
        match (status.as_u16(), retry_after) {
            // `Retry-After` illisible : attente exponentielle.
            (429 | 503 | 403, Some(None)) => Some(self.backoff(attempt)),
            (429 | 503 | 403 | 502 | 504, Some(Some(wait))) => (wait <= self.max_delay).then_some(wait),
            (429 | 502 | 503 | 504, None) => Some(self.backoff(attempt)),
            _ => None,
        }
    }
}

/// `Retry-After` : un nombre de secondes ou une date HTTP (`Wed, 21 Oct 2015 07:28:00 GMT`).
/// Une date passée donne une attente nulle ; `None` si la valeur est illisible.
pub fn parse_retry_after(value: &str, now: SystemTime) -> Option<Duration> {
    let value = value.trim();
    if let Ok(seconds) = value.parse::<u64>() {
        return Some(Duration::from_secs(seconds));
    }
    let date = httpdate::parse_http_date(value).ok()?;
    Some(date.duration_since(now).unwrap_or(Duration::ZERO))
}

/// Aléa entre zéro et `max`, sans dépendance : les nanosecondes de l'horloge suffisent ici.
fn jitter(max: Duration) -> Duration {
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .map(|d| d.subsec_nanos())
        .unwrap_or(0);
    max.mul_f64(f64::from(nanos % 1000) / 1000.0)
}

#[cfg(test)]
mod tests {
    use reqwest::header::HeaderValue;

    use super::*;

    fn policy() -> RetryPolicy {
        RetryPolicy {
            max_attempts: 4,
            base_delay: Duration::from_millis(100),
            max_delay: Duration::from_secs(10),
        }
    }

    fn status(code: u16) -> StatusCode {
        StatusCode::from_u16(code).unwrap()
    }

    fn retry_after(value: &'static str) -> HeaderMap {
        let mut headers = HeaderMap::new();
        headers.insert(RETRY_AFTER, HeaderValue::from_static(value));
        headers
    }

    #[test]
    fn attente_exponentielle_bornee() {
        let p = policy();
        for (attempt, base) in [(1, 100), (2, 200), (3, 400)] {
            let delay = p.backoff(attempt);
            let base = Duration::from_millis(base);
            assert!(delay >= base && delay <= base + base / 4, "{attempt} : {delay:?}");
        }
        assert_eq!(p.backoff(30), p.max_delay);
        assert_eq!(RetryPolicy::NONE.backoff(1), Duration::ZERO);
    }

    #[test]
    fn retry_after_en_secondes_ou_en_date() {
        let now = httpdate::parse_http_date("Wed, 21 Oct 2015 07:28:00 GMT").unwrap();
        assert_eq!(parse_retry_after("120", now), Some(Duration::from_secs(120)));
        assert_eq!(parse_retry_after(" 0 ", now), Some(Duration::ZERO));
        assert_eq!(
            parse_retry_after("Wed, 21 Oct 2015 07:28:30 GMT", now),
            Some(Duration::from_secs(30))
        );
        assert_eq!(
            parse_retry_after("Wed, 21 Oct 2015 07:00:00 GMT", now),
            Some(Duration::ZERO)
        );
        assert_eq!(parse_retry_after("bientôt", now), None);
        assert_eq!(parse_retry_after("-5", now), None);
    }

    #[test]
    fn statuts_repris() {
        let p = policy();
        let none = HeaderMap::new();
        for code in [429, 502, 503, 504] {
            assert!(p.delay_after(1, status(code), &none).is_some(), "{code}");
        }
        for code in [200, 400, 401, 403, 404, 500] {
            assert_eq!(p.delay_after(1, status(code), &none), None, "{code}");
        }
        // Tentatives épuisées.
        assert_eq!(p.delay_after(4, status(503), &none), None);
    }

    #[test]
    fn retry_after_respecte() {
        let p = policy();
        assert_eq!(
            p.delay_after(1, status(429), &retry_after("3")),
            Some(Duration::from_secs(3))
        );
        assert_eq!(p.delay_after(1, status(503), &retry_after("0")), Some(Duration::ZERO));
        // Limite secondaire de GitHub : 403 + Retry-After.
        assert_eq!(
            p.delay_after(1, status(403), &retry_after("2")),
            Some(Duration::from_secs(2))
        );
        // Trop long : rendu tout de suite à l'appelant.
        assert_eq!(p.delay_after(1, status(429), &retry_after("3600")), None);
        // Illisible : attente exponentielle.
        assert!(p.delay_after(1, status(429), &retry_after("soon")).is_some());
    }
}
