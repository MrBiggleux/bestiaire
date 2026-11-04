import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { flameFromSamples, groupOf, splitStack } from './flame';
import { CallTree, FlameGraph, type FlameLabels } from './FlameGraph';

const labels: FlameLabels = {
  all: 'Tout',
  total: 'Total',
  self: 'Propre',
  calls: 'Appels',
  samples: 'Échantillons',
  errors: 'Erreurs',
  name: 'Nom',
  expand: 'Déplier',
  collapse: 'Replier',
};

const root = flameFromSamples(
  [
    ['Program.Main;Acme.Orders.OrderService.Load;Sql.Execute', 6],
    ['Program.Main;Render', 4],
  ].map(([stack, weight]) => ({ frames: splitStack(stack as string), weight: weight as number })),
);
const format = (value: number) => `${value} éch.`;

describe('graphe de flammes', () => {
  it('<CallTree> déplie le chemin le plus coûteux, au clavier', () => {
    const html = renderToStaticMarkup(
      <CallTree
        root={root}
        spans={false}
        search="sql"
        format={format}
        onFocus={() => {}}
        labels={labels}
        locale="fr"
        className="profile-table"
      />,
    );
    expect(html).toContain('class="calltree profile-table"');
    expect(html).toContain('<th>Nom</th>');
    expect(html).toContain('Échantillons');
    expect(html).not.toContain('p95');
    // Main, Load, Execute (déplié) puis Render.
    expect(html.match(/class="tree-label/g)).toHaveLength(4);
    expect(html).toContain('aria-expanded="true" aria-label="Replier"');
    expect(html).toContain('<tr class="match">');
    expect(html).toContain('6 éch.');
  });

  it('<FlameGraph> sans largeur connue ne dessine rien (mesurée au montage)', () => {
    const html = renderToStaticMarkup(
      <FlameGraph
        root={root}
        focus=""
        onFocus={() => {}}
        search=""
        color="service"
        format={format}
        centiles={false}
        labels={labels}
        locale="fr"
      />,
    );
    expect(html).toBe(
      '<div class="bl-flame flame-scroll"><div class="flame" style="height:22px"></div></div>',
    );
  });

  it('regroupe les cadres par espace de noms, les spans par service', () => {
    expect(groupOf({ ...root, name: 'Acme.Orders.OrderService.Load(int)', service: '' })).toBe(
      'Acme.Orders',
    );
    expect(groupOf({ ...root, name: 'x', service: 'api' })).toBe('api');
  });
});
