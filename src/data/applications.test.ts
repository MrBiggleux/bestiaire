import { describe, expect, it } from 'vitest';
import { APPLICATIONS, APPLICATIONS_VISIBLES } from './applications';

describe('applications visibles', () => {
  it('ne garde que les applications présentées, dans l’ordre du catalogue', () => {
    expect(APPLICATIONS_VISIBLES.every((app) => app.visible)).toBe(true);
    expect(APPLICATIONS_VISIBLES.map((app) => app.id)).toEqual(
      APPLICATIONS.filter((app) => app.visible).map((app) => app.id),
    );
  });

  it('masque Galerisu et Kodama pour le moment', () => {
    const visibles = APPLICATIONS_VISIBLES.map((app) => app.id);
    expect(visibles).not.toContain('galerisu');
    expect(visibles).not.toContain('kodama');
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
