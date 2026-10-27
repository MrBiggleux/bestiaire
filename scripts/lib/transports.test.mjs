import { describe, expect, it } from 'vitest';
import { empreinteCle, lireServeur } from './transports.mjs';

describe('lireServeur', () => {
  it('reconnaît SFTP par son préfixe, FTP sinon', () => {
    expect(lireServeur('sftp://ssh.exemple.fr')).toEqual({
      protocole: 'sftp',
      hote: 'ssh.exemple.fr',
      port: undefined,
    });
    expect(lireServeur(' ftp.exemple.fr:2121 ')).toEqual({
      protocole: 'ftp',
      hote: 'ftp.exemple.fr',
      port: 2121,
    });
    expect(lireServeur('ftps://ftp.exemple.fr')?.protocole).toBe('ftp');
  });

  it('refuse une adresse vide ou un autre protocole', () => {
    expect(lireServeur('')).toBeNull();
    expect(lireServeur('https://exemple.fr')).toBeNull();
  });
});

describe('empreinteCle', () => {
  it('suit le format de ssh-keygen -lf (SHA-256 en base64, sans =)', () => {
    expect(empreinteCle(Buffer.from('abc'))).toBe(
      'SHA256:ungWv48Bz+pBQUDeXa4iI7ADYaOWF3qctBD/YfIAFa0',
    );
  });
});
