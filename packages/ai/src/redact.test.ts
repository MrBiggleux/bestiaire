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

  // Assemblés ici pour la même raison : jetons Hugging Face et SendGrid, webhook Discord.
  it('jetons Hugging Face et SendGrid', () => {
    expect(redact(`login hf${'_'}${'a1B2'.repeat(9)} ok`)).toBe(`login ${MASK} ok`);
    const sendgrid = [
      'SG',
      'a1B2-c3D4_e5F6g7H8i9J0k',
      'L1m2N3o4P5q6R7s8T9u0-V1w2X3y4Z5_a6B7c8D9e0F',
    ];
    expect(redact(`key ${sendgrid.join('.')} sent`)).toBe(`key ${MASK} sent`);
    // Trop court pour un jeton : gardé.
    expect(redact('hf_hub and SG.1 stay')).toBe('hf_hub and SG.1 stay');
  });

  it.each(['discord.com', 'discordapp.com', 'canary.discord.com', 'discord.com/api/v10'])(
    'webhook Discord %s',
    (host) => {
      const [base, version = ''] = host.split('/api');
      const address = `https://${base}/api${version}/${'webhooks'}/123456789012345678/aB-cD_${'x'.repeat(20)}`;
      expect(redact(`POST ${address} ok`)).toBe(
        `POST https://${base}/api${version}/webhooks/${MASK} ok`,
      );
    },
  );

  // Garde-fou de temps : ces suites sans secret coûtaient un temps quadratique (80 000 caractères
  // de `a.` : plus de 3 s pour la seule règle des adresses e-mail).
  it.each([
    ['mots séparés par des points', 'a.'],
    ['débuts de JWT', 'eyJ-'],
    ['partie locale sans domaine', 'a.b+c%d@'],
    ['noms de champs sans valeur', 'dbPassword '],
    ['schémas sans adresse', 'x-y+z://'],
  ])('reste linéaire : %s', (_name, unit) => {
    const text = unit.repeat(Math.ceil(200_000 / unit.length));
    const start = performance.now();
    redact(text);
    expect(performance.now() - start).toBeLessThan(500);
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
