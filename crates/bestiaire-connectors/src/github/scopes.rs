//! Vérification d'un compte et diagnostic des droits du jeton : portées d'un jeton classique
//! ou OAuth (`X-OAuth-Scopes`), jeton à granularité fine reconnu à son préfixe (ses droits
//! ne se lisent pas : GitHub n'envoie pas l'en-tête).
//!
//! Repris de Gitsune ae9906a (`providers/github.rs` : `check`, `parse_user`,
//! `missing_scopes`, `SCOPES`). Écarts : portées voulues choisies par l'application, nature du
//! jeton, limite de débit jointe.

use serde::{Deserialize, Serialize};
use serde_json::Value;

use super::GitHubApi;
use super::account::GitHubAccount;
use super::http::{RateLimit, checked};
use super::util::text;
use crate::Result;
use crate::atlassian::endpoint;
use bestiaire_net::reqwest::Method;

/// Portées demandées par défaut à la connexion par code, et vérifiées : dépôts (issues, PR,
/// Actions), organisations en lecture (PR d'une organisation), projets en lecture. Une
/// application en veut parfois plus (Gitsune : `workflow`, `write:public_key` ; déplacer un
/// élément de projet : `project`) : [`super::GitHubConnector::with_scopes`].
pub const DEFAULT_SCOPES: &[&str] = &["repo", "read:org", "read:project"];

/// Nature d'un jeton, d'après son préfixe.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TokenKind {
    /// Jeton personnel classique (`ghp_`) : portées dans `X-OAuth-Scopes`.
    Classic,
    /// Jeton personnel à granularité fine (`github_pat_`) : permissions par dépôt, illisibles.
    FineGrained,
    /// Jeton OAuth (`gho_`), connexion par code comprise : portées dans `X-OAuth-Scopes`.
    Oauth,
    /// Jeton d'une application GitHub (`ghu_`, `ghs_`).
    App,
    Unknown,
}

pub fn token_kind(token: &str) -> TokenKind {
    match token.split('_').next().unwrap_or_default() {
        "ghp" => TokenKind::Classic,
        "github" if token.starts_with("github_pat_") => TokenKind::FineGrained,
        "gho" => TokenKind::Oauth,
        "ghu" | "ghs" => TokenKind::App,
        _ => TokenKind::Unknown,
    }
}

/// `scope` est-elle accordée par `granted`, directement ou par une portée plus large ?
/// `write:org` ou `admin:org` donnent `read:org`, `project` donne `read:project`,
/// `admin:public_key` donne `write:public_key`, `repo` donne `repo:status` et `public_repo`,
/// `user` donne `read:user` et `user:email`.
pub fn covers(granted: &[&str], scope: &str) -> bool {
    if granted.contains(&scope) {
        return true;
    }
    let level = |level: &str, base: &str| granted.contains(&format!("{level}:{base}").as_str());
    match scope.split_once(':') {
        Some(("read", base)) => level("write", base) || level("admin", base) || granted.contains(&base),
        Some(("write", base)) => level("admin", base),
        Some((root, _)) => granted.contains(&root),
        None if scope == "public_repo" => granted.contains(&"repo"),
        None => false,
    }
}

/// Portées de `wanted` absentes de `granted` (valeur de l'en-tête `X-OAuth-Scopes`), en
/// tenant compte des portées qui en incluent d'autres ([`covers`]).
pub fn missing_scopes(granted: &str, wanted: &[&str]) -> Vec<String> {
    let granted: Vec<&str> = granted.split(',').map(str::trim).filter(|s| !s.is_empty()).collect();
    wanted
        .iter()
        .filter(|scope| !covers(&granted, scope))
        .map(|scope| (*scope).to_owned())
        .collect()
}

/// Résultat de la vérification d'un compte (`GET /user`).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AccountCheck {
    pub login: String,
    pub name: Option<String>,
    pub avatar_url: Option<String>,
    /// Adresse publique du profil (`None` si elle est privée).
    pub email: Option<String>,
    pub token_kind: TokenKind,
    /// Portées accordées (`X-OAuth-Scopes`) ; `None` : illisibles (jeton à granularité fine).
    pub scopes: Option<Vec<String>>,
    /// Portées voulues que le jeton n'a pas ; vide si on ne peut pas le savoir.
    pub missing_scopes: Vec<String>,
    pub rate_limit: Option<RateLimit>,
}

/// Profil de `GET /user` et portées accordées (`X-OAuth-Scopes`, absent pour un jeton à
/// granularité fine).
pub fn parse_user(user: &Value, token: &str, scopes: Option<&str>, wanted: &[&str]) -> AccountCheck {
    AccountCheck {
        login: text(&user["login"]).unwrap_or_default(),
        name: text(&user["name"]).filter(|n| !n.is_empty()),
        avatar_url: text(&user["avatar_url"]),
        email: text(&user["email"]).filter(|e| !e.is_empty()),
        token_kind: token_kind(token),
        scopes: scopes.map(|s| {
            s.split(',')
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(str::to_owned)
                .collect()
        }),
        missing_scopes: scopes
            .map(|granted| missing_scopes(granted, wanted))
            .unwrap_or_default(),
        rate_limit: None,
    }
}

impl GitHubApi {
    /// Vérifie le jeton d'un compte : profil, portées manquantes parmi `wanted`, limite de
    /// débit. Erreur `tokenRejected` (401) si le jeton est refusé.
    pub async fn check(&self, account: &GitHubAccount, wanted: &[&str]) -> Result<AccountCheck> {
        let url = endpoint(&account.api_url(), "/user", &[])?;
        let reply = checked(account, self.rest(account, Method::GET, url, None).await?)?;
        let scopes = reply.headers.get("x-oauth-scopes").and_then(|v| v.to_str().ok());
        let mut check = parse_user(&reply.json(), account.auth.token().unwrap_or_default(), scopes, wanted);
        check.rate_limit = RateLimit::from_headers(&reply.headers);
        Ok(check)
    }

    /// Limites de débit de toutes les ressources (`GET /rate_limit`, qui n'en consomme pas) :
    /// `core`, `graphql`, `search`…
    pub async fn rate_limits(&self, account: &GitHubAccount) -> Result<Vec<RateLimit>> {
        let body = self.get(account, "/rate_limit", &[]).await?;
        let mut out: Vec<RateLimit> = body["resources"]
            .as_object()
            .into_iter()
            .flatten()
            .map(|(name, r)| RateLimit {
                limit: r["limit"].as_u64().unwrap_or_default(),
                remaining: r["remaining"].as_u64().unwrap_or_default(),
                used: r["used"].as_u64().unwrap_or_default(),
                reset: r["reset"].as_i64().unwrap_or_default(),
                resource: Some(name.clone()),
            })
            .collect();
        out.sort_by(|a, b| a.resource.cmp(&b.resource));
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    /// Portées de Gitsune (`SCOPES` de `providers/github.rs`).
    const GITSUNE: &[&str] = &["repo", "workflow", "read:org", "read:project", "write:public_key"];

    #[test]
    fn portees() {
        let all = "repo, workflow, read:org, read:project, write:public_key";
        assert!(missing_scopes(all, GITSUNE).is_empty());
        // Portées qui en incluent d'autres.
        assert!(missing_scopes("repo, workflow, admin:org, project, admin:public_key", GITSUNE).is_empty());
        assert_eq!(
            missing_scopes("repo, workflow, read:org, read:project", GITSUNE),
            ["write:public_key"]
        );
        assert_eq!(
            missing_scopes("read:public_key, repo", &["write:public_key", "read:org"]),
            ["write:public_key", "read:org"]
        );
        assert_eq!(missing_scopes("", &["repo"]), ["repo"]);
        assert!(missing_scopes("repo, user", &["repo:status", "public_repo", "user:email", "read:user"]).is_empty());
    }

    #[test]
    fn nature_du_jeton() {
        assert_eq!(token_kind("ghp_abc"), TokenKind::Classic);
        assert_eq!(token_kind("github_pat_11AB"), TokenKind::FineGrained);
        assert_eq!(token_kind("gho_abc"), TokenKind::Oauth);
        assert_eq!(token_kind("ghs_abc"), TokenKind::App);
        assert_eq!(token_kind("0123abcd"), TokenKind::Unknown);
    }

    /// Formes réelles de `GET /user` : jeton classique (en-tête des portées) avec une adresse
    /// publique, puis jeton à granularité fine (sans en-tête) au profil privé.
    #[test]
    fn verification_du_compte() {
        let classic = parse_user(
            &json!({
                "login": "MrBiggleux", "name": "Sylvain", "email": "moi@exemple.fr",
                "avatar_url": "https://avatars.githubusercontent.com/u/25501848?v=4"
            }),
            "ghp_x",
            Some("repo, read:org, workflow"),
            GITSUNE,
        );
        assert_eq!(classic.login, "MrBiggleux");
        assert_eq!(classic.email.as_deref(), Some("moi@exemple.fr"));
        assert_eq!(classic.missing_scopes, ["read:project", "write:public_key"]);
        assert_eq!(classic.scopes.as_ref().unwrap().len(), 3);
        let fine = parse_user(
            &json!({ "login": "MrBiggleux", "name": null, "email": null, "avatar_url": "a" }),
            "github_pat_x",
            None,
            GITSUNE,
        );
        assert_eq!(fine.name, None);
        assert_eq!(fine.token_kind, TokenKind::FineGrained);
        assert_eq!(fine.scopes, None);
        assert!(fine.missing_scopes.is_empty());
    }
}
