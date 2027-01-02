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
//!
//! Un refus dit ce qui a été obtenu : l'erreur [`ErrorCode::Blocked`] porte l'hôte en sujet et,
//! en détail, chaque adresse refusée avec sa catégorie ([`AddressCategory`], forme décrite par
//! [`refused_detail`]). Un VPN ou un proxy d'entreprise (Zscaler, Netskope, Tailscale…) répond
//! souvent par une adresse de `100.64.0.0/10` ou de `198.18.0.0/15` : l'interface peut alors
//! le dire et proposer l'option « réseau local » du site.

use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, SocketAddr};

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

/// Catégorie d'une adresse non publique, rendue à l'interface par un code stable
/// ([`AddressCategory::code`]) qu'elle traduit.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AddressCategory {
    /// `loopback` : l'ordinateur lui-même (`127.0.0.0/8`, `::1`).
    Loopback,
    /// `private` : réseau privé (RFC 1918 : `10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`).
    Private,
    /// `link-local` : lien local, dont les métadonnées des hébergeurs (`169.254.0.0/16`,
    /// `fe80::/10`).
    LinkLocal,
    /// `shared` : espace d'adresses partagé (CGNAT, `100.64.0.0/10`, RFC 6598), courant derrière
    /// un VPN ou un proxy d'entreprise (Tailscale…).
    Shared,
    /// `benchmark` : plage des bancs d'essai (`198.18.0.0/15`, RFC 2544), souvent rendue par le
    /// « faux DNS » d'un proxy d'entreprise (Zscaler, Netskope…).
    Benchmark,
    /// `unique-local` : adresse locale unique IPv6 (`fc00::/7`).
    UniqueLocal,
    /// `reserved` : non routable ou réservée (adresse nulle, diffusion, multidiffusion,
    /// documentation, `0.0.0.0/8`, `192.0.0.0/24`, `240.0.0.0/4`, forme `::a.b.c.d`, Teredo
    /// `2001::/32`, NAT64 local `64:ff9b:1::/48`, ancien site local `fec0::/10`).
    Reserved,
}

impl AddressCategory {
    /// Toutes les catégories, dans l'ordre de la déclaration.
    pub const ALL: [Self; 7] = [
        Self::Loopback,
        Self::Private,
        Self::LinkLocal,
        Self::Shared,
        Self::Benchmark,
        Self::UniqueLocal,
        Self::Reserved,
    ];

    /// Code stable en kebab-case (`link-local`…), repris par `@bestiaire/connectors`.
    pub fn code(self) -> &'static str {
        match self {
            Self::Loopback => "loopback",
            Self::Private => "private",
            Self::LinkLocal => "link-local",
            Self::Shared => "shared",
            Self::Benchmark => "benchmark",
            Self::UniqueLocal => "unique-local",
            Self::Reserved => "reserved",
        }
    }
}

impl std::fmt::Display for AddressCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.code())
    }
}

/// Catégorie d'une adresse non publique ; `None` pour une adresse de l'internet public.
pub fn address_category(ip: IpAddr) -> Option<AddressCategory> {
    match ip {
        IpAddr::V4(ip) => category_v4(ip),
        IpAddr::V6(ip) => match ip.to_ipv4_mapped() {
            Some(v4) => category_v4(v4),
            None => category_v6(ip),
        },
    }
}

/// Vrai si l'adresse appartient à l'internet public.
pub fn is_public(ip: IpAddr) -> bool {
    address_category(ip).is_none()
}

fn category_v4(ip: Ipv4Addr) -> Option<AddressCategory> {
    let [a, b, c, _] = ip.octets();
    Some(if ip.is_loopback() {
        AddressCategory::Loopback
    } else if ip.is_private() {
        AddressCategory::Private
    } else if ip.is_link_local() {
        // 169.254.0.0/16, dont les métadonnées des hébergeurs
        AddressCategory::LinkLocal
    } else if a == 100 && (64..128).contains(&b) {
        // 100.64.0.0/10, partage d'adresses (CGNAT)
        AddressCategory::Shared
    } else if a == 198 && (b == 18 || b == 19) {
        // 198.18.0.0/15, bancs d'essai
        AddressCategory::Benchmark
    } else if ip.is_unspecified()
        || ip.is_broadcast()
        || ip.is_multicast()
        || ip.is_documentation()
        || a == 0 // 0.0.0.0/8
        || (a == 192 && b == 0 && c == 0) // 192.0.0.0/24, réservé IETF
        // 240.0.0.0/4, réservé
        || a >= 240
    {
        AddressCategory::Reserved
    } else {
        return None;
    })
}

fn category_v6(ip: Ipv6Addr) -> Option<AddressCategory> {
    let segments = ip.segments();
    let first = segments[0];
    // Plages qui portent une adresse IPv4 (traduction, tunnel) : classées d'après elle, sans quoi
    // `64:ff9b::7f00:1` joindrait 127.0.0.1 en passant pour publique. Une adresse IPv4 publique
    // reste publique : un réseau tout IPv6 ne joint l'internet IPv4 que par NAT64.
    if let Some(v4) = embedded_v4(ip) {
        return category_v4(v4);
    }
    Some(if ip.is_loopback() {
        AddressCategory::Loopback
    } else if (first & 0xfe00) == 0xfc00 {
        // fc00::/7, adresses locales uniques
        AddressCategory::UniqueLocal
    } else if (first & 0xffc0) == 0xfe80 {
        // fe80::/10, lien local
        AddressCategory::LinkLocal
    } else if ip.is_unspecified()
        || ip.is_multicast()
        || (first == 0x2001 && segments[1] == 0x0db8) // 2001:db8::/32, documentation
        || (first == 0x2001 && segments[1] == 0) // 2001::/32, tunnel Teredo
        || segments[..3] == [0x0064, 0xff9b, 0x0001] // 64:ff9b:1::/48, NAT64 d'usage local
        || (first & 0xffc0) == 0xfec0 // fec0::/10, ancien site local
        // ::a.b.c.d, ancienne forme compatible IPv4
        || segments[..6] == [0, 0, 0, 0, 0, 0]
    {
        AddressCategory::Reserved
    } else {
        return None;
    })
}

/// Adresse IPv4 portée par une adresse IPv6 de traduction ou de tunnel : NAT64
/// (`64:ff9b::/96`, RFC 6052, les 32 derniers bits) et 6to4 (`2002::/16`, RFC 3056, les 32 bits
/// qui suivent le préfixe).
fn embedded_v4(ip: Ipv6Addr) -> Option<Ipv4Addr> {
    let s = ip.segments();
    let v4 = |high: u16, low: u16| Ipv4Addr::from((u32::from(high) << 16) | u32::from(low));
    if s[..6] == [0x0064, 0xff9b, 0, 0, 0, 0] {
        Some(v4(s[6], s[7]))
    } else if s[0] == 0x2002 {
        Some(v4(s[1], s[2]))
    } else {
        None
    }
}

/// Vrai si l'hôte de `url` désigne l'ordinateur ou le réseau local, d'après son écriture seule
/// (aucune résolution DNS) : adresse IP de bouclage, privée, de lien local ou locale unique ;
/// `localhost` ; nom sans point (`serveur-ia`) ; nom en `.localhost`, `.local`, `.lan`,
/// `.internal` ou `.home.arpa`. Pour les règles « rien ne quitte le réseau local » (règle
/// `local` de `bestiaire-ai`) : tout le reste est tenu pour extérieur, y compris l'espace
/// partagé `100.64.0.0/10` et les adresses IPv6 de traduction ou de tunnel.
pub fn is_local_host(url: &Url) -> bool {
    let local = |category| {
        matches!(
            category,
            Some(
                AddressCategory::Loopback
                    | AddressCategory::Private
                    | AddressCategory::LinkLocal
                    | AddressCategory::UniqueLocal
            )
        )
    };
    match url.host() {
        Some(Host::Ipv4(ip)) => local(category_v4(ip)),
        Some(Host::Ipv6(ip)) => match ip.to_ipv4_mapped() {
            Some(v4) => local(category_v4(v4)),
            None => embedded_v4(ip).is_none() && local(category_v6(ip)),
        },
        Some(Host::Domain(name)) => {
            let name = name.strip_suffix('.').unwrap_or(name).to_ascii_lowercase();
            !name.is_empty()
                && (!name.contains('.')
                    || [".localhost", ".local", ".lan", ".internal", ".home.arpa"]
                        .iter()
                        .any(|suffix| name.ends_with(suffix)))
        }
        None => false,
    }
}

/// Adresse refusée et sa catégorie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct RefusedAddress {
    pub ip: IpAddr,
    pub category: AddressCategory,
}

impl RefusedAddress {
    /// L'adresse et sa catégorie si elle n'est pas publique.
    pub fn of(ip: IpAddr) -> Option<Self> {
        address_category(ip).map(|category| Self { ip, category })
    }
}

impl std::fmt::Display for RefusedAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} {}", self.ip, self.category)
    }
}

/// Détail d'une erreur [`ErrorCode::Blocked`] : `198.18.0.12 benchmark; 10.1.2.3 private`.
/// Chaque adresse suivie d'une espace et du code de sa catégorie ([`AddressCategory::code`]),
/// séparées par `; ` (une adresse IPv6 contient des `:` mais jamais d'espace ni de `;`).
pub fn refused_detail(addresses: &[RefusedAddress]) -> String {
    addresses.iter().map(ToString::to_string).collect::<Vec<_>>().join("; ")
}

/// Erreur [`ErrorCode::Blocked`] : hôte en sujet, adresses refusées en détail.
pub fn blocked_error(host: &str, addresses: &[RefusedAddress]) -> Error {
    Error::new(ErrorCode::Blocked)
        .subject(host)
        .detail(refused_detail(addresses))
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
    match RefusedAddress::of(ip) {
        Some(refused) if scope == Scope::Public => Err(blocked_error(&ip.to_string(), &[refused])),
        _ => Ok(()),
    }
}

/// Lit et vérifie une adresse saisie ou reçue ([`check_url`]).
pub fn parse_url(text: &str, scope: Scope) -> Result<Url> {
    let url = Url::parse(text.trim()).map_err(|e| Error::new(ErrorCode::InvalidUrl).detail(e))?;
    check_url(&url, scope)?;
    Ok(url)
}

/// Refus d'une adresse non publique, glissé dans les erreurs de reqwest (résolution,
/// redirection) pour que [`crate::net_error`] le reconnaisse et en tire l'erreur codée
/// ([`BlockedAddress::to_error`]).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BlockedAddress {
    /// Nom ou adresse demandé.
    pub host: String,
    /// Adresses obtenues, toutes refusées (vide si la résolution n'a rien rendu).
    pub addresses: Vec<RefusedAddress>,
}

impl BlockedAddress {
    /// Erreur codée : hôte en sujet, adresses refusées en détail ([`refused_detail`]).
    pub fn to_error(&self) -> Error {
        blocked_error(&self.host, &self.addresses)
    }
}

impl std::fmt::Display for BlockedAddress {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "blocked address: {}", self.host)?;
        if !self.addresses.is_empty() {
            write!(f, " ({})", refused_detail(&self.addresses))?;
        }
        Ok(())
    }
}

impl std::error::Error for BlockedAddress {}

/// Refus de ce module dans la chaîne des causes d'une erreur de reqwest.
pub(crate) fn blocked_cause(e: &reqwest::Error) -> Option<&BlockedAddress> {
    let mut source: Option<&(dyn std::error::Error + 'static)> = Some(e);
    while let Some(cause) = source {
        if let Some(blocked) = cause.downcast_ref::<BlockedAddress>() {
            return Some(blocked);
        }
        source = cause.source();
    }
    None
}

/// Vrai si l'erreur de reqwest vient d'un refus de ce module.
pub(crate) fn is_blocked(e: &reqwest::Error) -> bool {
    blocked_cause(e).is_some()
}

/// Adresses d'un nom résolu : les publiques seulement, ou le refus si aucune ne l'est (chaque
/// adresse refusée une seule fois, dans l'ordre de la résolution). Fonction pure, sans DNS.
pub fn keep_public(
    host: &str,
    resolved: impl IntoIterator<Item = SocketAddr>,
) -> std::result::Result<Vec<SocketAddr>, BlockedAddress> {
    let mut public = Vec::new();
    let mut refused: Vec<RefusedAddress> = Vec::new();
    for addr in resolved {
        match RefusedAddress::of(addr.ip()) {
            None => public.push(addr),
            Some(r) if !refused.contains(&r) => refused.push(r),
            Some(_) => {}
        }
    }
    if public.is_empty() {
        Err(BlockedAddress {
            host: host.to_owned(),
            addresses: refused,
        })
    } else {
        Ok(public)
    }
}

/// Résolveur DNS qui ne garde que les adresses publiques.
#[derive(Debug, Default, Clone, Copy)]
pub struct PublicResolver;

impl Resolve for PublicResolver {
    fn resolve(&self, name: Name) -> Resolving {
        let host = name.as_str().to_owned();
        Box::pin(async move {
            let resolved = tokio::net::lookup_host((host.as_str(), 0)).await?;
            match keep_public(&host, resolved) {
                Ok(addrs) => Ok(Box::new(addrs.into_iter()) as Addrs),
                Err(blocked) => Err(Box::new(blocked) as Box<dyn std::error::Error + Send + Sync>),
            }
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
                let url = attempt.url();
                let host = url.host_str().unwrap_or_default().to_owned();
                let addresses = literal_ip(url).and_then(RefusedAddress::of).into_iter().collect();
                attempt.error(BlockedAddress { host, addresses })
            }
            Err(e) => attempt.error(e),
        }
    })
}

/// Adresse IP écrite en clair dans l'adresse, s'il y en a une.
fn literal_ip(url: &Url) -> Option<IpAddr> {
    match url.host()? {
        Host::Ipv4(ip) => Some(IpAddr::V4(ip)),
        Host::Ipv6(ip) => Some(IpAddr::V6(ip)),
        Host::Domain(_) => None,
    }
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
        for s in [
            "1.1.1.1",
            "93.184.216.34",
            "2606:4700:4700::1111",
            "100.128.0.1",
            // Adresse IPv4 publique derrière un NAT64 ou un tunnel 6to4 : toujours publique.
            "64:ff9b::808:808",
            "2002:808:808::1",
            // `2001:…` hors de la plage de Teredo.
            "2001:4860:4860::8888",
        ] {
            assert!(is_public(ip(s)), "{s}");
        }
    }

    #[test]
    fn adresses_ipv4_portees_par_une_adresse_ipv6() {
        for (s, category) in [
            // NAT64 : classée comme l'adresse IPv4 des 32 derniers bits.
            ("64:ff9b::7f00:1", AddressCategory::Loopback),
            ("64:ff9b::a01:203", AddressCategory::Private),
            ("64:ff9b::a9fe:a9fe", AddressCategory::LinkLocal),
            // 6to4 : l'adresse IPv4 suit le préfixe.
            ("2002:7f00:1::1", AddressCategory::Loopback),
            ("2002:c0a8:101::1", AddressCategory::Private),
            // Sans adresse IPv4 à juger : réservées.
            ("64:ff9b:1::7f00:1", AddressCategory::Reserved),
            ("64:ff9b:1:ffff::808:808", AddressCategory::Reserved),
            ("2001:0:4136:e378:8000:63bf:3fff:fdd2", AddressCategory::Reserved),
            ("fec0::1", AddressCategory::Reserved),
            ("feff::1", AddressCategory::Reserved),
        ] {
            assert_eq!(address_category(ip(s)), Some(category), "{s}");
        }
        let e = check_url(&url("http://[64:ff9b::7f00:1]:8080/"), Scope::Public).unwrap_err();
        assert_eq!(e.code, ErrorCode::Blocked);
        assert_eq!(e.detail.as_deref(), Some("64:ff9b::7f00:1 loopback"));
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
    fn hotes_locaux_d_apres_leur_ecriture() {
        for s in [
            "http://localhost:11434/v1",
            "http://LOCALHOST./v1",
            "http://ollama.localhost/",
            "http://127.0.0.1:1234/v1",
            "http://2130706433/",
            "http://[::1]:8080/",
            "http://[::ffff:127.0.0.1]/",
            "http://192.168.1.20/",
            "https://10.0.0.5/v1",
            "http://169.254.10.1/",
            "http://[fd12:3456::1]/",
            "http://[fe80::1]/",
            "http://serveur-ia:8000/v1",
            "http://gpu.local/",
            "http://gpu.lan/",
            "https://llm.corp.internal/v1",
            "http://nas.home.arpa/",
        ] {
            assert!(is_local_host(&url(s)), "{s}");
        }
        for s in [
            "https://relay.example.com/v1",
            "https://localhost.example.com/v1",
            "https://example.com./v1",
            "http://localhost@example.com/v1",
            "http://8.8.8.8/",
            "http://100.64.0.1/",
            "http://0.0.0.0:1234/",
            "http://[2606:4700:4700::1111]/",
            "http://[64:ff9b::7f00:1]/",
            "http://[2002:7f00:1::1]/",
            "http://evil.internal.example.com/",
            "data:text/plain,localhost",
        ] {
            assert!(!is_local_host(&url(s)), "{s}");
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
        let blocked = error.downcast_ref::<BlockedAddress>().expect("refus de ce module");
        assert_eq!(blocked.host, "localhost");
        assert!(
            blocked
                .addresses
                .iter()
                .all(|a| a.category == AddressCategory::Loopback),
            "{blocked}"
        );
    }

    #[test]
    fn categories_des_adresses() {
        use AddressCategory::*;
        let cases = [
            ("127.0.0.1", Loopback),
            ("127.255.0.9", Loopback),
            ("::1", Loopback),
            ("::ffff:127.0.0.1", Loopback),
            ("10.1.2.3", Private),
            ("172.16.0.1", Private),
            ("172.31.255.254", Private),
            ("192.168.1.1", Private),
            ("::ffff:192.168.0.1", Private),
            ("169.254.169.254", LinkLocal),
            ("fe80::1", LinkLocal),
            ("100.64.0.1", Shared),
            ("100.127.255.254", Shared),
            ("198.18.0.12", Benchmark),
            ("198.19.255.1", Benchmark),
            ("fd00::1", UniqueLocal),
            ("fc12::3", UniqueLocal),
            ("0.0.0.0", Reserved),
            ("0.1.2.3", Reserved),
            ("255.255.255.255", Reserved),
            ("224.0.0.1", Reserved),
            ("192.0.0.8", Reserved),
            ("192.0.2.1", Reserved),
            ("240.0.0.1", Reserved),
            ("::", Reserved),
            ("ff02::1", Reserved),
            ("2001:db8::1", Reserved),
            ("::10.0.0.1", Reserved),
        ];
        for (s, category) in cases {
            assert_eq!(address_category(ip(s)), Some(category), "{s}");
            assert!(!is_public(ip(s)), "{s}");
        }
        for s in [
            "1.1.1.1",
            "100.63.255.255",
            "100.128.0.1",
            "198.17.0.1",
            "198.20.0.1",
            "2606:4700::1",
        ] {
            assert_eq!(address_category(ip(s)), None, "{s}");
        }
    }

    #[test]
    fn codes_des_categories() {
        let codes: Vec<_> = AddressCategory::ALL.iter().map(|c| c.code()).collect();
        assert_eq!(
            codes,
            [
                "loopback",
                "private",
                "link-local",
                "shared",
                "benchmark",
                "unique-local",
                "reserved"
            ]
        );
        // Codes en kebab-case, sans espace ni `;` : lisibles dans le détail.
        for code in codes {
            assert!(code.chars().all(|c| c.is_ascii_lowercase() || c == '-'), "{code}");
        }
    }

    fn addr(s: &str) -> SocketAddr {
        SocketAddr::new(ip(s), 0)
    }

    #[test]
    fn resolution_filtree_sans_dns() {
        // Une adresse publique suffit : seules les publiques sont gardées.
        let kept = keep_public("mixte.exemple", [addr("10.0.0.1"), addr("93.184.216.34")]).unwrap();
        assert_eq!(kept, [addr("93.184.216.34")]);

        // Proxy d'entreprise à « faux DNS » : tout est refusé, chaque adresse dite une fois.
        let blocked = keep_public(
            "clarivate.atlassian.net",
            [
                addr("198.18.0.12"),
                addr("10.1.2.3"),
                addr("198.18.0.12"),
                addr("fd00::1"),
            ],
        )
        .unwrap_err();
        assert_eq!(blocked.host, "clarivate.atlassian.net");
        assert_eq!(
            blocked.to_string(),
            "blocked address: clarivate.atlassian.net (198.18.0.12 benchmark; 10.1.2.3 private; fd00::1 unique-local)"
        );
        let error = blocked.to_error();
        assert_eq!(error.code, ErrorCode::Blocked);
        assert_eq!(error.subject.as_deref(), Some("clarivate.atlassian.net"));
        assert_eq!(
            error.detail.as_deref(),
            Some("198.18.0.12 benchmark; 10.1.2.3 private; fd00::1 unique-local")
        );

        // Résolution vide : refusée, sans détail.
        let empty = keep_public("vide.exemple", []).unwrap_err();
        assert!(empty.addresses.is_empty());
        assert_eq!(empty.to_error().detail, None);
    }

    #[test]
    fn detail_des_adresses_ip_en_clair() {
        let e = check_url(&url("http://100.64.1.2/"), Scope::Public).unwrap_err();
        assert_eq!(e.subject.as_deref(), Some("100.64.1.2"));
        assert_eq!(e.detail.as_deref(), Some("100.64.1.2 shared"));
        let e = check_url(&url("http://[fe80::1]:8080/"), Scope::Public).unwrap_err();
        assert_eq!(e.subject.as_deref(), Some("fe80::1"));
        assert_eq!(e.detail.as_deref(), Some("fe80::1 link-local"));
        let e = check_url(&url("http://2130706433/"), Scope::Public).unwrap_err();
        assert_eq!(e.detail.as_deref(), Some("127.0.0.1 loopback"));
        let e = redirect_allowed(&url("http://169.254.169.254/latest/"), 1, 5, Scope::Public).unwrap_err();
        assert_eq!(e.detail.as_deref(), Some("169.254.169.254 link-local"));
    }
}
