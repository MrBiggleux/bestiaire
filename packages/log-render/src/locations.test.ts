import { describe, expect, it } from 'vitest';
import { findLocations } from './locations';

const found = (text: string) =>
  findLocations(text).map(({ start, end, ...rest }) => ({
    text: text.slice(start, end),
    ...rest,
  }));

describe('emplacements cliquables', () => {
  it('reconnaît les formes des compilateurs et des piles', () => {
    expect(found("src/app/orders.ts(12,5): error TS2322: Type 'string'")).toEqual([
      { text: 'src/app/orders.ts(12,5)', path: 'src/app/orders.ts', line: 12, column: 5 },
    ]);
    expect(found('src/app/app.component.ts:12:4: - error')).toEqual([
      {
        text: 'src/app/app.component.ts:12:4',
        path: 'src/app/app.component.ts',
        line: 12,
        column: 4,
      },
    ]);
    expect(found('   at Acme.Run() in C:\\src\\Acme\\Run.cs:line 42')).toEqual([
      { text: 'C:\\src\\Acme\\Run.cs:line 42', path: 'C:\\src\\Acme\\Run.cs', line: 42 },
    ]);
    expect(found('\tat a.b.C.m(C.java:12)')[0]).toMatchObject({ path: 'C.java', line: 12 });
    expect(found('  File "/app/jobs/purge.py", line 8, in run')).toEqual([
      { text: 'File "/app/jobs/purge.py", line 8', path: '/app/jobs/purge.py', line: 8 },
    ]);
  });

  it('ignore les URL, les adresses IP et les heures', () => {
    expect(found('GET http://example.com:8080/x.js 200')).toEqual([]);
    expect(found('client 10.0.0.15:52114 à 09:41:02.123')).toEqual([]);
  });
});
