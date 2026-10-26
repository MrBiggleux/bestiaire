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
