import { ChevronDown, Download, Hourglass } from 'lucide-react';
import { use, useMemo } from 'react';
import type { Application } from '../data/applications';
import { useLocale, useT } from '../i18n';
import {
  NOMS_SYSTEMES,
  chargerManifeste,
  derniereVersion,
  detecterSysteme,
  fichierRecommande,
  formaterDate,
  formaterTaille,
  libelleFichier,
  urlFichier,
  versionsDe,
} from '../lib/telechargements';
import { ListeFichiers } from './Fichiers';
import { IconeSysteme } from './IconeSysteme';
import { Lien } from './Lien';

/**
 * Bloc de téléchargement d'une application : le bon fichier pour le système du visiteur en
 * un clic, les autres systèmes et formats juste dessous.
 */
export function PanneauTelechargement({ app }: { app: Application }) {
  const t = useT();
  const locale = useLocale();
  // Astuce React : `use()` lit une promesse ; tant qu'elle n'est pas résolue, React affiche
  // le `fallback` du <Suspense> le plus proche (voir PageApplication).
  const manifeste = use(chargerManifeste());
  const version = derniereVersion(versionsDe(manifeste, app.id));
  const systeme = useMemo(() => detecterSysteme(navigator), []);

  if (!version) {
    return (
      <div className="panneau-telechargement panneau-attente">
        <Hourglass size={18} aria-hidden />
        <div>
          <strong>
            {app.statut === 'developpement'
              ? t('telechargement.enDeveloppement')
              : t('telechargement.bientot')}
          </strong>
          <p>
            {t('telechargement.aucune')}
            {app.statut === 'developpement' && ` ${t('telechargement.premiere')}`}
          </p>
        </div>
      </div>
    );
  }

  const recommande = systeme ? fichierRecommande(version.fichiers, systeme) : undefined;

  return (
    <div className="panneau-telechargement">
      {recommande && systeme ? (
        <a className="bouton bouton-principal bouton-grand" href={urlFichier(recommande)} download>
          <Download size={20} aria-hidden />
          <span>
            {t('telechargement.pour', { systeme: NOMS_SYSTEMES[systeme] })}
            <small>
              {libelleFichier(recommande, t)} · {formaterTaille(recommande.taille, locale, t)}
            </small>
          </span>
        </a>
      ) : (
        systeme && (
          <p className="panneau-absent">
            <IconeSysteme systeme={systeme} taille={16} />{' '}
            {t('telechargement.absent', { systeme: NOMS_SYSTEMES[systeme] })}
          </p>
        )
      )}
      <p className="panneau-version">
        {t('telechargement.version', {
          version: version.version,
          date: formaterDate(version.date, locale),
        })}{' '}
        · <Lien href={`#/telechargements/${app.id}`}>{t('telechargement.notesEtVersions')}</Lien>
      </p>
      <details className="panneau-autres" open={!recommande}>
        <summary>
          {t('telechargement.tousFormats')} <ChevronDown size={16} aria-hidden />
        </summary>
        <ListeFichiers fichiers={version.fichiers} />
      </details>
    </div>
  );
}
