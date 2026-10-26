import { describe, expect, it } from 'vitest';
import { APPLICATIONS, APPLICATIONS_VISIBLES } from './applications';

describe('applications visibles', () => {
  it('ne garde que les applications présentées, dans l’ordre du catalogue', () => {
    expect(APPLICATIONS_VISIBLES.every((app) => app.visible)).toBe(true);
    expect(APPLICATIONS_VISIBLES.map((app) => app.id)).toEqual(
      APPLICATIONS.filter((app) => app.visible).map((app) => app.id),
    );
  });

  it('masque Galerisu pour le moment', () => {
    expect(APPLICATIONS_VISIBLES.some((app) => app.id === 'galerisu')).toBe(false);
  });
});
