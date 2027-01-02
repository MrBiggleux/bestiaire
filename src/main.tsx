import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import App from './App';
import { chargerManifeste } from './lib/telechargements';
import './styles/themes.css';
import './styles/site.css';

// Le manifeste des téléchargements est demandé tout de suite, pendant que React prépare le
// premier rendu, et non quand un composant en a besoin pour la première fois. Les composants
// le lisent toujours avec `use(chargerManifeste())` sous un <Suspense> : c'est la même promesse.
void chargerManifeste();

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <App />
  </StrictMode>,
);
