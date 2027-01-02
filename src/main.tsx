import { StrictMode, Suspense } from 'react';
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

// De même pour les textes : seule la langue du visiteur est chargée (un fichier par langue), et
// sa demande part avant le premier rendu.
void chargerLangueInitiale();

// Astuce React : <Suspense> affiche son `fallback` tant qu'un composant qu'il contient attend
// une promesse lue par `use()` : ici, les textes de la langue, le temps que leur fichier arrive.
// `null` : rien (le fond du thème est déjà là) plutôt qu'un texte dans une langue au hasard.
createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Suspense fallback={null}>
      <App />
    </Suspense>
  </StrictMode>,
);
