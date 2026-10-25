import type { ReactNode } from 'react';
import { analyserMarkdown, type ElementListe, type Morceau } from '../lib/markdown';

function Texte({ morceaux }: { morceaux: Morceau[] }) {
  return morceaux.map((m, i) =>
    m.type === 'gras' ? (
      <strong key={i}>{m.texte}</strong>
    ) : m.type === 'code' ? (
      <code key={i}>{m.texte}</code>
    ) : (
      m.texte
    ),
  );
}

function Liste({ elements }: { elements: ElementListe[] }): ReactNode {
  return (
    <ul>
      {elements.map((element, i) => (
        <li key={i}>
          <Texte morceaux={element.texte} />
          {element.enfants.length > 0 && <Liste elements={element.enfants} />}
        </li>
      ))}
    </ul>
  );
}

/**
 * Notes de version, depuis leur Markdown (src/lib/markdown.ts). Les titres de niveau 1 à 3
 * deviennent des <h4>, les suivants des <h5> : la page fournit déjà les titres de rang
 * supérieur (application, version).
 *
 * Astuce React : un composant peut renvoyer un tableau d'éléments (ici `Texte`) ; chacun
 * porte alors une `key`, comme dans un `map` ordinaire.
 */
export function NotesVersion({ texte }: { texte: string }) {
  const blocs = analyserMarkdown(texte);
  return (
    <div className="notes-version">
      {blocs.map((bloc, i) => {
        if (bloc.type === 'titre') {
          const Titre = bloc.niveau <= 3 ? 'h4' : 'h5';
          return (
            <Titre key={i}>
              <Texte morceaux={bloc.texte} />
            </Titre>
          );
        }
        if (bloc.type === 'liste') return <Liste key={i} elements={bloc.elements} />;
        return (
          <p key={i}>
            <Texte morceaux={bloc.texte} />
          </p>
        );
      })}
    </div>
  );
}
