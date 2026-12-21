import { ChevronDown, Hourglass, ScrollText, ShieldCheck } from 'lucide-react';
import { Suspense, use, useEffect, useMemo } from 'react';
import { ListeFichiers } from '../components/Fichiers';
import { NotesVersion } from '../components/NotesVersion';
import { IconeApp } from '../components/IconeApp';
import { IconeSysteme } from '../components/IconeSysteme';
import { Lien } from '../components/Lien';
import type { Application } from '../data/applications';
import { useCatalogue, useLangue, useLocale, useT } from '../i18n';
import {
  NOMS_SYSTEMES,
  chargerManifeste,
  derniereVersion,
  detecterSysteme,
  formaterDate,
  notesDans,
  versionsDe,
  type Manifeste,
  type VersionPubliee,
} from '../lib/telechargements';

export function Telechargements({ cible }: { cible?: string }) {
  const t = useT();
  const systeme = useMemo(() => detecterSysteme(navigator), []);
  const fichier = t('pageTelechargements.fichierExemple');

  return (
    <div className="page-telechargements">
      <header className="tele-tete">
        <p className="surtitre">{t('pageTelechargements.surtitre')}</p>
        <h1>{t('pageTelechargements.titre')}</h1>
        <p>{t('pageTelechargements.intro')}</p>
        {systeme && (
          <p className="puce-systeme">
            <IconeSysteme systeme={systeme} taille={16} />
            {t('pageTelechargements.systemeDetecte', { systeme: NOMS_SYSTEMES[systeme] })}
          </p>
        )}
      </header>

      <Suspense
        fallback={<div className="tele-chargement">{t('pageTelechargements.chargement')}</div>}
      >
        <ListeApplications cible={cible} />
      </Suspense>

      <div className="tele-infos">
        <section className="encart">
          <h2>
            <ShieldCheck size={20} aria-hidden /> {t('pageTelechargements.verifierTitre')}
          </h2>
          <p>{t('pageTelechargements.verifierTexte')}</p>
          <dl>
            <dt>Windows (PowerShell)</dt>
            <dd>
              <code>Get-FileHash .\{fichier}.exe -Algorithm SHA256</code>
            </dd>
            <dt>macOS</dt>
            <dd>
              <code>shasum -a 256 {fichier}.dmg</code>
            </dd>
            <dt>Linux</dt>
            <dd>
              <code>sha256sum {fichier}.AppImage</code>
            </dd>
          </dl>
        </section>
        <section className="encart">
          <h2>{t('pageTelechargements.configurationTitre')}</h2>
          <ul className="configuration">
            <li>
              <IconeSysteme systeme="windows" /> <strong>Windows</strong>{' '}
              {t('pageTelechargements.configWindows')}
            </li>
            <li>
              <IconeSysteme systeme="macos" /> <strong>macOS</strong>{' '}
              {t('pageTelechargements.configMacos')}
            </li>
            <li>
              <IconeSysteme systeme="linux" /> <strong>Linux</strong>{' '}
              {t('pageTelechargements.configLinux')}
            </li>
          </ul>
        </section>
      </div>
    </div>
  );
}

function ListeApplications({ cible }: { cible?: string }) {
  const manifeste = use(chargerManifeste());
  const applications = useCatalogue();

  // Arrivée depuis « notes et versions précédentes » : défiler jusqu'à l'application.
  useEffect(() => {
    if (!cible) return;
    document.getElementById(`app-${cible}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }, [cible]);

  return (
    <div className="tele-apps">
      {applications.map((app) => (
        <BlocApplication key={app.id} app={app} manifeste={manifeste} enAvant={app.id === cible} />
      ))}
    </div>
  );
}

function BlocApplication({
  app,
  manifeste,
  enAvant,
}: {
  app: Application;
  manifeste: Manifeste;
  enAvant: boolean;
}) {
  const t = useT();
  const locale = useLocale();
  const versions = versionsDe(manifeste, app.id);
  const derniere = derniereVersion(versions);
  const anciennes = versions.filter((v) => v !== derniere);
  const langue = useLangue();
  // Notes dans la langue du visiteur quand elles sont traduites (historique du manifeste).
  const notesDe = (v: VersionPubliee) => notesDans(manifeste, app.id, v.version, langue, v.notes);
  const notesDerniere = derniere && notesDe(derniere);

  return (
    <section
      id={`app-${app.id}`}
      className={`bloc-app${enAvant ? ' bloc-app-en-avant' : ''}`}
      data-app={app.id}
    >
      <header className="bloc-app-tete">
        <Lien href={`#/${app.id}`} className="bloc-app-nom">
          <IconeApp app={app} taille={48} />
          <span>
            <strong>{app.nom}</strong>
            <small>{app.categorie}</small>
          </span>
        </Lien>
        {derniere ? (
          <span className="bloc-app-version">
            <span className="badge">v{derniere.version}</span>
            {formaterDate(derniere.date, locale)}
          </span>
        ) : (
          <span className="bloc-app-version">
            <span className="badge badge-dev">
              {app.statut === 'developpement' ? t('commun.enDeveloppement') : t('commun.bientot')}
            </span>
          </span>
        )}
      </header>

      {derniere ? (
        <>
          <ListeFichiers fichiers={derniere.fichiers} />
          <Lien href={`#/${app.id}/notes`} className="bloc-app-notes">
            <ScrollText size={16} aria-hidden /> {t('notes.toutes')}
          </Lien>
          {notesDerniere && (
            <details className="depliant">
              <summary>
                {t('pageTelechargements.nouveautes', { version: derniere.version })}{' '}
                <ChevronDown size={16} aria-hidden />
              </summary>
              <NotesVersion texte={notesDerniere.texte} langue={notesDerniere.langue} />
            </details>
          )}
          {anciennes.length > 0 && (
            <details className="depliant">
              <summary>
                {t('pageTelechargements.precedentes', { nombre: anciennes.length })}{' '}
                <ChevronDown size={16} aria-hidden />
              </summary>
              {anciennes.map((v) => {
                const notes = notesDe(v);
                return (
                  <div key={v.version} className="ancienne-version">
                    <h4>
                      {t('pageTelechargements.version', { version: v.version })}{' '}
                      <small>{formaterDate(v.date, locale)}</small>
                    </h4>
                    {notes && <NotesVersion texte={notes.texte} langue={notes.langue} />}
                    <ListeFichiers fichiers={v.fichiers} />
                  </div>
                );
              })}
            </details>
          )}
        </>
      ) : (
        <p className="bloc-app-vide">
          <Hourglass size={16} aria-hidden />
          {app.statut === 'developpement'
            ? t('pageTelechargements.enPreparation')
            : t('pageTelechargements.aucuneVersion')}
        </p>
      )}
    </section>
  );
}
