import { ArrowLeft, ArrowRight } from 'lucide-react';
import { Suspense } from 'react';
import { Captures } from '../components/Captures';
import { IconeApp } from '../components/IconeApp';
import { IconePoint } from '../components/IconePoint';
import { IconeSysteme } from '../components/IconeSysteme';
import { Lien } from '../components/Lien';
import { PanneauTelechargement } from '../components/PanneauTelechargement';
import type { Application } from '../data/applications';
import { useRevele } from '../hooks/useRevele';
import { useCatalogue, useT } from '../i18n';
import { NOMS_SYSTEMES } from '../lib/telechargements';

export function PageApplication({ app }: { app: Application }) {
  const t = useT();
  const applications = useCatalogue();
  const rang = applications.findIndex((a) => a.id === app.id);
  const precedente = applications[(rang - 1 + applications.length) % applications.length];
  const suivante = applications[(rang + 1) % applications.length];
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

      <section className="section">
        <div ref={points} className="grille-points a-reveler">
          {app.points.map((point) => (
            <div key={point.titre} className="point-fort">
              <span className="point-icone">
                <IconePoint nom={point.icone} />
              </span>
              <h3>{point.titre}</h3>
              <p>{point.texte}</p>
            </div>
          ))}
        </div>
      </section>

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
          <IconeApp app={precedente} taille={36} />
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
          <IconeApp app={suivante} taille={36} />
          <ArrowRight size={18} aria-hidden />
        </Lien>
      </nav>
    </article>
  );
}
