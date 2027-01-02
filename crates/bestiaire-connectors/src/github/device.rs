//! Connexion par code (OAuth « device flow », RFC 8628) : l'application affiche un code,
//! l'utilisateur l'entre sur `https://github.com/login/device` (ou la même page de son GitHub
//! Enterprise Server) et l'application reçoit un jeton OAuth. Aucun secret client sur le
//! poste : seul l'identifiant client de l'application OAuth (public) est envoyé, propre à
//! chaque application de la suite (et à chaque serveur GHES).
//!
//! 1. [`GitHubApi::device_start`] : `POST /login/device/code` → code utilisateur, adresse,
//!    durée de validité, intervalle d'interrogation ;
//! 2. [`GitHubApi::device_poll`] (un essai) ou [`GitHubApi::device_wait`] (jusqu'au bout) :
//!    `POST /login/oauth/access_token` toutes les `interval` secondes (jamais moins d'une
//!    seconde, même si le serveur répond `interval: 0`) ;
//!    `authorization_pending` : attendre, `slow_down` : allonger l'intervalle (celui que
//!    GitHub renvoie, sinon + 5 s), `expired_token` → [`crate::ErrorCode::DeviceCodeExpired`],
//!    `access_denied` → [`crate::ErrorCode::AuthorizationDenied`].
//!
//! Nouveau dans la suite (Gitsune ne connaît que le jeton personnel).

use std::time::{Duration, Instant};

use bestiaire_net::reqwest::header;
use bestiaire_net::reqwest::{RequestBuilder, Url};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::sync::Notify;

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::http_error;
use super::util::text;
use crate::error::err;
use crate::{Error, Result};

/// Type de demande du jeton (RFC 8628, § 3.4).
const GRANT_TYPE: &str = "urn:ietf:params:oauth:grant-type:device_code";
/// Intervalle par défaut et allongement après `slow_down` (RFC 8628, § 3.5).
const DEFAULT_INTERVAL: u64 = 5;
const SLOW_DOWN_STEP: u64 = 5;
/// Intervalle minimal : un serveur qui répond `interval: 0` (ou un code bâti par l'application)
/// ne doit pas lancer des interrogations sans pause.
const MIN_INTERVAL: u64 = 1;

/// Code à afficher à l'utilisateur. `device_code` sert à interroger GitHub : il reste dans le
/// moteur (le connecteur ne l'envoie pas à l'interface).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceCode {
    #[serde(skip_serializing)]
    pub device_code: String,
    /// Code à entrer sur la page de GitHub (`WDJB-MJHT`).
    pub user_code: String,
    /// Page où entrer le code (`https://github.com/login/device`).
    pub verification_uri: String,
    /// Durée de validité du code, en secondes (15 minutes chez GitHub).
    pub expires_in: u64,
    /// Secondes entre deux interrogations.
    pub interval: u64,
}

/// Jeton OAuth obtenu.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AccessToken {
    pub token: String,
    /// Portées accordées (`scope` de la réponse, séparées par des virgules).
    pub scopes: Vec<String>,
}

/// Résultat d'une interrogation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DevicePoll {
    /// L'utilisateur n'a pas encore entré le code.
    Pending,
    /// Trop d'interrogations : attendre `interval` secondes désormais.
    SlowDown {
        interval: u64,
    },
    Authorized(AccessToken),
}

/// Corps `application/x-www-form-urlencoded`.
fn form(pairs: &[(&str, &str)]) -> String {
    let mut url = Url::parse("http://form.invalid/").expect("adresse fixe");
    url.query_pairs_mut().extend_pairs(pairs);
    url.query().unwrap_or_default().to_owned()
}

fn post_form(request: RequestBuilder, pairs: &[(&str, &str)]) -> RequestBuilder {
    request
        .header(header::ACCEPT, "application/json")
        .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
        .body(form(pairs))
}

/// Erreur OAuth (`error` du corps, parfois avec un statut 200) en erreur codée ; `None` pour
/// les états d'attente.
fn oauth_error(account: &GitHubAccount, client_id: &str, code: &str, body: &Value) -> Option<Error> {
    let description = text(&body["error_description"]).unwrap_or_default();
    Some(match code {
        "authorization_pending" | "slow_down" => return None,
        "expired_token" | "token_expired" => err!(DeviceCodeExpired).detail(description),
        "access_denied" => err!(AuthorizationDenied).detail(description),
        "device_flow_disabled" => err!(DeviceFlowDisabled, client_id).detail(description),
        "incorrect_client_credentials" | "unauthorized_client" => {
            Error::invalid_input("clientId").detail(format!("{code} {description}"))
        }
        _ => err!(Api, account.host_name()).detail(format!("{code} {description}")),
    })
}

impl GitHubApi {
    /// Demande un code de connexion pour l'application OAuth `client_id`, avec les portées
    /// `scopes`, sur le serveur du compte (seuls son hôte et `localNetwork` comptent).
    pub async fn device_start(&self, account: &GitHubAccount, client_id: &str, scopes: &[&str]) -> Result<DeviceCode> {
        if client_id.trim().is_empty() {
            return Err(Error::invalid_input("clientId"));
        }
        let url = format!("{}/login/device/code", account.web_url());
        let scope = scopes.join(" ");
        let pairs = [("client_id", client_id), ("scope", scope.as_str())];
        let reply = self
            .execute(account, |client| post_form(client.post(url), &pairs), false)
            .await?;
        let body = reply.json();
        if let Some(code) = body["error"].as_str() {
            return Err(oauth_error(account, client_id, code, &body).unwrap_or_else(|| err!(Api, account.host_name())));
        }
        if !reply.is_success() {
            return Err(http_error(account, &reply));
        }
        let field = |name: &str| text(&body[name]).filter(|s| !s.is_empty());
        let (Some(device_code), Some(user_code), Some(verification_uri)) =
            (field("device_code"), field("user_code"), field("verification_uri"))
        else {
            return Err(err!(UnexpectedResponse, account.label()));
        };
        Ok(DeviceCode {
            device_code,
            user_code,
            verification_uri,
            expires_in: body["expires_in"].as_u64().unwrap_or(900),
            // Absent ou nul : l'intervalle par défaut.
            interval: body["interval"]
                .as_u64()
                .filter(|&seconds| seconds > 0)
                .unwrap_or(DEFAULT_INTERVAL),
        })
    }

    /// Un essai d'obtention du jeton.
    pub async fn device_poll(&self, account: &GitHubAccount, client_id: &str, device_code: &str) -> Result<DevicePoll> {
        let url = format!("{}/login/oauth/access_token", account.web_url());
        let pairs = [
            ("client_id", client_id),
            ("device_code", device_code),
            ("grant_type", GRANT_TYPE),
        ];
        let reply = self
            .execute(account, |client| post_form(client.post(url), &pairs), false)
            .await?;
        let body = reply.json();
        if let Some(code) = body["error"].as_str() {
            if let Some(error) = oauth_error(account, client_id, code, &body) {
                return Err(error);
            }
            return Ok(match code {
                "slow_down" => DevicePoll::SlowDown {
                    interval: body["interval"].as_u64().unwrap_or(0),
                },
                _ => DevicePoll::Pending,
            });
        }
        if !reply.is_success() {
            return Err(http_error(account, &reply));
        }
        let token = text(&body["access_token"])
            .filter(|t| !t.is_empty())
            .ok_or_else(|| err!(UnexpectedResponse, account.label()))?;
        let scopes = text(&body["scope"])
            .unwrap_or_default()
            .split([',', ' '])
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .collect();
        Ok(DevicePoll::Authorized(AccessToken { token, scopes }))
    }

    /// Interroge GitHub jusqu'à l'autorisation, au rythme demandé, et rend le jeton. Échoue sur
    /// un refus, à l'expiration du code (même sans réponse `expired_token`), ou
    /// ([`crate::ErrorCode::Cancelled`]) quand `cancel` est notifié (`notify_one`).
    pub async fn device_wait(
        &self,
        account: &GitHubAccount,
        client_id: &str,
        code: &DeviceCode,
        cancel: Option<&Notify>,
    ) -> Result<AccessToken> {
        let deadline = Instant::now() + Duration::from_secs(code.expires_in);
        let mut interval = code.interval.max(MIN_INTERVAL);
        loop {
            match self.device_poll(account, client_id, &code.device_code).await? {
                DevicePoll::Authorized(token) => return Ok(token),
                DevicePoll::Pending => {}
                DevicePoll::SlowDown { interval: next } => {
                    interval = if next > interval {
                        next
                    } else {
                        interval + SLOW_DOWN_STEP
                    };
                }
            }
            let wait = Duration::from_secs(interval);
            if Instant::now() + wait >= deadline {
                return Err(err!(DeviceCodeExpired));
            }
            match cancel {
                Some(cancel) => {
                    if tokio::time::timeout(wait, cancel.notified()).await.is_ok() {
                        return Err(err!(Cancelled));
                    }
                }
                None => tokio::time::sleep(wait).await,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corps_en_formulaire() {
        assert_eq!(
            form(&[("client_id", "Iv1.abc"), ("scope", "repo read:org")]),
            "client_id=Iv1.abc&scope=repo+read%3Aorg"
        );
    }
}
