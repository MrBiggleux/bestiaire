import { useMemo, type ReactNode } from 'react';
import { infoLangue, type Langue } from '../i18n';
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
 * supérieur (application, version). `langue` : celle du texte (attribut `lang`, pour les
 * lecteurs d'écran et la césure), quand ce n'est pas forcément celle de la page.
 *
 * Astuce React : un composant peut renvoyer un tableau d'éléments (ici `Texte`) ; chacun
 * porte alors une `key`, comme dans un `map` ordinaire.
 */
export function NotesVersion({ texte, langue }: { texte: string; langue?: Langue }) {
  // Astuce React : `useMemo` garde le résultat de l'analyse d'un rendu à l'autre, tant que le
  // texte ne change pas. Sans lui, le Markdown serait analysé de nouveau à chaque rendu du
  // parent (changement de thème, de langue de l'interface, ouverture d'un dépliant…).
  const blocs = useMemo(() => analyserMarkdown(texte), [texte]);
  return (
    <div className="notes-version" lang={langue && infoLangue(langue).locale}>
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
