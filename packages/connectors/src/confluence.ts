// Adresses de pages Confluence, comme `bestiaire_connectors::confluence::refs`. Repris d'Inkoi
// `src/lib/confluence.ts` (d5ddf2a), avec la page désignée (identifiant ou espace + titre).

/** Page désignée par une adresse : par son identifiant, ou par son espace et son titre. */
export type ConfluencePageRef = { id: string } | { space: string; title: string };

const NUMERIC = /^\d+$/;

/** Identifiant de page seul (`123456`). Même règle que `parse_page_id`. */
export const parseConfluenceId = (input: string): string | null =>
  NUMERIC.test(input.trim()) ? input.trim() : null;

const decode = (segment: string) => {
  try {
    return decodeURIComponent(segment.replace(/\+/g, ' '));
  } catch {
    return segment;
  }
};

/**
 * Page désignée par une adresse Confluence : `…/pages/123`, `…/pages/edit-v2/123`,
 * `…/blog/a/m/j/123`, `?pageId=123` ou `/display/ESPACE/Titre`. `null` sinon (les liens courts
 * `/x/…` compris : voir `isConfluenceShortLink`).
 */
export function confluencePageFromUrl(url: URL): ConfluencePageRef | null {
  const pageId = url.searchParams.get('pageId');
  if (pageId !== null) return NUMERIC.test(pageId) ? { id: pageId } : null;
  const segments = url.pathname.split('/').filter(Boolean).map(decode);
  const at = (name: string) => segments.indexOf(name);
  const pages = at('pages');
  if (pages >= 0) {
    const id = segments.slice(pages + 1, pages + 3).find((s) => NUMERIC.test(s));
    return id ? { id } : null;
  }
  const blog = at('blog');
  if (blog >= 0) {
    const id = segments[blog + 4];
    return id && NUMERIC.test(id) ? { id } : null;
  }
  const display = at('display');
  if (display >= 0 && segments[display + 1] && segments[display + 2])
    return { space: segments[display + 1], title: segments[display + 2] };
  return null;
}

export const isConfluencePageUrl = (url: URL): boolean => confluencePageFromUrl(url) !== null;

/** Lien court de Confluence Cloud (`…/wiki/x/AbCd`), que seul le navigateur sait résoudre. */
export function isConfluenceShortLink(url: URL): boolean {
  const segments = url.pathname.split('/');
  return segments.some((s, i) => s === 'x' && !!segments[i + 1]);
}
