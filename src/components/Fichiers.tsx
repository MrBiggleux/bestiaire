import { Check, Copy, Download } from 'lucide-react';
import { useEffect, useState } from 'react';
import {
  NOMS_SYSTEMES,
  formaterTaille,
  libelleFichier,
  parSysteme,
  urlFichier,
  type Fichier,
} from '../lib/telechargements';
import { useLocale, useT } from '../i18n';
import { IconeSysteme } from './IconeSysteme';

/** Copie l'empreinte SHA-256 d'un fichier, avec une confirmation passagère. */
function Empreinte({ sha256 }: { sha256: string }) {
  const t = useT();
  const [copie, setCopie] = useState(false);

  useEffect(() => {
    if (!copie) return;
    const minuterie = window.setTimeout(() => setCopie(false), 1600);
    return () => window.clearTimeout(minuterie);
  }, [copie]);

  const copier = async () => {
    try {
      await navigator.clipboard.writeText(sha256);
      setCopie(true);
    } catch {
      // Presse-papiers refusé (page non sécurisée…) : l'empreinte reste lisible au survol.
    }
  };

  return (
    <button
      type="button"
      className="empreinte"
      onClick={copier}
      title={`SHA-256 : ${sha256}`}
      aria-label={copie ? t('telechargement.copiee') : t('telechargement.copier')}
    >
      {copie ? <Check size={14} aria-hidden /> : <Copy size={14} aria-hidden />}
      <code>{copie ? t('telechargement.copieeCourt') : `${sha256.slice(0, 10)}…`}</code>
    </button>
  );
}

function LigneFichier({ fichier }: { fichier: Fichier }) {
  const t = useT();
  const locale = useLocale();
  return (
    <li className="ligne-fichier">
      <a className="ligne-fichier-lien" href={urlFichier(fichier)} download>
        <Download size={16} aria-hidden />
        <span className="ligne-fichier-texte">
          <span className="ligne-fichier-libelle">{libelleFichier(fichier, t)}</span>
          <span className="ligne-fichier-nom">{fichier.nom}</span>
        </span>
        <span className="ligne-fichier-taille">{formaterTaille(fichier.taille, locale, t)}</span>
      </a>
      <Empreinte sha256={fichier.sha256} />
    </li>
  );
}

/** Tous les fichiers d'une version, rangés par système. */
export function ListeFichiers({ fichiers }: { fichiers: Fichier[] }) {
  const t = useT();
  const { groupes, autres } = parSysteme(fichiers);
  return (
    <div className="liste-fichiers">
      {groupes.map(({ systeme, fichiers: liste }) => (
        <section key={systeme} className="groupe-fichiers">
          <h4>
            <IconeSysteme systeme={systeme} taille={16} />
            {NOMS_SYSTEMES[systeme]}
          </h4>
          <ul>
            {liste.map((f) => (
              <LigneFichier key={f.chemin} fichier={f} />
            ))}
          </ul>
        </section>
      ))}
      {autres.length > 0 && (
        <section className="groupe-fichiers">
          <h4>{t('telechargement.autresFichiers')}</h4>
          <ul>
            {autres.map((f) => (
              <LigneFichier key={f.chemin} fichier={f} />
            ))}
          </ul>
        </section>
      )}
    </div>
  );
}

/**
 * Notes de version (notes.md) : un Markdown réduit, titres, listes et paragraphes, rendu en
 * éléments React (jamais de HTML injecté).
 */
export function NotesVersion({ texte }: { texte: string }) {
  const blocs: { type: 'titre' | 'liste' | 'paragraphe'; lignes: string[] }[] = [];
  for (const brute of texte.split('\n')) {
    const ligne = brute.trim();
    const dernier = blocs[blocs.length - 1];
    if (!ligne) {
      blocs.push({ type: 'paragraphe', lignes: [] });
    } else if (/^#{1,6}\s/.test(ligne)) {
      blocs.push({ type: 'titre', lignes: [ligne.replace(/^#+\s*/, '')] });
    } else if (/^[-*]\s/.test(ligne)) {
      const element = ligne.replace(/^[-*]\s*/, '');
      if (dernier?.type === 'liste') dernier.lignes.push(element);
      else blocs.push({ type: 'liste', lignes: [element] });
    } else if (dernier?.type === 'paragraphe') {
      dernier.lignes.push(ligne);
    } else {
      blocs.push({ type: 'paragraphe', lignes: [ligne] });
    }
  }
  return (
    <div className="notes-version">
      {blocs
        .filter((b) => b.lignes.length > 0)
        .map((bloc, i) => {
          if (bloc.type === 'titre') return <h5 key={i}>{texteSimple(bloc.lignes[0])}</h5>;
          if (bloc.type === 'liste')
            return (
              <ul key={i}>
                {bloc.lignes.map((l, j) => (
                  <li key={j}>{texteSimple(l)}</li>
                ))}
              </ul>
            );
          return <p key={i}>{texteSimple(bloc.lignes.join(' '))}</p>;
        })}
    </div>
  );
}

/**
 * Retire le balisage en ligne le plus courant (**gras**, `code`, liens) et les références de
 * commits que release-please ajoute à chaque ligne (`([5f40059](…/commit/…))`).
 */
function texteSimple(texte: string) {
  return texte
    .replace(/\s*\(\[[0-9a-f]{7,40}\]\([^)]+\)\)/g, '')
    .replace(/\*\*([^*]+)\*\*/g, '$1')
    .replace(/`([^`]+)`/g, '$1')
    .replace(/\[([^\]]+)\]\([^)]+\)/g, '$1');
}
