import { describe, expect, it } from 'vitest';
import publication from '../../publication.json';
import depots from '../../scripts/depots.json';
import { APPLICATIONS, APPLICATIONS_VISIBLES, PUBLICATION } from './applications';

describe('applications publiées', () => {
  it('publication.json donne un booléen pour chaque application du catalogue, et rien d’autre', () => {
    expect(Object.keys(publication.applications).sort()).toEqual(
      APPLICATIONS.map((app) => app.id).sort(),
    );
  });

  it('seules les applications publiées sont présentées, dans l’ordre du catalogue', () => {
    expect(APPLICATIONS_VISIBLES.map((app) => app.id)).toEqual(
      APPLICATIONS.filter((app) => PUBLICATION[app.id]).map((app) => app.id),
    );
  });
});

describe('captures', () => {
  it('existent toutes dans public/captures', () => {
    // `import.meta.glob` (Vite) liste les fichiers sans les charger.
    const presentes = new Set(
      Object.keys(import.meta.glob('../../public/captures/*.webp')).map((chemin) =>
        chemin.split('/').pop(),
      ),
    );
    const fichiers = APPLICATIONS.flatMap((app) => [
      ...app.captures,
      ...app.fonctions.flatMap((f) => (f.capture ? [f.capture] : [])),
    ]);
    expect(fichiers.filter((fichier) => !presentes.has(fichier))).toEqual([]);
  });
});

describe('chaque application du catalogue', () => {
  it('suit dans publication.json l’ordre du catalogue (pétales de l’emblème)', () => {
    expect(Object.keys(publication.applications)).toEqual(APPLICATIONS.map((app) => app.id));
  });

  const ids = APPLICATIONS.map((app) => app.id);

  it('a son icône dans public/apps', () => {
    const icones = new Set(
      Object.keys(import.meta.glob('../../public/apps/*.svg')).map((chemin) =>
        chemin.split('/').pop(),
      ),
    );
    expect(ids.filter((id) => !icones.has(`${id}.svg`))).toEqual([]);
  });

  it('a son dépôt dans scripts/depots.json', () => {
    expect(Object.keys(depots).sort()).toEqual([...ids].sort());
  });
});
