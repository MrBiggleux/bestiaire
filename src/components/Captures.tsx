import { ChevronLeft, ChevronRight, X } from 'lucide-react';
import { useEffect, useRef, useState } from 'react';
import type { Application } from '../data/applications';
import { useT } from '../i18n';
import { IconeApp } from './IconeApp';

/**
 * Captures d'écran d'une application : une grande image, des miniatures, et un agrandissement
 * plein écran (<dialog> natif : Échap, piège du focus et fond assombri fournis par le
 * navigateur).
 */
export function Captures({ app }: { app: Application }) {
  const t = useT();
  const [active, setActive] = useState(0);
  const [agrandie, setAgrandie] = useState(false);
  const dialogue = useRef<HTMLDialogElement>(null);
  const captures = app.captures;

  useEffect(() => {
    const d = dialogue.current;
    if (!d) return;
    if (agrandie && !d.open) d.showModal();
    if (!agrandie && d.open) d.close();
  }, [agrandie]);

  if (captures.length === 0) {
    return (
      <div className="captures-vide" data-app={app.id}>
        <IconeApp app={app} taille={96} />
        <p>{t('captures.aVenir')}</p>
      </div>
    );
  }

  const decaler = (pas: number) => setActive((i) => (i + pas + captures.length) % captures.length);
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

      <dialog
        ref={dialogue}
        className="visionneuse"
        onClose={() => setAgrandie(false)}
        onClick={(e) => {
          // Un clic sur le fond (le <dialog> lui-même, hors de l'image) ferme la visionneuse.
          if (e.target === e.currentTarget) setAgrandie(false);
        }}
        onKeyDown={(e) => {
          if (e.key === 'ArrowRight') decaler(1);
          if (e.key === 'ArrowLeft') decaler(-1);
        }}
      >
        <img src={`captures/${capture.fichier}`} alt={capture.legende} />
        <div className="visionneuse-barre">
          {captures.length > 1 && (
            <button
              type="button"
              className="bouton-icone"
              onClick={() => decaler(-1)}
              aria-label={t('captures.precedente')}
            >
              <ChevronLeft size={20} aria-hidden />
            </button>
          )}
          <span>{capture.legende}</span>
          {captures.length > 1 && (
            <button
              type="button"
              className="bouton-icone"
              onClick={() => decaler(1)}
              aria-label={t('captures.suivante')}
            >
              <ChevronRight size={20} aria-hidden />
            </button>
          )}
          <button
            type="button"
            className="bouton-icone"
            onClick={() => setAgrandie(false)}
            aria-label={t('captures.fermer')}
          >
            <X size={20} aria-hidden />
          </button>
        </div>
      </dialog>
    </div>
  );
}
