import { Check, Maximize2 } from 'lucide-react';
import { memo, useMemo, useState } from 'react';
import {
  HAUTEUR_CAPTURE,
  LARGEUR_CAPTURE,
  type Application,
  type Capture,
  type Fonction,
} from '../data/applications';
import { useRevele } from '../hooks/useRevele';
import { useT } from '../i18n';
import { BadgeAVenir } from './BadgeAVenir';
import { IconePoint } from './IconePoint';
import { Visionneuse } from './Visionneuse';

/**
 * Fonctions clés d'une application : une rangée par fonction, texte d'un côté et capture de
 * l'autre (en alternance), qui apparaissent au défilement. Sans capture, une illustration
 * animée à l'icône de la fonction la remplace.
 */
export function FonctionsCles({ app }: { app: Application }) {
  const t = useT();
  const tete = useRevele<HTMLElement>();
  // Index de la capture agrandie, parmi les seules fonctions qui en ont une.
  const [agrandie, setAgrandie] = useState<number | null>(null);
  // Astuce React : `useMemo` garde le même tableau d'un rendu à l'autre, tant que
  // l'application (ou la langue) ne change pas.
  const captures = useMemo(
    () => app.fonctions.flatMap((f) => (f.capture ? [f.capture] : [])),
    [app.fonctions],
  );

  if (app.fonctions.length === 0) return null;

  return (
    <section className="section">
      <header ref={tete} className="section-tete a-reveler">
        <p className="surtitre">
          {app.nom}
          {app.statut === 'developpement' && (
            <span className="badge badge-dev">{t('commun.enDeveloppement')}</span>
          )}
        </p>
        <h2>{t('application.fonctions')}</h2>
      </header>
      <div className="fonctions">
        {app.fonctions.map((fonction, i) => (
          <LigneFonction
            key={fonction.titre}
            fonction={fonction}
            inverse={i % 2 === 1}
            agrandir={setAgrandie}
            rang={fonction.capture ? captures.indexOf(fonction.capture) : -1}
          />
        ))}
      </div>
      <Visionneuse
        images={captures}
        index={agrandie}
        onIndex={setAgrandie}
        onFermer={() => setAgrandie(null)}
      />
    </section>
  );
}

/**
 * Astuce React : `memo` évite de redessiner les rangées quand seule la visionneuse change ;
 * il faut pour cela des props stables (`setAgrandie` l'est, un nombre aussi).
 */
const LigneFonction = memo(function LigneFonction({
  fonction,
  inverse,
  agrandir,
  rang,
}: {
  fonction: Fonction;
  inverse: boolean;
  agrandir: (rang: number) => void;
  rang: number;
}) {
  const ref = useRevele<HTMLDivElement>();

  return (
    <div ref={ref} className={`fonction a-reveler${inverse ? ' fonction-inverse' : ''}`}>
      <div className="fonction-texte">
        <span className="point-icone">
          <IconePoint nom={fonction.icone} />
        </span>
        <h3>
          {fonction.titre}
          {fonction.aVenir && <BadgeAVenir />}
        </h3>
        <p>{fonction.texte}</p>
        <ul className="fonction-puces">
          {fonction.puces.map((puce) => (
            <li key={puce}>
              <Check size={16} aria-hidden />
              {puce}
            </li>
          ))}
        </ul>
      </div>
      {fonction.capture ? (
        <CaptureFonction capture={fonction.capture} onClick={() => agrandir(rang)} />
      ) : (
        <div className="fonction-illustration" aria-hidden>
          <span className="fonction-onde" />
          <span className="fonction-onde" />
          <span className="fonction-onde" />
          <span className="fonction-medaillon">
            <IconePoint nom={fonction.icone} taille={44} />
          </span>
        </div>
      )}
    </div>
  );
});

function CaptureFonction({ capture, onClick }: { capture: Capture; onClick: () => void }) {
  const t = useT();
  return (
    <button
      type="button"
      className="fonction-capture"
      onClick={onClick}
      aria-label={t('captures.agrandir', { legende: capture.legende })}
    >
      <img
        src={`captures/${capture.fichier}`}
        alt={capture.legende}
        width={LARGEUR_CAPTURE}
        height={HAUTEUR_CAPTURE}
        loading="lazy"
        decoding="async"
      />
      <span className="fonction-agrandir" aria-hidden>
        <Maximize2 size={16} />
      </span>
    </button>
  );
}
