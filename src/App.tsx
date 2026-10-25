import { useEffect } from 'react';
import { Entete } from './components/Entete';
import { PiedDePage } from './components/PiedDePage';
import type { Application } from './data/applications';
import { useRoute } from './hooks/useRoute';
import { useCatalogue, useT } from './i18n';
import { Accueil } from './pages/Accueil';
import { Introuvable } from './pages/Introuvable';
import { PageApplication } from './pages/PageApplication';
import { PageNotes } from './pages/PageNotes';
import { Telechargements } from './pages/Telechargements';

export default function App() {
  const t = useT();
  const route = useRoute();
  const applications = useCatalogue();
  const app: Application | undefined =
    route.page === 'application' || route.page === 'notes'
      ? applications.find((a) => a.id === route.id)
      : undefined;

  let titrePage = t('meta.accueil');
  if (route.page === 'telechargements') titrePage = t('meta.telechargements');
  else if (route.page === 'notes')
    titrePage = app ? t('notes.meta', { nom: app.nom }) : t('meta.introuvable');
  else if (route.page === 'application')
    titrePage = app
      ? t('meta.application', { nom: app.nom, categorie: app.categorie })
      : t('meta.introuvable');

  useEffect(() => {
    document.title = titrePage;
  }, [titrePage]);

  let page;
  if (route.page === 'accueil') page = <Accueil />;
  else if (route.page === 'telechargements') page = <Telechargements cible={route.id} />;
  // Astuce React : la `key` recrée la page quand on passe d'une application à l'autre ;
  // ses états (capture affichée, animations d'apparition) repartent de zéro.
  else if (!app) page = <Introuvable />;
  else if (route.page === 'notes') page = <PageNotes key={app.id} app={app} />;
  else page = <PageApplication key={app.id} app={app} />;

  return (
    <>
      <a
        className="aller-au-contenu"
        href="#contenu"
        onClick={(e) => {
          e.preventDefault();
          document.getElementById('contenu')?.focus();
        }}
      >
        {t('commun.allerAuContenu')}
      </a>
      <Entete route={route} />
      <main id="contenu" tabIndex={-1}>
        {page}
      </main>
      <PiedDePage />
    </>
  );
}
