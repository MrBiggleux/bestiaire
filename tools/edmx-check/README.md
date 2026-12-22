# edmx-check

Checks an EDMX produced by `@bestiaire/ef` with Entity Framework 6 itself: conceptual model (CSDL), storage
model (SSDL, types from the provider's manifest), mappings (MSL), then generation of the mapping views, as
Visual Studio does when compiling. The T4 templates read the EDMX with the same loader. Taken from Datanuki
(`tools/edmx-check`) with the EDMX library.

```sh
# Samples (SQL Server, PostgreSQL, update) written by the tests, from the repository root:
BESTIAIRE_EDMX_SAMPLES=/tmp/edmx npm run kit:test -- packages/ef/src/edmx
dotnet run --project tools/edmx-check -- /tmp/edmx/*.edmx

# Types known to a provider (Npgsql 8.1.3, SqlServer 2012):
dotnet run --project tools/edmx-check -- --types Npgsql 8.1.3
```

Providers supported here: `System.Data.SqlClient` and `Npgsql` (.NET 8). Requires the .NET 8 SDK; the NuGet
packages are downloaded on the first run.
