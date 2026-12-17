import { useEffect, useRef } from 'react';
import type { TerminalView } from './TerminalView';

export interface TerminalHostProps {
  view: TerminalView;
  className?: string;
  /** Donne le focus au terminal à l'affichage. */
  autoFocus?: boolean;
}

/**
 * Place d'un `TerminalView` à l'écran : l'émulateur y est accroché au montage, ajusté à
 * chaque changement de taille (une fois par image), décroché au démontage sans rien perdre.
 */
export function TerminalHost({ view, className, autoFocus }: TerminalHostProps) {
  const ref = useRef<HTMLDivElement>(null);

  useEffect(() => {
    const host = ref.current;
    if (!host) return;
    view.attach(host);
    if (autoFocus) view.focus();
    let frame = 0;
    // Astuce React : ResizeObserver suit la taille du panneau (déplacé, redimensionné,
    // replié) ; requestAnimationFrame regroupe les mesures d'une même image.
    const observer = new ResizeObserver(() => {
      cancelAnimationFrame(frame);
      frame = requestAnimationFrame(() => view.fit());
    });
    observer.observe(host);
    return () => {
      observer.disconnect();
      cancelAnimationFrame(frame);
      view.detach();
    };
  }, [view, autoFocus]);

  return <div ref={ref} className={className ? `bl-terminal ${className}` : 'bl-terminal'} />;
}
