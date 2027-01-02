import { createHash } from 'node:crypto';
import { readFile } from 'node:fs/promises';
import { describe, expect, it } from 'vitest';
import { avecPolitique, empreintesDesScripts, politiqueDeContenu } from './csp.mjs';

const page = (tete) =>
  `<!doctype html>\n<html>\n  <head>\n    <meta charset="UTF-8" />\n${tete}\n  </head>\n  <body><div id="root"></div></body>\n</html>\n`;

describe('empreintesDesScripts', () => {
  it('donne l’empreinte du texte exact de chaque script en ligne', () => {
    const code = "\n      document.documentElement.dataset.kind = 'dark';\n    ";
    const attendue = createHash('sha256').update(code).digest('base64');
    expect(empreintesDesScripts(page(`    <script>${code}</script>`))).toEqual([
      `'sha256-${attendue}'`,
    ]);
  });

  it('ignore les scripts chargés depuis un fichier', () => {
    const html = page(
      '    <script type="module" crossorigin src="./assets/index-abc.js"></script>\n' +
        '    <script src=./theme.js></script>',
    );
    expect(empreintesDesScripts(html)).toEqual([]);
  });
});

describe('politiqueDeContenu', () => {
  it('n’accepte que les fichiers du site et les scripts en ligne connus', () => {
    const politique = politiqueDeContenu(page('    <script>a()</script>'));
    const empreinte = createHash('sha256').update('a()').digest('base64');
    expect(politique.split('; ')).toEqual([
      "default-src 'none'",
      `script-src 'self' 'sha256-${empreinte}'`,
      "style-src 'self'",
      "img-src 'self' data:",
      "connect-src 'self'",
      "base-uri 'none'",
      "form-action 'none'",
    ]);
  });

  it('n’ouvre jamais la porte aux scripts ou aux styles en ligne quelconques', () => {
    const politique = politiqueDeContenu(page(''));
    expect(politique).toContain("script-src 'self';");
    expect(politique).not.toContain('unsafe');
    expect(politique).not.toMatch(/https?:|\*/);
  });
});

describe('avecPolitique', () => {
  it('pose la politique juste après l’encodage, avant les scripts', () => {
    const html = avecPolitique(page('    <script>a()</script>'));
    const encodage = html.indexOf('<meta charset');
    const politique = html.indexOf('http-equiv="Content-Security-Policy"');
    expect(politique).toBeGreaterThan(encodage);
    expect(politique).toBeLessThan(html.indexOf('<script'));
    expect(html.match(/Content-Security-Policy/g)).toHaveLength(1);
  });

  it('refuse une page sans encodage, déjà munie d’une politique ou avec un style en ligne', () => {
    expect(() => avecPolitique('<html><head></head></html>')).toThrow(/charset/);
    expect(() => avecPolitique(avecPolitique(page('')))).toThrow(/déjà/);
    expect(() => avecPolitique(page('    <style>body{margin:0}</style>'))).toThrow(/style/);
    expect(() => avecPolitique(page('').replace('<div', '<div style="color:red"'))).toThrow(
      /style/,
    );
  });

  it('couvre le script du thème d’index.html', async () => {
    const html = await readFile(new URL('../../index.html', import.meta.url), 'utf8');
    const empreintes = empreintesDesScripts(html);
    // Un seul script en ligne : celui du thème (celui de l'application est un fichier).
    expect(empreintes).toHaveLength(1);
    expect(avecPolitique(html)).toContain(empreintes[0]);
  });
});
