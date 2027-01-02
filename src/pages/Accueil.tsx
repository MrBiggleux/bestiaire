import { ArrowDown, Bot, Cpu, Download, HardDrive, Laptop, Palette } from 'lucide-react';
import type { CSSProperties, ReactNode } from 'react';
import { CarteApp } from '../components/CarteApp';
import { IconeApp } from '../components/IconeApp';
import { Lien } from '../components/Lien';
import { LogoBestiaire } from '../components/LogoBestiaire';
import type { Application } from '../data/applications';
import { usePauseHorsEcran } from '../hooks/usePauseHorsEcran';
import { useRevele } from '../hooks/useRevele';
import { useCatalogue, useT, type CleMessage } from '../i18n';

const VALEURS: { icone: ReactNode; titre: CleMessage; texte: CleMessage }[] = [
  {
    icone: <HardDrive size={22} aria-hidden />,
    titre: 'accueil.localTitre',
    texte: 'accueil.localTexte',
  },
  {
    icone: <Cpu size={22} aria-hidden />,
    titre: 'accueil.natifTitre',
    texte: 'accueil.natifTexte',
  },
  {
    icone: <Laptop size={22} aria-hidden />,
    titre: 'accueil.multiTitre',
    texte: 'accueil.multiTexte',
  },
  {
    icone: <Palette size={22} aria-hidden />,
    titre: 'accueil.familleTitre',
    texte: 'accueil.familleTexte',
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
function Equation({ app, rang }: { app: Application; rang: number }) {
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
        <IconeApp app={app} taille={28} differee />
        {app.nom}
      </Lien>
    </li>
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

/** Transparence : les applications et le site sont faits avec l'aide de l'IA. */
function TransparenceIA() {
  const t = useT();
  const ref = useRevele<HTMLDivElement>();
  return (
    <section className="section">
      <div ref={ref} className="carte-ia a-reveler">
        <span className="carte-ia-icone">
          <Bot size={34} aria-hidden />
        </span>
        <div className="carte-ia-texte">
          <p className="surtitre">{t('accueil.iaSurtitre')}</p>
          <h2>{t('accueil.iaTitre')}</h2>
          <p>{t('accueil.iaTexte1')}</p>
          <p>{t('accueil.iaTexte2')}</p>
          <p>{t('accueil.iaTexte3')}</p>
          {/* Une précision à part : les fonctions IA des applications, autre sujet. */}
          <p className="carte-ia-note">{t('accueil.iaTexte4')}</p>
        </div>
      </div>
    </section>
  );
}

export function Accueil() {
  const t = useT();
  const applications = useCatalogue();
  // La ronde ne tourne que lorsqu'on la voit : en pause hors de l'écran et onglet caché.
  const ronde = usePauseHorsEcran<HTMLElement>();
  const versApplications = () =>
    document.getElementById('applications')?.scrollIntoView({ behavior: 'smooth', block: 'start' });

  return (
    <>
      <section className="heros">
        <div className="heros-fond" aria-hidden />
        <div className="heros-texte">
          <p className="surtitre">{t('accueil.surtitre')}</p>
          <h1>
            Bestiaire<span className="point">.</span>
          </h1>
          <p className="heros-accroche">{t('accueil.accroche')}</p>
          <div className="heros-actions">
            <button
              type="button"
              className="bouton bouton-principal bouton-grand"
              onClick={versApplications}
            >
              <ArrowDown size={18} aria-hidden />
              <span>{t('accueil.decouvrir')}</span>
            </button>
            <Lien href="#/telechargements" className="bouton bouton-grand">
              <Download size={18} aria-hidden />
              <span>{t('accueil.telechargements')}</span>
            </Lien>
          </div>
        </div>
        <nav ref={ronde} className="heros-ronde" aria-label={t('accueil.ronde')}>
          <div className="ronde-centre" aria-hidden>
            <LogoBestiaire taille={120} anime />
          </div>
          {applications.map((app, i) => (
            // L'orbite porte l'icône autour de l'emblème ; le lien tourne en sens inverse pour
            // rester droit (voir site.css, « La ronde »).
            <span
              key={app.id}
              className="ronde-orbite"
              style={
                {
                  '--angle': `${(i * 360) / applications.length - 90}deg`,
                  '--rang': i,
                } as CSSProperties
              }
            >
              <Lien
                href={`#/${app.id}`}
                className="ronde-icone"
                data-app={app.id}
                aria-label={`${app.nom}, ${app.categorie}`}
                title={app.nom}
              >
                <IconeApp app={app} taille={76} />
              </Lien>
            </span>
          ))}
        </nav>
      </section>

      <Section
        id="applications"
        titre={t('accueil.menagerieTitre')}
        sousTitre={t('accueil.menagerieSousTitre')}
      >
        <div className="grille-apps">
          {applications.map((app, i) => (
            <CarteApp key={app.id} app={app} rang={i} />
          ))}
        </div>
      </Section>

      <Section titre={t('accueil.nomsTitre')} sousTitre={t('accueil.nomsSousTitre')}>
        <ul className="equations">
          {applications.map((app, i) => (
            <Equation key={app.id} app={app} rang={i} />
          ))}
        </ul>
      </Section>

      <Section titre={t('accueil.espritTitre')}>
        <div className="grille-valeurs">
          {VALEURS.map((valeur, i) => (
            <Valeur
              key={valeur.titre}
              rang={i}
              icone={valeur.icone}
              titre={t(valeur.titre)}
              texte={t(valeur.texte)}
            />
          ))}
        </div>
      </Section>

      <TransparenceIA />

      <section className="appel">
        <LogoBestiaire taille={56} />
        <h2>{t('accueil.appelTitre')}</h2>
        <p>{t('accueil.appelTexte')}</p>
        <Lien href="#/telechargements" className="bouton bouton-principal bouton-grand">
          <Download size={18} aria-hidden />
          <span>{t('accueil.appelBouton')}</span>
        </Lien>
      </section>
    </>
  );
}
