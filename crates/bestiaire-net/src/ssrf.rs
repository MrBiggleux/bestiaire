//! Requêtes sortantes limitées à l'internet public (protection contre la SSRF).
//!
//! Repris d'Inkoi `crates/notylus-net` (d5ddf2a) ; écarts : erreurs codées ([`ErrorCode::Blocked`],
//! [`ErrorCode::InvalidUrl`]) au lieu d'un message français, protocoles limités à `http` /
//! `https`, et portée [`Scope::LocalNetwork`] pour les serveurs du réseau local (Jira ou
//! Confluence Data Center, GitHub Enterprise Server, Azure DevOps Server…).
//!
//! Une adresse qui vient d'un document (aperçu de lien) ou d'une action (webhook) ne doit pas
//! permettre de joindre l'ordinateur lui-même, le réseau local ou les métadonnées d'un hébergeur.
//! Trois verrous, en portée [`Scope::Public`] :
//! - [`check_url`] refuse les adresses IP non publiques écrites en clair (`http://127.0.0.1/`) ;
//! - [`PublicResolver`] ne renvoie que des adresses publiques quand un nom est résolu, au moment
//!   même de la connexion (ce qui couvre aussi le « DNS rebinding ») ;
//! - la politique de redirection revérifie chaque étape ([`redirect_allowed`]).
//!
//! Limite : derrière un proxy configuré sur le système, c'est le proxy qui résout les noms ;
//! seules les adresses IP écrites en clair sont alors contrôlées ici.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use reqwest::Url;
use reqwest::dns::{Addrs, Name, Resolve, Resolving};
use url::Host;

use crate::{Error, ErrorCode, Result};

/// Réseaux qu'un client a le droit de joindre.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Scope {
    /// Internet public seulement (par défaut) : pour toute adresse venue d'un document, d'un
    /// lien ou d'un réglage d'action.
    #[default]
    Public,
    /// Tout réseau, y compris l'ordinateur et le réseau local. Choix explicite de
    /// l'utilisateur, pour un serveur interne qu'il a lui-même déclaré (Data Center…).
    LocalNetwork,
}

/// Vrai si l'adresse appartient à l'internet public.
pub fn is_public(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(ip) => is_public_v4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(v4) => is_public_v4(v4),
            None => is_public_v6(ip),
        },
    }
}

fn is_public_v4(ip: Ipv4Addr) -> bool {
    let [a, b, c, _] = ip.octets();
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local() // 169.254.0.0/16, dont les métadonnées des hébergeurs
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || a == 0 // 0.0.0.0/8
        || (a == 100 && (64..128).contains(&b)) // 100.64.0.0/10, partage d'adresses (CGNAT)
        || (a == 192 && b == 0 && c == 0) // 192.0.0.0/24, réservé IETF
        || (a == 198 && (b == 18 || b == 19)) // 198.18.0.0/15, bancs d'essai
        || a >= 240) // 240.0.0.0/4, réservé
}

fn is_public_v6(ip: Ipv6Addr) -> bool {
    let first = ip.segments()[0];
    !(ip.is_unspecified()
        || ip.is_loopback()
        || ip.is_multicast()
        || (first & 0xfe00) == 0xfc00 // fc00::/7, adresses locales uniques
        || (first & 0xffc0) == 0xfe80 // fe80::/10, lien local
        || (first == 0x2001 && ip.segments()[1] == 0x0db8) // 2001:db8::/32, documentation
        || ip.segments()[..6] == [0, 0, 0, 0, 0, 0]) // ::a.b.c.d, ancienne forme compatible IPv4
}

/// Vérifie une adresse avant une requête : protocole `http` / `https` et hôte présent
/// ([`ErrorCode::InvalidUrl`]) ; en portée publique, refuse une adresse IP non publique écrite
/// en clair ([`ErrorCode::Blocked`]). Les noms d'hôte sont contrôlés à la résolution.
pub fn check_url(url: &Url, scope: Scope) -> Result<()> {
    if !matches!(url.scheme(), "http" | "https") {
        return Err(Error::new(ErrorCode::InvalidUrl).detail(url.scheme()));
    }
    let ip = match url.host() {
        Some(Host::Ipv4(ip)) => IpAddr::V4(ip),
        Some(Host::Ipv6(ip)) => IpAddr::V6(ip),
        Some(Host::Domain(_)) => return Ok(()),
        None => return Err(Error::new(ErrorCode::InvalidUrl)),
    };
    if scope == Scope::LocalNetwork || is_public(ip) {
        Ok(())
    } else {
        Err(Error::new(ErrorCode::Blocked).subject(ip.to_string()))
    }
}

/// Lit et vérifie une adresse saisie ou reçue ([`check_url`]).
pub fn parse_url(text: &str, scope: Scope) -> Result<Url> {
    let url = Url::parse(text.trim()).map_err(|e| Error::new(ErrorCode::InvalidUrl).detail(e))?;
    check_url(&url, scope)?;
    Ok(url)
}

/// Refus d'une adresse non publique, glissé dans les erreurs de reqwest (résolution,
/// redirection) pour que [`crate::net_error`] le reconnaisse.
#[derive(Debug)]
pub(crate) struct BlockedAddress(pub String);

impl std::fmt::Display for BlockedAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "blocked address: {}", self.0)
    }
}

impl std::error::Error for BlockedAddress {}

/// Vrai si l'erreur de reqwest vient d'un refus de ce module.
pub(crate) fn is_blocked(e: &reqwest::Error) -> bool {
    let mut source: Option<&(dyn std::error::Error + 'static)> = Some(e);
    while let Some(cause) = source {
        if cause.is::<BlockedAddress>() {
            return true;
        }
        source = cause.source();
    }
    false
}

/// Résolveur DNS qui ne garde que les adresses publiques.
#[derive(Debug, Default, Clone, Copy)]
pub struct PublicResolver;

impl Resolve for PublicResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let addrs: Vec<_> = tokio::net::lookup_host((host.as_str(), 0))
                .await?
                .filter(|addr| is_public(addr.ip()))
                .collect();
            if addrs.is_empty() {
                return Err(Box::new(BlockedAddress(host)) as Box<dyn std::error::Error + Send + Sync>);
            }
            Ok(Box::new(addrs.into_iter()) as Addrs)
        })
    }
}

/// Étape de redirection permise : au plus `max_redirects`, et en portée publique, jamais vers
/// une adresse IP non publique (les noms passent par [`PublicResolver`]). `previous` : adresses
/// déjà demandées, la première comprise (comme `reqwest::redirect::Attempt::previous`).
pub fn redirect_allowed(url: &Url, previous: usize, max_redirects: usize, scope: Scope) -> Result<()> {
    if previous > max_redirects {
        return Err(Error::new(ErrorCode::Api).detail("too many redirects"));
    }
    check_url(url, scope)
}

/// Politique de redirection de reqwest bâtie sur [`redirect_allowed`].
pub(crate) fn redirect_policy(max_redirects: usize, scope: Scope) -> reqwest::redirect::Policy {
    reqwest::redirect::Policy::custom(move |attempt| {
        match redirect_allowed(attempt.url(), attempt.previous().len(), max_redirects, scope) {
            Ok(()) => attempt.follow(),
            Err(e) if e.code == ErrorCode::Blocked => {
                let host = attempt.url().host_str().unwrap_or_default().to_owned();
                attempt.error(BlockedAddress(host))
            }
            Err(e) => attempt.error(e),
        }
    })
}

#[cfg(test)]
mod tests {
    use std::str::FromStr;

    use super::*;

    fn ip(s: &str) -> IpAddr {
        s.parse().unwrap()
    }

    fn url(s: &str) -> Url {
        Url::parse(s).unwrap()
    }

    #[test]
    fn adresses_publiques() {
        for s in ["1.1.1.1", "93.184.216.34", "2606:4700:4700::1111", "100.128.0.1"] {
            assert!(is_public(ip(s)), "{s}");
        }
    }

    #[test]
    fn adresses_locales_privees_ou_reservees() {
        for s in [
            "127.0.0.1",
            "10.1.2.3",
            "172.16.0.1",
            "192.168.1.1",
            "169.254.169.254",
            "100.64.0.1",
            "0.0.0.0",
            "255.255.255.255",
            "224.0.0.1",
            "198.18.0.1",
            "240.0.0.1",
            "::1",
            "::",
            "fd00::1",
            "fe80::1",
            "::ffff:127.0.0.1",
            "::ffff:192.168.0.1",
            "2001:db8::1",
        ] {
            assert!(!is_public(ip(s)), "{s}");
        }
    }

    #[test]
    fn adresses_ip_ecrites_en_clair() {
        let refused = [
            "http://127.0.0.1:8080/",
            "http://[::1]/",
            "http://0x7f.1/",
            "http://2130706433/",
            "http://10.0.0.1/",
        ];
        for s in refused {
            let e = check_url(&url(s), Scope::Public).unwrap_err();
            assert_eq!(e.code, ErrorCode::Blocked, "{s}");
            // Serveur interne déclaré par l'utilisateur : permis.
            assert!(check_url(&url(s), Scope::LocalNetwork).is_ok(), "{s}");
        }
        for s in ["https://exemple.fr/", "https://1.1.1.1/", "http://localhost/"] {
            // `localhost` est un nom : il est refusé à la résolution, pas ici.
            assert!(check_url(&url(s), Scope::Public).is_ok(), "{s}");
        }
    }

    #[test]
    fn protocoles_et_adresses_illisibles() {
        for s in ["file:///etc/passwd", "ftp://exemple.fr/", "mailto:a@b.fr"] {
            assert_eq!(
                check_url(&url(s), Scope::LocalNetwork).unwrap_err().code,
                ErrorCode::InvalidUrl,
                "{s}"
            );
        }
        assert_eq!(
            parse_url("pas une adresse", Scope::Public).unwrap_err().code,
            ErrorCode::InvalidUrl
        );
        assert_eq!(
            parse_url(" https://exemple.fr/a ", Scope::Public).unwrap().as_str(),
            "https://exemple.fr/a"
        );
    }

    #[test]
    fn redirections_reverifiees() {
        let public = url("https://exemple.fr/");
        assert!(redirect_allowed(&public, 1, 5, Scope::Public).is_ok());
        assert!(redirect_allowed(&public, 5, 5, Scope::Public).is_ok());
        assert_eq!(
            redirect_allowed(&public, 6, 5, Scope::Public).unwrap_err().code,
            ErrorCode::Api
        );
        let metadata = url("http://169.254.169.254/latest/meta-data/");
        assert_eq!(
            redirect_allowed(&metadata, 1, 5, Scope::Public).unwrap_err().code,
            ErrorCode::Blocked
        );
        assert!(redirect_allowed(&metadata, 1, 5, Scope::LocalNetwork).is_ok());
    }

    #[tokio::test]
    async fn localhost_n_est_pas_resolu() {
        let result = PublicResolver.resolve(Name::from_str("localhost").unwrap()).await;
        let error = result.err().expect("localhost refusé");
        assert!(error.is::<BlockedAddress>());
    }
}
