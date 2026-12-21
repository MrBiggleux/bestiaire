import { ACCESSORIES, ACCESSORY_HEIGHT, ACCESSORY_WIDTH } from './accessories';
import type { Occasion } from './calendar';

/**
 * Accessoire de saison posé sur le logo de l'application. À placer dans un conteneur
 * `.seasonal-logo` (seasons.css) qui porte aussi le logo ; place et inclinaison réglables par
 * les variables `--season-accessory-*`. Décoratif : caché des lecteurs d'écran.
 *
 * Astuce React : `key={occasion}` sur ce composant (côté appelant) le recrée quand l'occasion
 * change, ce qui rejoue l'animation d'arrivée.
 */
export function SeasonalAccessory({ occasion }: { occasion: Occasion }) {
  return (
    <svg
      className={`seasonal-accessory seasonal-accessory-${occasion}`}
      viewBox={`0 0 ${ACCESSORY_WIDTH} ${ACCESSORY_HEIGHT}`}
      aria-hidden="true"
      focusable="false"
    >
      {ACCESSORIES[occasion].map((part, i) => (
        <path key={i} d={part.d} style={{ fill: `var(--season-${part.tone})` }} />
      ))}
    </svg>
  );
}
