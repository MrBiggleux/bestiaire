# edmx-check

Vérifie un EDMX produit par `@bestiaire/ef` avec Entity Framework 6 lui-même : modèle
conceptuel (CSDL), modèle de stockage (SSDL, types du manifeste du fournisseur),
correspondances (MSL), puis génération des vues de correspondance, comme Visual Studio à la
compilation. Les modèles T4 lisent l'EDMX avec le même chargeur. Repris de Datanuki
(`tools/edmx-check`) avec la bibliothèque EDMX.

```sh
# Exemples (SQL Server, PostgreSQL, mise à jour) écrits par les tests, depuis la racine du dépôt :
BESTIAIRE_EDMX_SAMPLES=/tmp/edmx npm run kit:test -- packages/ef/src/edmx
dotnet run --project tools/edmx-check -- /tmp/edmx/*.edmx

# Types connus d'un fournisseur (Npgsql 8.1.3, SqlServer 2012) :
dotnet run --project tools/edmx-check -- --types Npgsql 8.1.3
```

Fournisseurs pris en charge ici : `System.Data.SqlClient` et `Npgsql` (.NET 8). Exige le SDK
.NET 8 ; les paquets NuGet sont téléchargés à la première exécution.
