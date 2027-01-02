/**
 * Reprises des requêtes vers l'API de GitHub : quelles réponses méritent un nouvel essai, et
 * après quelle attente. Module sans entrée-sortie, partagé par scripts/recuperer-releases.mjs
 * et ses tests.
 *
 * Une erreur passagère (limite de débit, panne du service, coupure du réseau) ne doit pas
 * faire publier le site sans une application : la requête est reprise quelques fois, puis
 * l'échec remonte (voir `lectureEchouee`).
 */

/** Essais par requête, le premier compris. */
export const TENTATIVES = 4;

/** Première attente, doublée à chaque essai (2 s, 4 s, 8 s). */
const ATTENTE_DE_BASE = 2_000;

/** Au-delà, on n'attend pas : une limite levée dans une heure ne se règle pas en réessayant. */
const ATTENTE_MAX = 60_000;

/**
 * Réponse qui peut réussir à l'essai suivant : 429 et 403 (limites de débit de GitHub, qui
 * répond 403 à la limite secondaire), 5xx (panne du service). Un 401 (jeton expiré) ou un 404
 * (dépôt introuvable, jeton sans accès) ne changera pas.
 */
export function estPassagere(statut) {
  return statut === 403 || statut === 429 || (statut >= 500 && statut <= 599);
}

/**
 * Attente demandée par le serveur, en millisecondes, ou `null` : `retry-after` (secondes ou
 * date HTTP), sinon l'heure de remise à zéro de la limite de débit quand elle est épuisée
 * (`x-ratelimit-remaining: 0`, `x-ratelimit-reset` en secondes depuis 1970). `entetes` : ceux
 * d'une réponse `fetch` (`get(nom)`).
 */
export function attenteDemandee(entetes, maintenant = Date.now()) {
  const lire = (nom) => entetes?.get?.(nom)?.trim() || null;
  const apres = lire('retry-after');
  if (apres !== null) {
    if (/^\d+$/.test(apres)) return Number(apres) * 1000;
    const date = Date.parse(apres);
    if (Number.isFinite(date)) return Math.max(0, date - maintenant);
  }
  const remise = lire('x-ratelimit-reset');
  if (lire('x-ratelimit-remaining') === '0' && remise !== null && /^\d+$/.test(remise))
    return Math.max(0, Number(remise) * 1000 - maintenant);
  return null;
}

/**
 * Attente avant l'essai suivant, en millisecondes, ou `null` s'il ne faut pas réessayer.
 * `statut` : celui de la réponse, `undefined` pour une erreur de réseau (aucune réponse) ;
 * `attente` : celle que demande le serveur (`attenteDemandee`) ; `tentative` : le nombre
 * d'essais déjà faits (1 après le premier).
 */
export function delaiDeReprise(
  { statut, attente = null },
  tentative,
  { tentatives = TENTATIVES, base = ATTENTE_DE_BASE, plafond = ATTENTE_MAX } = {},
) {
  if (tentative >= tentatives) return null;
  if (statut !== undefined && !estPassagere(statut)) return null;
  const recul = Math.min(base * 2 ** (tentative - 1), plafond);
  if (attente === null) return recul;
  // Jamais plus tôt que ce que demande le serveur ; trop tard, autant échouer tout de suite.
  return attente > plafond ? null : Math.max(attente, recul);
}

/**
 * La récupération a-t-elle échoué ? En intégration continue (`ci`), dès qu'un dépôt à lire ne
 * l'a pas été : le site serait publié sans cette application. En local, seulement si aucun
 * dépôt n'a pu être lu (les autres sont signalés, le travail continue).
 */
export function lectureEchouee({ aLire, illisibles, ci }) {
  if (illisibles <= 0) return false;
  return ci || illisibles >= aLire;
}

/** Variable d'environnement qui vaut « vrai » (`CI=true`, `CI=1` ; pas `CI=false` ni `CI=0`). */
export function estActivee(valeur) {
  const v = (valeur ?? '').trim().toLowerCase();
  return v !== '' && v !== '0' && v !== 'false' && v !== 'non' && v !== 'no';
}
