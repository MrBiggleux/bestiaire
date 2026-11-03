// Graphe de flammes et arbre d'appels (repris de Loginu `src/components/FlameGraph.tsx` et
// du `CallTree` de `panels/ProfilePanel.tsx`, 5b783b6), sans store : textes, langue et mise
// en forme des valeurs passés en props. Mise en forme : `flame.css` (variables `--flame-*`).

import { useEffect, useMemo, useState, type CSSProperties } from 'react';
import {
  flameLayout,
  groupOf,
  hottestPath,
  nameMatches,
  nodeAt,
  operationClass,
  OTHERS,
  pathNames,
  serviceColor,
  type FlameNode,
  type FlameRect,
} from './flame';
import { formatPercent } from './text';

const ROW = 22;
/** Largeur minimale d'un nœud affiché, en pixels. */
const MIN_PX = 1.5;
/** Largeur à partir de laquelle le nom s'écrit dans le rectangle. */
const LABEL_PX = 36;
/** Couleurs des groupes (`--flame-1` à `--flame-6`) : services et espaces de noms. */
export const FLAME_COLORS = 6;

/** Couleur des rectangles : type d'opération (HTTP, SQL…) ou service / espace de noms. */
export type FlameColor = 'operation' | 'service';

/** Textes du graphe et de l'arbre d'appels, traduits par l'application. */
export interface FlameLabels {
  /** Racine virtuelle (« Tout »). */
  all: string;
  total: string;
  self: string;
  /** Appels (spans). */
  calls: string;
  /** Échantillons (piles). */
  samples: string;
  errors: string;
  /** En-tête de la colonne des noms (arbre d'appels). */
  name: string;
  expand: string;
  collapse: string;
}

export interface FlameGraphProps {
  root: FlameNode;
  /** Chemin du nœud zoomé (`""` : la racine). */
  focus: string;
  onFocus: (path: string) => void;
  search: string;
  color: FlameColor;
  /** Valeur lisible : durée ou nombre d'échantillons. */
  format: (value: number) => string;
  /** Spans : durées p50 / p95 dans l'infobulle. */
  centiles: boolean;
  labels: FlameLabels;
  /** Langue des nombres et des pourcentages. */
  locale: string;
}

/**
 * Graphe de flammes : chaque rectangle est un chemin d'appel, sa largeur son temps total ; la
 * racine en haut, les appels en dessous. Un clic (ou Entrée) zoome sur un nœud (ses ancêtres
 * restent en haut, pour remonter) ; la recherche met en évidence les nœuds dont le nom
 * correspond. Les rectangles gardent leur clé d'un zoom à l'autre : la transition CSS de leur
 * position et de leur largeur anime le zoom (sans animation si « réduire les animations »).
 * Son alternative au clavier et en tableau est <CallTree>.
 *
 * Réutilisable : profil des traces (spans) comme profil CPU (piles échantillonnées).
 */
export function FlameGraph({
  root,
  focus,
  onFocus,
  search,
  color,
  format,
  centiles,
  labels,
  locale,
}: FlameGraphProps) {
  const [element, setElement] = useState<HTMLDivElement | null>(null);
  const width = useWidth(element);
  const [hover, setHover] = useState<{ rect: FlameRect; x: number; y: number } | null>(null);
  const rects = useMemo(
    () => (width > 0 ? flameLayout(root, focus, MIN_PX / width) : []),
    [root, focus, width],
  );
  const depth = rects.reduce((max, r) => Math.max(max, r.depth), 0) + 1;
  const focused = nodeAt(root, focus).length - 1;

  return (
    <div className="bl-flame flame-scroll" ref={setElement} onMouseLeave={() => setHover(null)}>
      <div className="flame" style={{ height: depth * ROW }}>
        {rects.map((r) => {
          const px = r.width * width;
          const matched = nameMatches(r.node, search);
          const classes = [
            'flame-node',
            colorClass(r.node, color),
            r.depth < focused ? 'ancestor' : '',
            r.depth === focused && focus ? 'focused' : '',
            search ? (matched ? 'match' : 'dim') : '',
            r.node.errors > 0 ? 'has-errors' : '',
            r.node.name === OTHERS ? 'others' : '',
          ];
          const style: CSSProperties & Record<'--c', string> = {
            left: `${r.x * 100}%`,
            width: `${r.width * 100}%`,
            top: r.depth * ROW,
            '--c':
              color === 'service' || !r.node.operation
                ? `var(--flame-${serviceColor(groupOf(r.node), FLAME_COLORS) + 1})`
                : '',
          };
          const name = r.depth === 0 ? labels.all : r.node.name;
          return (
            <button
              key={r.path || 'root'}
              className={classes.filter(Boolean).join(' ')}
              style={style}
              aria-label={`${name} · ${format(r.node.total)} · ${formatPercent(r.node.total, root.total, locale)}`}
              onClick={() => onFocus(r.path === focus ? parentOf(r.path) : r.path)}
              onMouseMove={(e) => setHover({ rect: r, x: e.clientX, y: e.clientY })}
            >
              {px >= LABEL_PX && (
                <span>
                  {r.depth === 0 ? `${labels.all} · ${format(r.node.total)}` : r.node.name}
                </span>
              )}
            </button>
          );
        })}
      </div>
      {hover && (
        <FlameTip
          rect={hover.rect}
          x={hover.x}
          y={hover.y}
          rootTotal={root.total}
          format={format}
          centiles={centiles}
          labels={labels}
          locale={locale}
        />
      )}
    </div>
  );
}

/** Largeur d'un élément, suivie au redimensionnement (l'élément arrive par un callback ref). */
function useWidth(element: HTMLElement | null) {
  const [width, setWidth] = useState(0);
  useEffect(() => {
    if (!element) return;
    const observer = new ResizeObserver(([entry]) => setWidth(Math.floor(entry.contentRect.width)));
    observer.observe(element);
    return () => observer.disconnect();
  }, [element]);
  return width;
}

/** Chemin du parent : un clic sur le nœud zoomé remonte d'un cran. */
const parentOf = (path: string) => path.split('.').slice(0, -1).join('.');

function colorClass(node: FlameNode, color: FlameColor) {
  if (color === 'service' || !node.operation) return 'by-service';
  return `op-${operationClass(node.operation)}`;
}

function FlameTip({
  rect,
  x,
  y,
  rootTotal,
  format,
  centiles,
  labels,
  locale,
}: {
  rect: FlameRect;
  x: number;
  y: number;
  rootTotal: number;
  format: (value: number) => string;
  centiles: boolean;
  labels: FlameLabels;
  locale: string;
}) {
  const n = rect.node;
  // Près du bord droit ou bas de la fenêtre : la carte passe de l'autre côté du pointeur.
  const left = x + 280 > window.innerWidth ? x - 276 : x + 14;
  const top = y + 150 > window.innerHeight ? y - 140 : y + 14;
  return (
    <div className="flame-tip" style={{ left, top }}>
      <strong>{n.name || labels.all}</strong>
      {n.service && <span className="muted">{n.service}</span>}
      <dl>
        <dt>{labels.total}</dt>
        <dd>
          {format(n.total)} <em>{formatPercent(n.total, rootTotal, locale)}</em>
        </dd>
        <dt>{labels.self}</dt>
        <dd>{format(n.selfTime)}</dd>
        <dt>{centiles ? labels.calls : labels.samples}</dt>
        <dd>{n.count.toLocaleString(locale)}</dd>
        {centiles && n.count > 0 && n.p95 > 0 && (
          <>
            <dt>p50 / p95</dt>
            <dd>
              {format(n.p50)} / {format(n.p95)}
            </dd>
          </>
        )}
        {n.errors > 0 && (
          <>
            <dt>{labels.errors}</dt>
            <dd className="error">{n.errors.toLocaleString(locale)}</dd>
          </>
        )}
      </dl>
    </div>
  );
}

type SortKey = 'total' | 'selfTime' | 'count' | 'p95';

export interface CallTreeProps {
  root: FlameNode;
  /** Spans : colonne p95 et « appels » ; piles : « échantillons ». */
  spans: boolean;
  search: string;
  format: (value: number) => string;
  /** Un nom choisi (clic, Entrée) : zoom du graphe sur ce chemin. */
  onFocus: (path: string) => void;
  labels: FlameLabels;
  locale: string;
  /** Classe ajoutée au tableau (mise en forme commune aux tableaux de l'application). */
  className?: string;
}

/**
 * Arbre d'appels : les mêmes chemins que le graphe de flammes, en tableau triable, utilisable
 * au clavier (boutons pour déplier et pour zoomer). Le chemin le plus coûteux est déplié à
 * l'ouverture.
 */
export function CallTree({
  root,
  spans,
  search,
  format,
  onFocus,
  labels,
  locale,
  className,
}: CallTreeProps) {
  const [sort, setSort] = useState<SortKey>('total');
  // Branches dépliées, par noms d'appels (comme le zoom) ; à l'ouverture, le chemin le
  // plus coûteux.
  const hottest = useMemo(
    () => new Set(hottestPath(root).map((path) => keyOf(pathNames(root, path)))),
    [root],
  );
  const [expanded, setExpanded] = useState<Set<string> | null>(null);
  const open = expanded ?? hottest;
  const rows = useMemo(() => {
    const out: { node: FlameNode; path: string; key: string; depth: number }[] = [];
    const walk = (node: FlameNode, path: string, names: string[], depth: number) => {
      const order = node.children
        .map((child, i) => ({ child, i }))
        .sort((a, b) => b.child[sort] - a.child[sort]);
      for (const { child, i } of order) {
        const childPath = path ? `${path}.${i}` : String(i);
        const childNames = [...names, child.name];
        const key = keyOf(childNames);
        out.push({ node: child, path: childPath, key, depth });
        if (open.has(key)) walk(child, childPath, childNames, depth + 1);
      }
    };
    walk(root, '', [], 0);
    return out;
  }, [root, sort, open]);

  const toggle = (key: string) => {
    const next = new Set(open);
    if (next.has(key)) next.delete(key);
    else next.add(key);
    setExpanded(next);
  };
  const header = (key: SortKey, label: string) => (
    <th
      className={`num sortable${sort === key ? ' sorted' : ''}`}
      aria-sort={sort === key ? 'descending' : undefined}
    >
      <button className="sort" onClick={() => setSort(key)}>
        {label}
      </button>
    </th>
  );

  return (
    <div className="bl-flame calltree-scroll">
      <table className={['calltree', className].filter(Boolean).join(' ')}>
        <thead>
          <tr>
            <th>{labels.name}</th>
            {header('total', labels.total)}
            {header('selfTime', labels.self)}
            {header('count', spans ? labels.calls : labels.samples)}
            {spans && header('p95', 'p95')}
          </tr>
        </thead>
        <tbody>
          {rows.map(({ node, path, key, depth }) => {
            const leaf = node.children.length === 0;
            const lower = search.toLowerCase();
            const matched = !!search && node.name.toLowerCase().includes(lower);
            return (
              <tr key={key} className={matched ? 'match' : ''}>
                <td>
                  <div className="tree-name" style={{ paddingLeft: depth * 14 }}>
                    <button
                      className="tree-toggle"
                      disabled={leaf}
                      onClick={() => toggle(key)}
                      aria-expanded={leaf ? undefined : open.has(key)}
                      aria-label={open.has(key) ? labels.collapse : labels.expand}
                    >
                      {leaf ? null : <Chevron down={open.has(key)} />}
                    </button>
                    <button
                      className={`tree-label${node.name === OTHERS ? ' muted' : ''}`}
                      title={node.name}
                      onClick={() => onFocus(path)}
                    >
                      {node.name}
                    </button>
                    {node.errors > 0 && <span className="error-count">{node.errors}</span>}
                  </div>
                </td>
                <td className="num total">
                  <span className="bar" style={{ width: `${(node.total / root.total) * 100}%` }} />
                  {format(node.total)}
                </td>
                <td className="num">{format(node.selfTime)}</td>
                <td className="num">{node.count.toLocaleString(locale)}</td>
                {spans && <td className="num">{node.p95 > 0 ? format(node.p95) : ''}</td>}
              </tr>
            );
          })}
        </tbody>
      </table>
    </div>
  );
}

/** Chevron (même tracé que `ChevronDown` / `ChevronRight` de Lucide), sans dépendance. */
function Chevron({ down }: { down: boolean }) {
  return (
    <svg
      width={12}
      height={12}
      viewBox="0 0 24 24"
      fill="none"
      stroke="currentColor"
      strokeWidth={2}
      strokeLinecap="round"
      strokeLinejoin="round"
      aria-hidden="true"
    >
      <path d={down ? 'm6 9 6 6 6-6' : 'm9 18 6-6-6-6'} />
    </svg>
  );
}

/** Clé d'un chemin par noms (séparateur absent des noms). */
const keyOf = (names: string[]) => names.join('\u001f');
