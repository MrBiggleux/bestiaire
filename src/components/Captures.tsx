import { useState } from 'react';
import type { Application } from '../data/applications';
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
            d'apparition à chaque nouvelle image. */}
        <img key={capture.fichier} src={`captures/${capture.fichier}`} alt={capture.legende} />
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
              <img src={`captures/${c.fichier}`} alt="" loading="lazy" />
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
