import { Download, Monitor, Moon, Sun } from 'lucide-react';
import { useEffect, useState } from 'react';
import { useTheme, type ChoixTheme } from '../hooks/useTheme';
import { useT, type CleMessage } from '../i18n';
import type { Route } from '../lib/navigation';
import { Lien } from './Lien';
import { LogoBestiaire } from './LogoBestiaire';
import { SelecteurLangue } from './SelecteurLangue';

const SUIVANT: Record<ChoixTheme, ChoixTheme> = {
  systeme: 'clair',
  clair: 'sombre',
  sombre: 'systeme',
};
const LIBELLES: Record<ChoixTheme, CleMessage> = {
  systeme: 'entete.themeSysteme',
  clair: 'entete.themeClair',
  sombre: 'entete.themeSombre',
};

export function Entete({ route }: { route: Route }) {
  const t = useT();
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
  const libelleTheme = t('entete.changerTheme', { theme: t(LIBELLES[choix]) });

  return (
    <header className={`entete${defile ? ' entete-defile' : ''}`}>
      <div className="entete-contenu">
        <Lien href="#/" className="marque" aria-label={t('entete.accueil')}>
          <LogoBestiaire taille={30} />
          <span>Bestiaire</span>
        </Lien>
        <nav className="entete-nav" aria-label={t('entete.navigation')}>
          <Lien href="#/" aria-current={route.page === 'accueil' ? 'page' : undefined}>
            {t('entete.applications')}
          </Lien>
          <Lien
            href="#/telechargements"
            className="bouton bouton-petit"
            aria-current={route.page === 'telechargements' ? 'page' : undefined}
            aria-label={t('entete.telechargements')}
          >
            <Download size={16} aria-hidden />
            <span>{t('entete.telechargements')}</span>
          </Lien>
          <SelecteurLangue />
          <button
            type="button"
            className="bouton-icone"
            onClick={() => choisir(SUIVANT[choix])}
            title={libelleTheme}
            aria-label={libelleTheme}
          >
            <IconeTheme size={18} aria-hidden />
          </button>
        </nav>
      </div>
    </header>
  );
}
