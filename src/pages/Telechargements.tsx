import { ChevronDown, Hourglass, ShieldCheck } from 'lucide-react';
import { Suspense, use, useEffect, useMemo } from 'react';
import { ListeFichiers, NotesVersion } from '../components/Fichiers';
import { IconeApp } from '../components/IconeApp';
import { IconeSysteme } from '../components/IconeSysteme';
import { Lien } from '../components/Lien';
import { APPLICATIONS, type Application } from '../data/applications';
import {
  NOMS_SYSTEMES,
  chargerManifeste,
  derniereVersion,
  detecterSysteme,
  formaterDate,
  versionsDe,
  type Manifeste,
} from '../lib/telechargements';

export function Telechargements({ cible }: { cible?: string }) {
  const systeme = useMemo(() => detecterSysteme(navigator), []);

  return (
    <div className="page-telechargements">
      <header className="tele-tete">
        <p className="surtitre">Téléchargements</p>
        <h1>Choisissez votre compagnon</h1>
        <p>
          Les dernières versions de chaque application, pour Windows, macOS et Linux. Chaque fichier
          est accompagné de son empreinte SHA-256.
        </p>
        {systeme && (
          <p className="puce-systeme">
            <IconeSysteme systeme={systeme} taille={16} />
            Vous semblez utiliser {NOMS_SYSTEMES[systeme]}
          </p>
        )}
      </header>

      <Suspense fallback={<div className="tele-chargement">Chargement des versions…</div>}>
        <ListeApplications cible={cible} />
      </Suspense>

      <div className="tele-infos">
        <section className="encart">
          <h2>
            <ShieldCheck size={20} aria-hidden /> Vérifier un téléchargement
          </h2>
          <p>
            Comparez l’empreinte calculée avec celle affichée à côté du fichier (bouton copier) :
          </p>
          <dl>
            <dt>Windows (PowerShell)</dt>
            <dd>
              <code>Get-FileHash .\fichier.exe -Algorithm SHA256</code>
            </dd>
            <dt>macOS</dt>
            <dd>
              <code>shasum -a 256 fichier.dmg</code>
            </dd>
            <dt>Linux</dt>
            <dd>
              <code>sha256sum fichier.AppImage</code>
            </dd>
          </dl>
        </section>
        <section className="encart">
          <h2>Configuration requise</h2>
          <ul className="configuration">
            <li>
              <IconeSysteme systeme="windows" /> <strong>Windows</strong> 10 ou 11, 64 bits —
              installateur (.exe ou .msi), parfois une version portable.
            </li>
            <li>
              <IconeSysteme systeme="macos" /> <strong>macOS</strong> sur Mac Apple Silicon (M1 et
              suivants) — image disque .dmg.
            </li>
            <li>
              <IconeSysteme systeme="linux" /> <strong>Linux</strong> 64 bits — AppImage, paquet
              .deb (Debian, Ubuntu) ou .rpm (Fedora, openSUSE).
            </li>
          </ul>
        </section>
      </div>
    </div>
  );
}

function ListeApplications({ cible }: { cible?: string }) {
  const manifeste = use(chargerManifeste());

  // Arrivée depuis « notes et versions précédentes » : défiler jusqu'à l'application.
  useEffect(() => {
    if (!cible) return;
    document.getElementById(`app-${cible}`)?.scrollIntoView({ behavior: 'smooth', block: 'start' });
  }, [cible]);

  return (
    <div className="tele-apps">
      {APPLICATIONS.map((app) => (
        <BlocApplication key={app.id} app={app} manifeste={manifeste} enAvant={app.id === cible} />
      ))}
    </div>
  );
}

function BlocApplication({
  app,
  manifeste,
  enAvant,
}: {
  app: Application;
  manifeste: Manifeste;
  enAvant: boolean;
}) {
  const versions = versionsDe(manifeste, app.id);
  const derniere = derniereVersion(versions);
  const anciennes = versions.filter((v) => v !== derniere);

  return (
    <section
      id={`app-${app.id}`}
      className={`bloc-app${enAvant ? ' bloc-app-en-avant' : ''}`}
      data-app={app.id}
    >
      <header className="bloc-app-tete">
        <Lien href={`#/${app.id}`} className="bloc-app-nom">
          <IconeApp app={app} taille={48} />
          <span>
            <strong>{app.nom}</strong>
            <small>{app.categorie}</small>
          </span>
        </Lien>
        {derniere ? (
          <span className="bloc-app-version">
            <span className="badge">v{derniere.version}</span>
            {formaterDate(derniere.date)}
          </span>
        ) : (
          <span className="bloc-app-version">
            <span className="badge badge-dev">
              {app.statut === 'developpement' ? 'En développement' : 'Bientôt'}
            </span>
          </span>
        )}
      </header>

      {derniere ? (
        <>
          <ListeFichiers fichiers={derniere.fichiers} />
          {derniere.notes && (
            <details className="depliant">
              <summary>
                Nouveautés de la version {derniere.version} <ChevronDown size={16} aria-hidden />
              </summary>
              <NotesVersion texte={derniere.notes} />
            </details>
          )}
          {anciennes.length > 0 && (
            <details className="depliant">
              <summary>
                Versions précédentes ({anciennes.length}) <ChevronDown size={16} aria-hidden />
              </summary>
              {anciennes.map((v) => (
                <div key={v.version} className="ancienne-version">
                  <h4>
                    Version {v.version} <small>{formaterDate(v.date)}</small>
                  </h4>
                  {v.notes && <NotesVersion texte={v.notes} />}
                  <ListeFichiers fichiers={v.fichiers} />
                </div>
              ))}
            </details>
          )}
        </>
      ) : (
        <p className="bloc-app-vide">
          <Hourglass size={16} aria-hidden />
          {app.statut === 'developpement'
            ? 'La première version est en préparation.'
            : 'Aucune version publiée ici pour le moment.'}
        </p>
      )}
    </section>
  );
}
