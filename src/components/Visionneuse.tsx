import { ChevronLeft, ChevronRight, X } from 'lucide-react';
import { useEffect, useRef } from 'react';
import type { Capture } from '../data/applications';
import { useT } from '../i18n';

/**
 * Agrandissement plein écran d'une série de captures (<dialog> natif : Échap, piège du focus
 * et fond assombri fournis par le navigateur). Fermée quand `index` est `null`.
 *
 * Astuce React : le composant ne garde aucun état ; c'est le parent qui décide de l'image
 * affichée (`index`), ce qui permet à la galerie et à la visionneuse de rester synchronisées.
 */
export function Visionneuse({
  images,
  index,
  onIndex,
  onFermer,
}: {
  images: Capture[];
  index: number | null;
  onIndex: (index: number) => void;
  onFermer: () => void;
}) {
  const t = useT();
  const dialogue = useRef<HTMLDialogElement>(null);
  const ouverte = index !== null;

  useEffect(() => {
    const d = dialogue.current;
    if (!d) return;
    if (ouverte && !d.open) d.showModal();
    if (!ouverte && d.open) d.close();
  }, [ouverte]);

  const image = images[index ?? 0];
  const decaler = (pas: number) => {
    if (index !== null) onIndex((index + pas + images.length) % images.length);
  };

  return (
    <dialog
      ref={dialogue}
      className="visionneuse"
      onClose={onFermer}
      onClick={(e) => {
        // Un clic sur le fond (le <dialog> lui-même, hors de l'image) ferme la visionneuse.
        if (e.target === e.currentTarget) onFermer();
      }}
      onKeyDown={(e) => {
        if (e.key === 'ArrowRight') decaler(1);
        if (e.key === 'ArrowLeft') decaler(-1);
      }}
    >
      {image && (
        <>
          <img
            key={image.fichier}
            src={`captures/${image.fichier}`}
            alt={image.legende}
            decoding="async"
          />
          <div className="visionneuse-barre">
            {images.length > 1 && (
              <button
                type="button"
                className="bouton-icone"
                onClick={() => decaler(-1)}
                aria-label={t('captures.precedente')}
              >
                <ChevronLeft size={20} aria-hidden />
              </button>
            )}
            <span>{image.legende}</span>
            {images.length > 1 && (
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
              onClick={onFermer}
              aria-label={t('captures.fermer')}
            >
              <X size={20} aria-hidden />
            </button>
          </div>
        </>
      )}
    </dialog>
  );
}
