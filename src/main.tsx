import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import App from './App';
import { chargerLangueInitiale } from './i18n';
import { chargerManifeste } from './lib/telechargements';
import './styles/themes.css';
import './styles/site.css';

// Le manifeste des téléchargements est demandé tout de suite, pendant que React prépare le
// premier rendu, et non quand un composant en a besoin pour la première fois. Les composants
// le lisent toujours avec `use(chargerManifeste())` sous un <Suspense> : c'est la même promesse.
void chargerManifeste();

// De même pour les textes : seule la langue du visiteur est chargée (un fichier par langue,
// préchargé par le script d'index.html), et sa demande part tout de suite.
const textes = chargerLangueInitiale();

const racine = createRoot(document.getElementById('root')!);

// Le premier rendu attend les textes, dont tout le site dépend (voir `useTextes`, src/i18n) :
// jusque-là, la page ne montre que le fond du thème, déjà posé par index.html, plutôt qu'un
// texte dans une langue au hasard. Si le fichier des textes n'arrive pas (réseau coupé), rien
// n'est rendu et l'erreur du navigateur reste dans la console.
void textes.then(() =>
  racine.render(
    <StrictMode>
      <App />
    </StrictMode>,
  ),
);
