import { APPLICATIONS } from '../data/applications';
import { IconeApp } from './IconeApp';
import { Lien } from './Lien';
import { LogoBestiaire } from './LogoBestiaire';

export function PiedDePage() {
  return (
    <footer className="pied">
      <div className="pied-contenu">
        <div className="pied-marque">
          <LogoBestiaire taille={28} />
          <div>
            <strong>Bestiaire</strong>
            <p>Des applications de bureau rapides, élégantes et locales.</p>
          </div>
        </div>
        <nav className="pied-apps" aria-label="Applications">
          {APPLICATIONS.map((app) => (
            <Lien key={app.id} href={`#/${app.id}`} data-app={app.id}>
              <IconeApp app={app} taille={20} />
              {app.nom}
            </Lien>
          ))}
        </nav>
        <p className="pied-notes">
          Tauri 2 · React · Rust — Windows, macOS et Linux. Ce site ne dépose aucun cookie et ne
          charge aucune ressource extérieure.
        </p>
      </div>
    </footer>
  );
}
