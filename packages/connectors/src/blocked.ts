// Détail d'une erreur `blocked` (protection contre la SSRF de `bestiaire-net`, docs/KIT.md) :
// adresses obtenues pour l'hôte refusé et leur catégorie, à traduire par l'application.

/** Catégorie d'une adresse refusée (`bestiaire_net::ssrf::AddressCategory::code`). */
export type BlockedCategory =
  /** L'ordinateur lui-même (`127.0.0.0/8`, `::1`). */
  | 'loopback'
  /** Réseau privé (RFC 1918). */
  | 'private'
  /** Lien local, dont les métadonnées des hébergeurs (`169.254.0.0/16`, `fe80::/10`). */
  | 'link-local'
  /** Espace partagé (CGNAT, `100.64.0.0/10`), courant derrière un VPN ou un proxy d'entreprise. */
  | 'shared'
  /** Bancs d'essai (`198.18.0.0/15`), « faux DNS » de certains proxys d'entreprise. */
  | 'benchmark'
  /** Adresse locale unique IPv6 (`fc00::/7`). */
  | 'unique-local'
  /** Non routable ou réservée (diffusion, documentation, `240.0.0.0/4`…). */
  | 'reserved';

/** Toutes les catégories, dans l'ordre du Rust (pour vérifier qu'une application les traduit). */
export const BLOCKED_CATEGORIES: readonly BlockedCategory[] = [
  'loopback',
  'private',
  'link-local',
  'shared',
  'benchmark',
  'unique-local',
  'reserved',
];

/** Adresse refusée et sa catégorie. */
export interface BlockedAddress {
  ip: string;
  category: BlockedCategory;
}

const KNOWN = new Set<string>(BLOCKED_CATEGORIES);
const PART = /^([0-9A-Fa-f.:]+)\s+([a-z][a-z-]*)$/;

/**
 * Adresses d'une erreur `blocked` : `198.18.0.12 benchmark; 10.1.2.3 private` →
 * `[{ ip: '198.18.0.12', category: 'benchmark' }, { ip: '10.1.2.3', category: 'private' }]`.
 * Une catégorie inconnue (ajoutée au kit après l'application) devient `reserved`. Rend `[]` si
 * le détail est absent ou d'une autre forme (ancienne version du kit, résolution vide).
 */
export function parseBlockedAddresses(detail: string | null | undefined): BlockedAddress[] {
  if (!detail?.trim()) return [];
  const addresses: BlockedAddress[] = [];
  for (const part of detail.split(';')) {
    const match = PART.exec(part.trim());
    const ip = match?.[1];
    const code = match?.[2];
    if (!ip || !code || !/[.:]/.test(ip)) return [];
    const category = KNOWN.has(code) ? (code as BlockedCategory) : 'reserved';
    addresses.push({ ip, category });
  }
  return addresses;
}
