import { ArrowLeft, Download, Languages } from 'lucide-react';
import { Suspense, use } from 'react';
import { IconeApp } from '../components/IconeApp';
import { Lien } from '../components/Lien';
import { NotesVersion } from '../components/NotesVersion';
import type { Application } from '../data/applications';
import { useLangue, useLocale, useT } from '../i18n';
import { chargerManifeste, formaterDate, historiqueDe, versionsDe } from '../lib/telechargements';

/** Identifiant d'ancre d'une version : `version-1-0-0-beta-1`. */
const ancre = (version: string) => `version-${version.replace(/[^0-9A-Za-z]+/g, '-')}`;

/** Page « Notes de version » d'une application (`#/gitsune/notes`). */
export function PageNotes({ app }: { app: Application }) {
  const t = useT();
  const langue = useLangue();

  return (
    <article className="page-notes" data-app={app.id}>
      <header className="notes-tete">
        <Lien href={`#/${app.id}`} className="retour">
          <ArrowLeft size={16} aria-hidden /> {t('notes.retour', { nom: app.nom })}
        </Lien>
        <div className="app-identite">
          <IconeApp app={app} taille={72} transition className="app-icone" />
          <div>
            <p className="surtitre">{t('notes.surtitre')}</p>
            <h1>{app.nom}</h1>
          </div>
        </div>
        <p className="notes-intro">{t('notes.intro', { nom: app.nom })}</p>
        {langue !== 'fr' && (
          <p className="notes-langue" lang={langue}>
            <Languages size={16} aria-hidden /> {t('notes.langueOriginale')}
          </p>
        )}
      </header>
      <Suspense fallback={<div className="panneau-chargement" />}>
        <Historique app={app} />
      </Suspense>
    </article>
  );
}

function Historique({ app }: { app: Application }) {
  const t = useT();
  const locale = useLocale();
  const manifeste = use(chargerManifeste());
  const historique = historiqueDe(manifeste, app.id);
  const telechargeables = new Set(versionsDe(manifeste, app.id).map((v) => v.version));

  if (historique.length === 0) return <p className="notes-aucune">{t('notes.aucune')}</p>;

  return (
    <div className="notes-corps">
      {historique.length > 1 && (
        <nav className="notes-index" aria-label={t('notes.versions')}>
          {historique.map((note) => (
            <a
              key={note.version}
              href={`#${ancre(note.version)}`}
              onClick={(e) => {
                // L'ancre de l'adresse sert à la navigation du site : on fait défiler à la main.
                e.preventDefault();
                document
                  .getElementById(ancre(note.version))
                  ?.scrollIntoView({ behavior: 'smooth', block: 'start' });
              }}
            >
              {note.version}
            </a>
          ))}
        </nav>
      )}
      <ol className="chronologie">
        {historique.map((note) => (
          <li key={note.version} id={ancre(note.version)} className="note">
            <header className="note-tete">
              <h2>{t('notes.version', { version: note.version })}</h2>
              {note.prerelease && <span className="badge badge-dev">{t('notes.preversion')}</span>}
              {note.date && <time dateTime={note.date}>{formaterDate(note.date, locale)}</time>}
              {telechargeables.has(note.version) && (
                <Lien href={`#/telechargements/${app.id}`} className="note-telecharger">
                  <Download size={14} aria-hidden /> {t('notes.telecharger')}
                </Lien>
              )}
            </header>
            {note.notes ? (
              <NotesVersion texte={note.notes} />
            ) : (
              <p className="note-vide">{t('notes.vide')}</p>
            )}
          </li>
        ))}
      </ol>
    </div>
  );
}
