/** Plage `[début, fin)` en unités UTF-16 (indices des chaînes JavaScript). */
export type Range16 = [number, number];

/**
 * Autre lien d'un texte que ses emplacements (clé de ticket `SHOP-142`, référence `#12`) :
 * plage `[start, end)` en UTF-16, trouvée par l'application, et ce qu'elle en fait au clic.
 */
export interface TextLink {
  start: number;
  end: number;
  /** Cible opaque pour le kit (identifiant, adresse) : rendue à `onLinkClick`. */
  target: string;
  /** Infobulle (texte traduit par l'application). */
  title?: string;
}
