/**
 * Markdown réduit des notes de version : titres, listes (sur deux niveaux), paragraphes, et
 * dans le texte **gras**, `code` et liens (réduits à leur texte). Analysé en données, puis
 * rendu en éléments React par src/components/NotesVersion.tsx : jamais de HTML injecté.
 */

export type Morceau = { type: 'texte' | 'gras' | 'code'; texte: string };

export interface ElementListe {
  texte: Morceau[];
  enfants: ElementListe[];
}

export type Bloc =
  | { type: 'titre'; niveau: number; texte: Morceau[] }
  | { type: 'liste'; elements: ElementListe[] }
  | { type: 'paragraphe'; texte: Morceau[] };

/** Découpe une ligne en texte, gras et code. */
export function analyserLigne(ligne: string): Morceau[] {
  const sansLiens = ligne.replace(/!?\[([^\]]*)\]\([^)]*\)/g, '$1');
  const morceaux: Morceau[] = [];
  const motif = /\*\*([^*]+)\*\*|__([^_]+)__|`([^`]+)`/g;
  let position = 0;
  for (const trouve of sansLiens.matchAll(motif)) {
    if (trouve.index > position)
      morceaux.push({ type: 'texte', texte: sansLiens.slice(position, trouve.index) });
    if (trouve[3] !== undefined) morceaux.push({ type: 'code', texte: trouve[3] });
    else morceaux.push({ type: 'gras', texte: trouve[1] ?? trouve[2] });
    position = trouve.index + trouve[0].length;
  }
  if (position < sansLiens.length)
    morceaux.push({ type: 'texte', texte: sansLiens.slice(position) });
  return morceaux;
}

const PUCE = /^(\s*)(?:[-*+]|\d+[.)])\s+(.*)$/;

export function analyserMarkdown(texte: string): Bloc[] {
  const blocs: Bloc[] = [];
  let paragraphe: string[] = [];
  let liste: Extract<Bloc, { type: 'liste' }> | null = null;
  let retraitRacine = 0;

  const fermerParagraphe = () => {
    if (paragraphe.length)
      blocs.push({ type: 'paragraphe', texte: analyserLigne(paragraphe.join(' ')) });
    paragraphe = [];
  };

  for (const brute of texte.replace(/\r\n?/g, '\n').split('\n')) {
    const ligne = brute.replace(/\s+$/, '');
    if (!ligne.trim()) {
      fermerParagraphe();
      liste = null;
      continue;
    }

    const titre = /^\s*(#{1,6})\s+(.*)$/.exec(ligne);
    if (titre) {
      fermerParagraphe();
      liste = null;
      blocs.push({ type: 'titre', niveau: titre[1].length, texte: analyserLigne(titre[2]) });
      continue;
    }

    const puce = PUCE.exec(ligne);
    if (puce) {
      fermerParagraphe();
      const retrait = puce[1].length;
      const element: ElementListe = { texte: analyserLigne(puce[2]), enfants: [] };
      if (!liste) {
        liste = { type: 'liste', elements: [] };
        blocs.push(liste);
        retraitRacine = retrait;
      }
      const parent = liste.elements[liste.elements.length - 1];
      if (retrait >= retraitRacine + 2 && parent) parent.enfants.push(element);
      else liste.elements.push(element);
      continue;
    }

    // Suite d'un élément de liste sur la ligne suivante (texte en retrait).
    if (liste && /^\s{2,}/.test(ligne)) {
      const dernier = liste.elements[liste.elements.length - 1];
      const cible = dernier.enfants[dernier.enfants.length - 1] ?? dernier;
      cible.texte.push({ type: 'texte', texte: ' ' }, ...analyserLigne(ligne.trim()));
      continue;
    }

    liste = null;
    paragraphe.push(ligne.trim());
  }
  fermerParagraphe();
  return blocs;
}
