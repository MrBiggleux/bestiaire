import { useEffect } from 'react';
import { Entete } from './components/Entete';
import { PiedDePage } from './components/PiedDePage';
import { trouverApplication } from './data/applications';
import { useRoute } from './hooks/useRoute';
import { Accueil } from './pages/Accueil';
import { Introuvable } from './pages/Introuvable';
import { PageApplication } from './pages/PageApplication';
import { Telechargements } from './pages/Telechargements';
import type { Route } from './lib/navigation';

function titre(route: Route): string {
  if (route.page === 'telechargements') return 'Téléchargements — Bestiaire';
  if (route.page === 'application') {
    const app = trouverApplication(route.id);
    return app ? `${app.nom} — ${app.categorie} — Bestiaire` : 'Page introuvable — Bestiaire';
  }
  return 'Bestiaire — suite d’applications de bureau';
}

export default function App() {
  const route = useRoute();
  const titrePage = titre(route);

  useEffect(() => {
    document.title = titrePage;
  }, [titrePage]);

  let page;
  if (route.page === 'accueil') page = <Accueil />;
  else if (route.page === 'telechargements') page = <Telechargements cible={route.id} />;
  else {
    const app = trouverApplication(route.id);
    // Astuce React : la `key` recrée la page quand on passe d'une application à l'autre ;
    // ses états (capture affichée, animations d'apparition) repartent de zéro.
    page = app ? <PageApplication key={app.id} app={app} /> : <Introuvable />;
  }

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
        Aller au contenu
      </a>
      <Entete route={route} />
      <main id="contenu" tabIndex={-1}>
        {page}
      </main>
      <PiedDePage />
    </>
  );
}
