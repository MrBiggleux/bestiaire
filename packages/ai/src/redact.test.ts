import { describe, expect, it } from 'vitest';
import cases from './redact.cases.json';
import { createRedactor, MASK, maskValues, redact, urlCredentials } from './redact';

describe('redact', () => {
  // Mêmes cas que `crates/bestiaire-ai/src/redact.rs` : les deux masquages restent identiques.
  it.each(cases)('$name', ({ input, expected }) => {
    expect(redact(input)).toBe(expected);
  });

  // Assemblée ici, pas dans les cas communs : la protection de GitHub prend une clé factice
  // écrite d'un trait pour une vraie.
  it.each(['sk_live_', 'rk_live_', 'sk_test_'])('clé Stripe %s', (prefix) => {
    expect(redact(`charge ${prefix}${'A'.repeat(24)} done`)).toBe(`charge ${MASK} done`);
  });

  it('garde le reste du texte', () => {
    const line = '2026-10-25 10:02:11 ERROR Connection refused to db:5432 (timeout 30s)';
    expect(redact(line)).toBe(line);
  });
});

describe('valeurs connues', () => {
  it('masque les plus longues d’abord, ignore les trop courtes', () => {
    expect(maskValues('ab s3cr3t-long et s3cr3t', ['ab', 's3cr3t', 's3cr3t-long'])).toBe(
      `ab ${MASK} et ${MASK}`,
    );
    const mask = createRedactor([' hunter22 ']);
    expect(mask('mdp hunter22, Password=autre')).toBe(`mdp ${MASK}, Password=${MASK}`);
  });

  it("lit les identifiants d'une adresse", () => {
    expect(urlCredentials('https://bot:ghp_123@github.com/a/b.git')).toBe('ghp_123');
    expect(urlCredentials('https://ghp_456@github.com/a/b')).toBe('ghp_456');
    expect(urlCredentials('https://github.com/a/b')).toBeUndefined();
    expect(urlCredentials('git@github.com:a/b.git')).toBeUndefined();
  });
});
