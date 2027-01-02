import { ArrowLeft, ArrowRight, ScrollText } from 'lucide-react';
import { Suspense, use } from 'react';
import { BadgeAVenir } from '../components/BadgeAVenir';
import { Captures } from '../components/Captures';
import { FonctionsCles } from '../components/FonctionsCles';
import { IconeApp } from '../components/IconeApp';
import { IconePoint } from '../components/IconePoint';
import { IconeSysteme } from '../components/IconeSysteme';
import { Lien } from '../components/Lien';
import { NotesVersion } from '../components/NotesVersion';
import { PanneauTelechargement } from '../components/PanneauTelechargement';
import type { Application } from '../data/applications';
import { useRevele } from '../hooks/useRevele';
import { useCatalogue, useLangue, useLocale, useT } from '../i18n';
import {
  NOMS_SYSTEMES,
  chargerManifeste,
  formaterDate,
  historiqueDe,
  notesDans,
} from '../lib/telechargements';

export function PageApplication({ app }: { app: Application }) {
  const t = useT();
  const applications = useCatalogue();
  const rang = applications.findIndex((a) => a.id === app.id);
  const precedente = applications[(rang - 1 + applications.length) % applications.length];
  const suivante = applications[(rang + 1) % applications.length];
  const presentation = useRevele<HTMLDivElement>();
  const points = useRevele<HTMLDivElement>();
  const nom = useRevele<HTMLDivElement>();

  return (
    <article className="page-app" data-app={app.id}>
      <section className="app-heros">
        <div className="app-heros-fond" aria-hidden>
          <span className="app-heros-kanji" lang="ja">
            {app.kanji}
          </span>
        </div>
        <div className="app-heros-contenu">
          <Lien href="#/" className="retour">
            <ArrowLeft size={16} aria-hidden /> {t('application.retour')}
          </Lien>
          <div className="app-identite">
            <IconeApp app={app} taille={112} transition className="app-icone" />
            <div>
              <p className="surtitre">{app.categorie}</p>
              <h1>{app.nom}</h1>
            </div>
          </div>
          <p className="app-accroche">{app.accroche}</p>
          <p className="app-description">{app.description}</p>
          <ul className="app-systemes" aria-label={t('application.systemes')}>
            {app.plateformes.map((systeme) => (
              <li key={systeme}>
                <IconeSysteme systeme={systeme} taille={16} />
                {NOMS_SYSTEMES[systeme]}
              </li>
            ))}
          </ul>
          <Suspense fallback={<div className="panneau-telechargement panneau-chargement" />}>
            <PanneauTelechargement app={app} />
          </Suspense>
        </div>
        <div className="app-heros-visuel">
          <Captures app={app} />
        </div>
      </section>

      {app.presentation.length > 0 && (
        <section className="section">
          <div ref={presentation} className="presentation a-reveler">
            <h2>{t('application.presentation')}</h2>
            <div className="presentation-texte">
              {app.presentation.map((paragraphe) => (
                <p key={paragraphe}>{paragraphe}</p>
              ))}
            </div>
          </div>
        </section>
      )}

      <section className="section">
        <div ref={points} className="grille-points a-reveler">
          {app.points.map((point) => (
            <div key={point.titre} className="point-fort">
              <span className="point-icone">
                <IconePoint nom={point.icone} />
              </span>
              <h3>
                {point.titre}
                {point.aVenir && <BadgeAVenir />}
              </h3>
              <p>{point.texte}</p>
            </div>
          ))}
        </div>
      </section>

      <FonctionsCles app={app} />

      <Suspense fallback={null}>
        <Nouveautes app={app} />
      </Suspense>

      <section className="section">
        <div ref={nom} className="carte-nom a-reveler">
          <span className="carte-nom-kanji" lang="ja">
            {app.kanji}
          </span>
          <div>
            <p className="surtitre">{t('application.origineNom')}</p>
            <p className="carte-nom-formule">
              <strong>{app.mot}</strong> + <em>{app.animal}</em>, {app.traduction}
            </p>
            <p>{app.embleme}</p>
          </div>
        </div>
      </section>

      <nav className="voisines" aria-label={t('application.autres')}>
        <Lien href={`#/${precedente.id}`} className="voisine" data-app={precedente.id}>
          <ArrowLeft size={18} aria-hidden />
          <IconeApp app={precedente} taille={36} differee />
          <span>
            <small>{t('application.precedente')}</small>
            {precedente.nom}
          </span>
        </Lien>
        <Lien href={`#/${suivante.id}`} className="voisine voisine-suivante" data-app={suivante.id}>
          <span>
            <small>{t('application.suivante')}</small>
            {suivante.nom}
          </span>
          <IconeApp app={suivante} taille={36} differee />
          <ArrowRight size={18} aria-hidden />
        </Lien>
      </nav>
    </article>
  );
}

/** Notes de la dernière version, lues dans le manifeste ; rien tant qu'aucune n'est publiée. */
function Nouveautes({ app }: { app: Application }) {
  const t = useT();
  const locale = useLocale();
  const ref = useRevele<HTMLDivElement>();
  const langue = useLangue();
  const manifeste = use(chargerManifeste());
  const derniere = historiqueDe(manifeste, app.id)[0];
  if (!derniere) return null;
  const notes = notesDans(manifeste, app.id, derniere.version, langue, derniere.notes);

  return (
    <section className="section">
      <div ref={ref} className="nouveautes a-reveler">
        <header className="nouveautes-tete">
          <span className="point-icone">
            <ScrollText size={20} aria-hidden />
          </span>
          <div>
            <h2>{t('notes.nouveautes')}</h2>
            <p>
              {t('notes.version', { version: derniere.version })}
              {derniere.date && ` · ${formaterDate(derniere.date, locale)}`}
            </p>
          </div>
        </header>
        <div className="nouveautes-texte">
          {notes ? (
            <NotesVersion texte={notes.texte} langue={notes.langue} />
          ) : (
            <p className="note-vide">{t('notes.vide')}</p>
          )}
        </div>
        <Lien href={`#/${app.id}/notes`} className="nouveautes-lien">
          {t('notes.toutes')} <ArrowRight size={16} aria-hidden />
        </Lien>
      </div>
    </section>
  );
}
