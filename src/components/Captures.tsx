import { useState } from 'react';
import { HAUTEUR_CAPTURE, LARGEUR_CAPTURE, type Application } from '../data/applications';
import { useT } from '../i18n';
import { IconeApp } from './IconeApp';
import { Visionneuse } from './Visionneuse';

/**
 * Captures d'écran d'une application : une grande image, des miniatures, et un agrandissement
 * plein écran (`Visionneuse`).
 */
export function Captures({ app }: { app: Application }) {
  const t = useT();
  const [active, setActive] = useState(0);
  const [agrandie, setAgrandie] = useState(false);
  const captures = app.captures;

  if (captures.length === 0) {
    return (
      <div className="captures-vide" data-app={app.id}>
        <IconeApp app={app} taille={96} />
        <p>{t('captures.aVenir')}</p>
      </div>
    );
  }

  const capture = captures[active];

  return (
    <div className="captures">
      <button
        type="button"
        className="capture-principale"
        onClick={() => setAgrandie(true)}
        aria-label={t('captures.agrandir', { legende: capture.legende })}
      >
        {/* Astuce React : changer la `key` recrée l'élément, ce qui rejoue l'animation CSS
            d'apparition à chaque nouvelle image. `fetchPriority="high"` : c'est la plus grande
            image de la page, le navigateur la demande avant les autres. */}
        <img
          key={capture.fichier}
          src={`captures/${capture.fichier}`}
          alt={capture.legende}
          width={LARGEUR_CAPTURE}
          height={HAUTEUR_CAPTURE}
          fetchPriority="high"
          decoding="async"
        />
      </button>
      <p className="capture-legende">{capture.legende}</p>
      {captures.length > 1 && (
        <div className="capture-miniatures" role="tablist" aria-label={t('captures.liste')}>
          {captures.map((c, i) => (
            <button
              key={c.fichier}
              type="button"
              role="tab"
              aria-selected={i === active}
              className="capture-miniature"
              onClick={() => setActive(i)}
            >
              <img
                src={`captures/${c.fichier}`}
                alt=""
                width={LARGEUR_CAPTURE}
                height={HAUTEUR_CAPTURE}
                loading="lazy"
                decoding="async"
              />
            </button>
          ))}
        </div>
      )}

      <Visionneuse
        images={captures}
        index={agrandie ? active : null}
        onIndex={setActive}
        onFermer={() => setAgrandie(false)}
      />
    </div>
  );
}
