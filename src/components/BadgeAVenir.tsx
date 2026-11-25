import { useT } from '../i18n';

/** Pastille d'une fonction pas encore dans une version publiée (elle est sur `main`). */
export function BadgeAVenir() {
  const t = useT();
  return (
    <span className="badge badge-avenir" title={t('application.aVenirAide')}>
      {t('application.aVenir')}
    </span>
  );
}
