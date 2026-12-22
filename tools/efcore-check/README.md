# efcore-check

Compiles and runs the EF Core code produced by `@bestiaire/ef` (EF Core 8, .NET 8): the code must compile
without nullability warnings, the model must build (EF Core validates it) and, on a real database, each
entity must be readable with its navigations and each method for functions and procedures must run. Taken
from Datanuki (`tools/efcore-check`) with the EF Core generator.

```sh
# Samples written by the tests (SQL Server, PostgreSQL with its schema.sql, MySQL), from the
# repository root:
BESTIAIRE_EFCORE_SAMPLES=/tmp/efcore npm run kit:test -- packages/ef/src/efcore

# Model only (without a database):
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/sqlserver -- sql-server

# On PostgreSQL: schema.sql executed, reads and calls to the functions:
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/postgres -- \
  postgres "Host=localhost;Database=postgres;Username=postgres;Password=…" /tmp/efcore/postgres
```

Requires the .NET 8 SDK; the NuGet packages are downloaded on the first run.
