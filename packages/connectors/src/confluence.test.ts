import { describe, expect, it } from 'vitest';
import {
  confluencePageFromUrl,
  isConfluencePageUrl,
  isConfluenceShortLink,
  parseConfluenceId,
} from './confluence';

describe('adresses Confluence', () => {
  const page = (u: string) => confluencePageFromUrl(new URL(u));

  it('pages par identifiant, espace et titre', () => {
    expect(
      page('https://acme.atlassian.net/wiki/spaces/DOC/pages/123456/Guide+de+d%C3%A9marrage'),
    ).toEqual({ id: '123456' });
    expect(page('https://acme.atlassian.net/wiki/spaces/DOC/pages/edit-v2/987')).toEqual({
      id: '987',
    });
    expect(
      page('https://acme.atlassian.net/wiki/spaces/DOC/blog/2026/10/30/555/Nouveaut%C3%A9s'),
    ).toEqual({ id: '555' });
    expect(page('https://intranet.fr/confluence/pages/viewpage.action?pageId=42')).toEqual({
      id: '42',
    });
    expect(page('https://intranet.fr/display/OPS/Proc%C3%A9dure+d%27astreinte')).toEqual({
      space: 'OPS',
      title: "Procédure d'astreinte",
    });
    expect(page('https://acme.atlassian.net/wiki/spaces/DOC/overview')).toBeNull();
    expect(isConfluencePageUrl(new URL('https://intranet.fr/x?pageId=abc'))).toBe(false);
  });

  it('liens courts et identifiants seuls', () => {
    const short = new URL('https://acme.atlassian.net/wiki/x/AbCd');
    expect(page(short.href)).toBeNull();
    expect(isConfluenceShortLink(short)).toBe(true);
    expect(isConfluenceShortLink(new URL('https://acme.atlassian.net/wiki/spaces/X'))).toBe(false);
    expect(parseConfluenceId(' 123 ')).toBe('123');
    expect(parseConfluenceId('12a')).toBeNull();
  });
});
