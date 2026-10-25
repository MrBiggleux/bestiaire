import { Download, Monitor, Moon, Sun } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTheme, type ChoixTheme } from '../hooks/useTheme';
import type { Route } from '../lib/navigation';
import { Lien } from './Lien';
import { LogoBestiaire } from './LogoBestiaire';

const SUIVANT: Record<ChoixTheme, ChoixTheme> = {
  systeme: 'clair',
  clair: 'sombre',
  sombre: 'systeme',
};
const LIBELLES: Record<ChoixTheme, string> = {
  systeme: 'Thème du système',
  clair: 'Thème clair',
  sombre: 'Thème sombre',
};

export function Entete({ route }: { route: Route }) {
  const { choix, choisir } = useTheme();
  const [defile, setDefile] = useState(false);

  // L'en-tête prend un fond dès que la page défile.
  useEffect(() => {
    const suivre = () => setDefile(window.scrollY > 8);
    suivre();
    window.addEventListener('scroll', suivre, { passive: true });
    return () => window.removeEventListener('scroll', suivre);
  }, []);

  const IconeTheme = choix === 'clair' ? Sun : choix === 'sombre' ? Moon : Monitor;

  return (
    <header className={`entete${defile ? ' entete-defile' : ''}`}>
      <div className="entete-contenu">
        <Lien href="#/" className="marque" aria-label="Bestiaire, accueil">
          <LogoBestiaire taille={30} />
          <span>Bestiaire</span>
        </Lien>
        <nav className="entete-nav" aria-label="Navigation principale">
          <Lien href="#/" aria-current={route.page === 'accueil' ? 'page' : undefined}>
            Applications
          </Lien>
          <Lien
            href="#/telechargements"
            className="bouton bouton-petit"
            aria-current={route.page === 'telechargements' ? 'page' : undefined}
          >
            <Download size={16} aria-hidden />
            <span>Téléchargements</span>
          </Lien>
          <button
            type="button"
            className="bouton-icone"
            onClick={() => choisir(SUIVANT[choix])}
            title={`${LIBELLES[choix]} (changer)`}
            aria-label={`${LIBELLES[choix]}, cliquer pour changer`}
          >
            <IconeTheme size={18} aria-hidden />
          </button>
        </nav>
      </div>
    </header>
  );
}
