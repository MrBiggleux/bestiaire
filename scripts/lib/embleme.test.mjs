import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import { lirePublication } from './publication.mjs';
import { couleursEmbleme, emblemeSvg } from './embleme.mjs';

const CSS = `
:root,
[data-kind='dark'] {
  --accent: #f6c65b;
}
[data-kind='light'] {
  --accent: #c58a1c;
}
[data-app='a'] {
  --app-1: #111111;
  --app-2: #222222;
}
[data-app='b'] {
  --app-1: #333;
}
`;

describe('emblème', () => {
  it('prend la couleur de chaque application et l’or du thème sombre', () => {
    expect(couleursEmbleme(CSS, ['a', 'b'])).toEqual({
      petales: [
        { id: 'a', couleur: '#111111' },
        { id: 'b', couleur: '#333' },
      ],
      coeur: '#f6c65b',
    });
  });

  it('refuse une application sans couleur', () => {
    expect(() => couleursEmbleme(CSS, ['a', 'c'])).toThrow('« c »');
  });

  it('répartit les pétales sur le cercle', () => {
    const svg = emblemeSvg(couleursEmbleme(CSS, ['a', 'b']));
    expect(svg.match(/<ellipse/g)).toHaveLength(2);
    expect(svg).toContain('fill="#333" transform="rotate(180)"');
    expect(svg).toContain('<circle r="6" fill="#f6c65b"/>');
    const sept = emblemeSvg({
      petales: Array.from({ length: 7 }, (_, i) => ({ id: `${i}`, couleur: '#000' })),
      coeur: '#fff',
    });
    expect(sept).toContain('rotate(51.429)');
  });

  it('a un pétale par application publiée du site', async () => {
    const publication = await lirePublication();
    const css = readFileSync(new URL('../../src/styles/themes.css', import.meta.url), 'utf8');
    const publiees = Object.keys(publication).filter((id) => publication[id]);
    const svg = emblemeSvg(couleursEmbleme(css, publiees));
    expect(svg.match(/<ellipse/g)).toHaveLength(publiees.length);
    // La copie suivie par Git (README, onglet) : `npm run embleme` la remet à jour.
    const fichier = readFileSync(new URL('../../public/bestiaire.svg', import.meta.url), 'utf8');
    expect(fichier, 'public/bestiaire.svg périmé : npm run embleme').toBe(svg);
  });
});
