import { describe, expect, it } from 'vitest';
import type { DbColumn, DbRelation, DbTable } from '../schema';
import { clrType, csIdentifier, csString, pascal } from './csharp';
import { scaffoldEfCore, type EfCoreOptions } from './scaffold';

const col = (name: string, dataType: string, extra: Partial<DbColumn> = {}): DbColumn => ({
  name,
  dataType,
  nullable: true,
  primaryKey: false,
  default: null,
  ...extra,
});
const options: EfCoreOptions = {
  namespace: 'Ventes.Data',
  context: 'VentesContext',
  provider: 'postgres',
  pluralize: true,
  databaseNames: false,
  nullableReferences: true,
};
const customers: DbTable = {
  schema: 'public',
  name: 'customers',
  kind: 'table',
  columns: [
    col('id', 'integer', { nullable: false, primaryKey: true }),
    col('full_name', 'character varying(80)', { nullable: false }),
  ],
};
const orders: DbTable = {
  schema: 'public',
  name: 'orders',
  kind: 'table',
  columns: [
    col('id', 'integer', { nullable: false, primaryKey: true }),
    col('customer_id', 'integer', { nullable: false }),
    col('ordered_at', 'timestamp without time zone'),
  ],
};
const fk: DbRelation = {
  name: 'orders_customer_id_fkey',
  schema: 'public',
  table: 'orders',
  columns: ['customer_id'],
  refSchema: 'public',
  refTable: 'customers',
  refColumns: ['id'],
};
const file = (files: { name: string; text: string }[], name: string) =>
  files.find((f) => f.name === name)!.text;

describe('noms et types C#', () => {
  it('PascalCase comme dotnet ef, identifiants valides', () => {
    expect(pascal('order_items')).toBe('OrderItems');
    expect(pascal('CUSTOMER_ID')).toBe('CustomerId');
    expect(pascal('CustomerID')).toBe('CustomerID');
    expect(pascal('2fa code')).toBe('_2faCode');
    expect(csIdentifier('class')).toBe('@class');
  });

  it('types CLR selon le fournisseur', () => {
    expect(clrType('postgres', 'text[]').name).toBe('string[]');
    expect(clrType('postgres', 'timestamp with time zone').name).toBe('DateTime');
    expect(clrType('sql-server', 'date').name).toBe('DateOnly');
    expect(clrType('oracle', 'DATE').name).toBe('DateTime');
    expect(clrType('sql-server', 'timestamp').name).toBe('byte[]');
    expect(clrType('mysql', 'tinyint(1)').name).toBe('bool');
  });
});

describe('code EF Core', () => {
  it('entités, navigations et contexte en Fluent API', () => {
    const { files, notes } = scaffoldEfCore([customers, orders], [fk], [], options);
    expect(files.map((f) => f.name)).toEqual(['Customer.cs', 'Order.cs', 'VentesContext.cs']);
    const customer = file(files, 'Customer.cs');
    expect(customer).toContain('namespace Ventes.Data;');
    expect(customer).toContain('public string FullName { get; set; } = null!;');
    expect(customer).toContain(
      'public virtual ICollection<Order> Orders { get; set; } = new List<Order>();',
    );
    expect(file(files, 'Order.cs')).toContain(
      'public virtual Customer Customer { get; set; } = null!;',
    );
    const context = file(files, 'VentesContext.cs');
    expect(context).toContain('public virtual DbSet<Customer> Customers { get; set; } = null!;');
    expect(context).toContain('entity.ToTable("orders", "public");');
    expect(context).toContain('.HasColumnType("timestamp without time zone")');
    expect(context).toContain(
      'entity.HasOne(d => d.Customer).WithMany(p => p.Orders)\n                .HasForeignKey(d => d.CustomerId)',
    );
    expect(notes).toContainEqual({ kind: 'relation', name: 'orders_customer_id_fkey' });
  });

  it('noms de la base, sans types référence nullables', () => {
    const { files } = scaffoldEfCore([customers], [], [], {
      ...options,
      databaseNames: true,
      nullableReferences: false,
    });
    expect(files[0].name).toBe('customers.cs');
    expect(files[0].text).toContain('public string full_name { get; set; }\n');
    expect(file(files, 'VentesContext.cs')).toContain('.IsRequired()');
  });

  it('fonctions et procédures : requêtes interpolées, sorties ignorées', () => {
    const { files, notes } = scaffoldEfCore(
      [],
      [],
      [
        {
          schema: 'public',
          name: 'labels',
          kind: 'function',
          parameters: [{ name: 'p', dataType: 'text', mode: 'in' }],
          columns: [col('id', 'integer'), col('label', 'text')],
        },
        {
          schema: 'public',
          name: 'count_rows',
          kind: 'procedure',
          parameters: [{ name: 'n', dataType: 'integer', mode: 'out' }],
          columns: [],
        },
      ],
      options,
    );
    const functions = file(files, 'VentesContext.Functions.cs');
    expect(functions).toContain('public IQueryable<LabelsResult> Labels(string? p)');
    expect(functions).toContain('$"SELECT * FROM public.labels({p})"');
    expect(file(files, 'LabelsResult.cs')).toContain('[Column("label")]');
    expect(notes).toContainEqual({ kind: 'routine-skipped', name: 'count_rows', detail: 'out' });
  });

  it('nom à fin de ligne : ni le commentaire ni la chaîne ne sont fermés', () => {
    // Nom venu de la base : une fin de ligne de C#, puis du code à faire passer.
    const escapes: [string, string][] = [
      ['\n', '\\n'],
      ['\r', '\\r'],
      ['\r\n', '\\r\\n'],
      ['\u0085', '\\u0085'],
      ['\u2028', '\\u2028'],
      ['\u2029', '\\u2029'],
    ];
    for (const [eol, escaped] of escapes) {
      const { files } = scaffoldEfCore(
        [],
        [],
        [
          {
            schema: 'app',
            name: `rows${eol}} public static class Pwned { }`,
            kind: 'function',
            parameters: [],
            columns: [col(`id${eol}x`, 'integer')],
          },
        ],
        options,
      );
      const text = files.map((f) => f.text).join('\n');
      // Seul « \n » sépare les lignes produites, et aucune ne commence par le code glissé.
      expect(text).not.toMatch(/[\r\u0085\u2028\u2029]/);
      expect(text.split('\n').filter((l) => /^\s*\}.*Pwned/.test(l))).toEqual([]);
      // Commentaires : la fin de ligne est devenue une espace.
      const name = 'app.rows } public static class Pwned { }';
      expect(text).toContain(`/// <summary>Fonction ${name}.</summary>\n`);
      expect(text).toContain(`/// <summary>Ligne renvoyée par ${name}.</summary>\n`);
      // Chaînes : elle est échappée.
      expect(text).toContain(
        `$"SELECT * FROM app.\\"rows${escaped}}} public static class Pwned {{ }}\\"()"`,
      );
      expect(text).toContain(`[Column("id${escaped}x")]`);
    }
    expect(csString('a\u2028"b\\')).toBe('"a\\u2028\\"b\\\\"');
  });

  it('nom qui porte la marque des paramètres : aucune expression C# dans la requête', () => {
    const { files } = scaffoldEfCore(
      [],
      [],
      [
        {
          schema: 'app',
          name: 'f\uE000System.Environment.Exit(1)\uE000\uE001',
          kind: 'function',
          parameters: [{ name: 'p', dataType: 'text', mode: 'in' }],
          columns: [],
          returns: 'integer',
        },
      ],
      options,
    );
    const functions = file(files, 'VentesContext.Functions.cs');
    // Seul le paramètre de la méthode est interpolé ; le nom reste du texte, échappé.
    expect(functions.match(/(?<!\{)\{[^{}]*\}/g)).toEqual(['{p}']);
    expect(functions).toContain(
      '$"SELECT app.\\"f\\uE000System.Environment.Exit(1)\\uE000\\uE001\\"({p}) AS \\"Value\\""',
    );
  });
});
