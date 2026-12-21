import { ArrowLeft, Download, Languages } from 'lucide-react';
import { Suspense, use } from 'react';
import { IconeApp } from '../components/IconeApp';
import { Lien } from '../components/Lien';
import { NotesVersion } from '../components/NotesVersion';
import type { Application } from '../data/applications';
import { useLangue, useLocale, useT, type CleMessage, type Langue } from '../i18n';
import {
  chargerManifeste,
  formaterDate,
  historiqueDe,
  langueDesNotes,
  notesDans,
  versionsDe,
  type NotesAffichees,
} from '../lib/telechargements';

const REDIGEES: Record<Langue, CleMessage> = {
  fr: 'notes.redigeesFr',
  en: 'notes.redigeesEn',
  sr: 'notes.redigeesSr',
};
const NON_TRADUITES: Record<Langue, CleMessage> = {
  fr: 'notes.nonTraduitesFr',
  en: 'notes.nonTraduitesEn',
  sr: 'notes.nonTraduitesSr',
};

/**
 * Bandeau de langue : aucun si toutes les notes sont dans la langue du visiteur ; sinon, la
 * langue des notes (aucune traduite) ou celle des notes restées sans traduction.
 */
function cleBandeau(affichees: (NotesAffichees | null)[], originale: Langue): CleMessage | null {
  const presentes = affichees.filter((a) => a !== null);
  if (!presentes.some((a) => a.nonTraduites)) return null;
  return presentes.some((a) => !a.nonTraduites) ? NON_TRADUITES[originale] : REDIGEES[originale];
}

/** Identifiant d'ancre d'une version : `version-1-0-0-beta-1`. */
const ancre = (version: string) => `version-${version.replace(/[^0-9A-Za-z]+/g, '-')}`;

/** Page « Notes de version » d'une application (`#/gitsune/notes`). */
export function PageNotes({ app }: { app: Application }) {
  const t = useT();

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
  const langue = useLangue();
  const manifeste = use(chargerManifeste());
  const historique = historiqueDe(manifeste, app.id);
  const telechargeables = new Set(versionsDe(manifeste, app.id).map((v) => v.version));
  const affichees = historique.map((note) =>
    notesDans(manifeste, app.id, note.version, langue, note.notes),
  );
  const bandeau = cleBandeau(affichees, langueDesNotes(manifeste, app.id));

  if (historique.length === 0) return <p className="notes-aucune">{t('notes.aucune')}</p>;

  return (
    <div className="notes-corps">
      {bandeau && (
        <p className="notes-langue">
          <Languages size={16} aria-hidden /> {t(bandeau)}
        </p>
      )}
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
        {historique.map((note, i) => (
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
            {affichees[i] ? (
              <NotesVersion texte={affichees[i].texte} langue={affichees[i].langue} />
            ) : (
              <p className="note-vide">{t('notes.vide')}</p>
            )}
          </li>
        ))}
      </ol>
    </div>
  );
}
