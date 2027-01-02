import { ArrowRight } from 'lucide-react';
import type { CSSProperties } from 'react';
import type { Application } from '../data/applications';
import { useRevele } from '../hooks/useRevele';
import { useT } from '../i18n';
import { NOMS_SYSTEMES } from '../lib/telechargements';
import { IconeApp } from './IconeApp';
import { IconeSysteme } from './IconeSysteme';
import { Lien } from './Lien';

/** Carte d'une application sur l'accueil : icône, kanji en filigrane, accroche, systèmes. */
export function CarteApp({ app, rang }: { app: Application; rang: number }) {
  const t = useT();
  const ref = useRevele<HTMLAnchorElement>();
  // Les variables CSS passent par `style` : les cartes apparaissent l'une après l'autre.
  const style = { '--delai': `${rang * 70}ms` } as CSSProperties;

  return (
    <Lien
      ref={ref}
      href={`#/${app.id}`}
      className="carte-app a-reveler"
      data-app={app.id}
      style={style}
    >
      <span className="carte-kanji" aria-hidden>
        {app.kanji}
      </span>
      <div className="carte-tete">
        <IconeApp app={app} taille={64} transition differee />
        {app.statut === 'developpement' && (
          <span className="badge badge-dev">{t('commun.enDeveloppement')}</span>
        )}
      </div>
      <p className="carte-categorie">{app.categorie}</p>
      <h3>{app.nom}</h3>
      <p className="carte-accroche">{app.accroche}</p>
      <div className="carte-pied">
        <span className="carte-systemes">
          {app.plateformes.map((systeme) => (
            <span key={systeme} title={NOMS_SYSTEMES[systeme]}>
              <IconeSysteme systeme={systeme} taille={16} />
            </span>
          ))}
        </span>
        <span className="carte-lien">
          {t('commun.decouvrir')} <ArrowRight size={16} aria-hidden />
        </span>
      </div>
    </Lien>
  );
}
