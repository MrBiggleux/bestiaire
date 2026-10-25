import { Apple } from 'lucide-react';
import type { Systeme } from '../lib/telechargements';

/** Pictogrammes des systèmes, dessinés au trait comme les icônes lucide du reste du site. */
export function IconeSysteme({ systeme, taille = 18 }: { systeme: Systeme; taille?: number }) {
  if (systeme === 'macos') return <Apple size={taille} aria-hidden />;
  if (systeme === 'windows')
    return (
      <svg
        width={taille}
        height={taille}
        viewBox="0 0 24 24"
        fill="none"
        stroke="currentColor"
        strokeWidth="2"
        strokeLinejoin="round"
        aria-hidden
      >
        <path d="M3 5.5 10.5 4.5v7H3zM13.5 4l7.5-1v8.5h-7.5zM3 13h7.5v6.5L3 18.5zM13.5 13H21v8l-7.5-1z" />
      </svg>
    );
  // Linux : une silhouette de manchot simplifiée.
  return (
    <svg
      width={taille}
      height={taille}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth="2"
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden
    >
      <path d="M12 2.5c-2.6 0-4 2.1-4 4.8 0 1.6-.6 2.8-1.6 4.3C5.2 13.4 4.5 15.4 5 17.5" />
      <path d="M12 2.5c2.6 0 4 2.1 4 4.8 0 1.6.6 2.8 1.6 4.3 1.2 1.8 1.9 3.8 1.4 5.9" />
      <path d="M9.5 12.5c-.8 1.5-1 3.3-.5 5M14.5 12.5c.8 1.5 1 3.3.5 5" />
      <path d="M4 19.5c1.2-1.4 3.4-1.8 4.8-.7l.7 2.2H5c-.8 0-1.4-.7-1-1.5zM20 19.5c-1.2-1.4-3.4-1.8-4.8-.7l-.7 2.2H19c.8 0 1.4-.7 1-1.5z" />
      <path d="M10.5 7.5h.01M13.5 7.5h.01M11 9.5l1 .8 1-.8" />
    </svg>
  );
}
