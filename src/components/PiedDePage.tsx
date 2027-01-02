import { useCatalogue, useT } from '../i18n';
import { IconeApp } from './IconeApp';
import { Lien } from './Lien';
import { LogoBestiaire } from './LogoBestiaire';

export function PiedDePage() {
  const t = useT();
  const applications = useCatalogue();
  return (
    <footer className="pied">
      <div className="pied-contenu">
        <div className="pied-marque">
          <LogoBestiaire taille={28} />
          <div>
            <strong>Bestiaire</strong>
            <p>{t('pied.slogan')}</p>
          </div>
        </div>
        <nav className="pied-apps" aria-label={t('entete.applications')}>
          {applications.map((app) => (
            <Lien key={app.id} href={`#/${app.id}`} data-app={app.id}>
              <IconeApp app={app} taille={20} differee />
              {app.nom}
            </Lien>
          ))}
        </nav>
        <p className="pied-notes">
          {t('pied.notes')} {t('pied.ia')}
        </p>
      </div>
    </footer>
  );
}
