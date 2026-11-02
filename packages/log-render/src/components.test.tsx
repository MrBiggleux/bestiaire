import { renderToStaticMarkup } from 'react-dom/server';
import { describe, expect, it } from 'vitest';
import { LogLines } from './LogLines';
import { BUILD_PROFILES, BUILTIN_PROFILES } from './profiles';
import { SyntaxText } from './SyntaxText';

describe('composants', () => {
  it('<SyntaxText> rend les classes syn-* et les résultats en <mark>', () => {
    const html = renderToStaticMarkup(<SyntaxText text="ERROR id=42" ranges={[[9, 11]]} />);
    expect(html).toBe(
      '<span class="syn-error">ERROR</span> <span class="syn-key">id</span><span class="syn-punct">=</span><mark>42</mark>',
    );
    expect(renderToStaticMarkup(<SyntaxText text="ERROR a" enabled={false} />)).toBe('ERROR a');
  });

  it('<SyntaxText> rend les emplacements cliquables seulement avec onPathClick', () => {
    const text = 'voir src/a.ts:3';
    expect(renderToStaticMarkup(<SyntaxText text={text} />)).not.toContain('log-path');
    const html = renderToStaticMarkup(<SyntaxText text={text} onPathClick={() => {}} />);
    expect(html).toContain('class="log-path" role="link" tabindex="0" title="src/a.ts:3"');
  });

  it('<LogLines> rend les lignes visibles, leur teinte et leurs couleurs ANSI', () => {
    const rows = [
      { text: 'Build started' },
      { text: 'src/a.ts(3,7): error TS2322: x', level: 'error' },
      { text: 'rouge', ansi: [{ start: 0, end: 5, fg: 1 }] },
    ];
    const html = renderToStaticMarkup(
      <LogLines
        rows={rows}
        onPathClick={() => {}}
        label="Sortie"
        initialSize={{ width: 800, height: 200 }}
      />,
    );
    expect(html).toContain('class="bl-log log-lines"');
    expect(html).toContain('aria-label="Sortie"');
    expect(html).toContain('class="log-line tone-error"');
    expect(html).toContain('title="src/a.ts:3:7"');
    expect(html).toContain('<span class="ansi-fg-1">rouge</span>');
  });

  it('exposent les profils du moteur', () => {
    expect(BUILTIN_PROFILES.at(-1)?.id).toBe('raw');
    expect(BUILD_PROFILES.map((p) => p.id)).toEqual(['dotnet-build', 'tsc', 'npm']);
  });
});
