import { ArrowDown, Cpu, Download, HardDrive, Palette, Laptop } from 'lucide-react';
import type { CSSProperties, ReactNode } from 'react';
import { CarteApp } from '../components/CarteApp';
import { IconeApp } from '../components/IconeApp';
import { Lien } from '../components/Lien';
import { LogoBestiaire } from '../components/LogoBestiaire';
import { APPLICATIONS } from '../data/applications';
import { useRevele } from '../hooks/useRevele';

const VALEURS: { icone: ReactNode; titre: string; texte: string }[] = [
  {
    icone: <HardDrive size={22} aria-hidden />,
    titre: 'Local d’abord',
    texte:
      'Vos photos, vos bases, vos logs et vos dépôts restent sur votre machine : rien n’est envoyé dans un cloud, et les mots de passe vont dans le trousseau du système.',
  },
  {
    icone: <Cpu size={22} aria-hidden />,
    titre: 'Natif et rapide',
    texte:
      'Un moteur en Rust, une interface React dans Tauri 2 : des applications légères qui démarrent vite et restent fluides sur de gros volumes.',
  },
  {
    icone: <Laptop size={22} aria-hidden />,
    titre: 'Multiplateforme',
    texte: 'Windows, macOS (Apple Silicon) et Linux, avec les conventions de chaque système.',
  },
  {
    icone: <Palette size={22} aria-hidden />,
    titre: 'Une même famille',
    texte:
      'Mêmes thèmes (Darcula, One Dark, Nord, Solarized, GitHub…), même dessin des icônes, même soin du détail : passer de l’une à l’autre est naturel.',
  },
];

function Section({
  id,
  titre,
  sousTitre,
  children,
}: {
  id?: string;
  titre: string;
  sousTitre?: string;
  children: ReactNode;
}) {
  const ref = useRevele<HTMLDivElement>();
  return (
    <section id={id} className="section">
      <div ref={ref} className="section-tete a-reveler">
        <h2>{titre}</h2>
        {sousTitre && <p>{sousTitre}</p>}
      </div>
      {children}
    </section>
  );
}

/** Une ligne « Git + 狐 kitsune = Gitsune ». */
function Equation({ rang }: { rang: number }) {
  const app = APPLICATIONS[rang];
  const ref = useRevele<HTMLLIElement>();
  return (
    <li
      ref={ref}
      className="equation a-reveler"
      data-app={app.id}
      style={{ '--delai': `${rang * 60}ms` } as CSSProperties}
    >
      <span className="equation-mot">{app.mot}</span>
      <span className="equation-signe">+</span>
      <span className="equation-animal">
        <span className="equation-kanji" lang="ja">
          {app.kanji}
        </span>
        <span>
          <em>{app.animal}</em>
          <small>{app.traduction}</small>
        </span>
      </span>
      <span className="equation-signe">=</span>
      <Lien href={`#/${app.id}`} className="equation-nom">
        <IconeApp app={app} taille={28} />
        {app.nom}
      </Lien>
    </li>
  );
}

export function Accueil() {
  const versApplications = () =>
    document.getElementById('applications')?.scrollIntoView({ behavior: 'smooth', block: 'start' });

  return (
    <>
      <section className="heros">
        <div className="heros-fond" aria-hidden />
        <div className="heros-texte">
          <p className="surtitre">Suite d’applications de bureau</p>
          <h1>
            Bestiaire<span className="point">.</span>
          </h1>
          <p className="heros-accroche">
            Six applications rapides, élégantes et locales, chacune guidée par un animal du folklore
            japonais.
          </p>
          <div className="heros-actions">
            <button
              type="button"
              className="bouton bouton-principal bouton-grand"
              onClick={versApplications}
            >
              <ArrowDown size={18} aria-hidden />
              <span>Découvrir les applications</span>
            </button>
            <Lien href="#/telechargements" className="bouton bouton-grand">
              <Download size={18} aria-hidden />
              <span>Téléchargements</span>
            </Lien>
          </div>
        </div>
        <nav className="heros-ronde" aria-label="Les six applications">
          <div className="ronde-centre" aria-hidden>
            <LogoBestiaire taille={120} anime />
          </div>
          {APPLICATIONS.map((app, i) => (
            <Lien
              key={app.id}
              href={`#/${app.id}`}
              className="ronde-icone"
              data-app={app.id}
              aria-label={`${app.nom}, ${app.categorie.toLowerCase()}`}
              title={app.nom}
              style={{ '--angle': `${i * 60 - 90}deg`, '--rang': i } as CSSProperties}
            >
              <IconeApp app={app} taille={76} />
            </Lien>
          ))}
        </nav>
      </section>

      <Section
        id="applications"
        titre="La ménagerie"
        sousTitre="Des outils de développeur et du quotidien, pensés pour être agréables à utiliser chaque jour."
      >
        <div className="grille-apps">
          {APPLICATIONS.map((app, i) => (
            <CarteApp key={app.id} app={app} rang={i} />
          ))}
        </div>
      </Section>

      <Section
        titre="Un mot, un animal"
        sousTitre="Chaque nom marie un mot de la technique à un animal des contes japonais, qui donne aussi son visage à l’icône."
      >
        <ul className="equations">
          {APPLICATIONS.map((app, i) => (
            <Equation key={app.id} rang={i} />
          ))}
        </ul>
      </Section>

      <Section titre="L’esprit de la suite">
        <div className="grille-valeurs">
          {VALEURS.map((valeur, i) => (
            <Valeur key={valeur.titre} rang={i} {...valeur} />
          ))}
        </div>
      </Section>

      <section className="appel">
        <LogoBestiaire taille={56} />
        <h2>Prêt à adopter un compagnon ?</h2>
        <p>
          Les installateurs pour Windows, macOS et Linux, avec leurs empreintes de vérification.
        </p>
        <Lien href="#/telechargements" className="bouton bouton-principal bouton-grand">
          <Download size={18} aria-hidden />
          <span>Voir les téléchargements</span>
        </Lien>
      </section>
    </>
  );
}

function Valeur({
  icone,
  titre,
  texte,
  rang,
}: {
  icone: ReactNode;
  titre: string;
  texte: string;
  rang: number;
}) {
  const ref = useRevele<HTMLDivElement>();
  return (
    <div
      ref={ref}
      className="valeur a-reveler"
      style={{ '--delai': `${rang * 80}ms` } as CSSProperties}
    >
      <span className="valeur-icone">{icone}</span>
      <h3>{titre}</h3>
      <p>{texte}</p>
    </div>
  );
}
