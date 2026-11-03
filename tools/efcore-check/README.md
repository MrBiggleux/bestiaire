# efcore-check

Compile et exécute le code EF Core produit par `@bestiaire/ef` (EF Core 8, .NET 8) : le code
doit compiler sans avertissement de nullabilité, le modèle doit se construire (EF Core le
valide) et, sur une vraie base, chaque entité doit se lire avec ses navigations et chaque
méthode des fonctions et procédures s'exécuter. Repris de Datanuki (`tools/efcore-check`)
avec le générateur EF Core.

```sh
# Exemples écrits par les tests (SQL Server, PostgreSQL avec son schema.sql, MySQL), depuis la
# racine du dépôt :
BESTIAIRE_EFCORE_SAMPLES=/tmp/efcore npm run kit:test -- packages/ef/src/efcore

# Modèle seul (sans base) :
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/sqlserver -- sql-server

# Sur PostgreSQL : schema.sql exécuté, lectures et appels des fonctions :
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/postgres -- \
  postgres "Host=localhost;Database=postgres;Username=postgres;Password=…" /tmp/efcore/postgres
```

Exige le SDK .NET 8 ; les paquets NuGet sont téléchargés à la première exécution.
