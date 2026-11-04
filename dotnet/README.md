# `Bestiaire.Diagnostics` : diagnostic des processus .NET

Bibliothèque .NET 8 du kit (ADR 0011 de Baku), reprise de `Loginu.Profiler` (Loginu 5b783b6) et
complétée des compteurs et du lecteur de `.gcdump`. Consommateurs : `loginu-dotnet` (Loginu),
coquille en ligne de commande, et l'hôte de diagnostic de Baku (`Baku.DiagnosticsHost`,
ADR 0012). Comme les crates, elle porte des **codes, jamais de texte traduit** : chaque
application traduit.

```text
dotnet/
  Bestiaire.Diagnostics.sln
  Directory.Build.props          réglages communs (avertissements en erreurs, analyseurs)
  src/Bestiaire.Diagnostics/
    DiagnosticsErrors.cs         codes d'erreur et d'avis, DiagnosticsException, DiagnosticsNotice
    Processes/                   processus .NET joignables (ports de diagnostic)
    Profiling/                   sessions EventPipe, profilage CPU par fenêtres, StackAggregator
    Counters/                    EventCounters et System.Diagnostics.Metrics
    GcDump/                      lecture et collecte des .gcdump (ThirdParty : code de dotnet-gcdump)
  tests/Bestiaire.Diagnostics.Tests/
```

## Utiliser la bibliothèque

Référence de projet vers le sous-module (jamais de copie) :

```xml
<ProjectReference Include="..\..\..\vendor\bestiaire\dotnet\src\Bestiaire.Diagnostics\Bestiaire.Diagnostics.csproj" />
```

Dépendances (MIT) : Microsoft.Diagnostics.NETCore.Client **0.2.750501** (`requireLicenseAcceptance`)
et Microsoft.Diagnostics.Tracing.TraceEvent **4.0.0**, référencé avec
`ExcludeAssets="build;buildTransitive"` : ses binaires natifs Windows (`KernelTraceControl.dll`,
`msdia140.dll`, pour ETW et les PDB Windows) n'arrivent jamais dans la sortie d'un projet qui
référence la bibliothèque (vérifié par un test). Restent les assemblies managées du paquet, dont
les interops COM `Dia2Lib.dll` et `TraceReloggerLib.dll`. À lister dans `docs/licenses.md` de
l'application.

### Processus

`DotnetProcesses.List()` → `DotnetProcess(Pid, Name, CommandLine)` : processus .NET Core 3+ de
l'utilisateur, dans le même `TMPDIR`, sauf celui-ci. `NameOf(pid)` (vide si absent),
`CommandLineOf(pid)`.

### Profilage CPU

```csharp
var profiler = new CpuProfiler(new CpuProfilerOptions
{
    Pid = pid,
    Window = TimeSpan.FromSeconds(2),   // une fenêtre = une session terminée par le rundown
    Duration = null,                    // jusqu'à l'annulation
    IncludeWaits = false,               // threads en attente : feuille ExternalFrame
    ExternalFrame = SampleReader.ExternalFrame, // "[external]", ou le texte de l'application
    KeepTraceFiles = false,             // true : ProfileWindow.TracePath (.nettrace) gardé
})
{
    OnNotice = notice => …,             // windowUnreadable
};
await profiler.RunAsync(async (window, ct) => { /* window.Rows : StackRow */ }, stop);
```

- `ProfileWindow(Pid, Process, Rows, Samples, TracePath)` ; `StackRow(TimestampUtc, ThreadId,
Frames, Leaf, Samples, WeightMs)`, `Frames` étant la pile repliée `racine;…;feuille` lue par
  `bestiaire_logparse::flame::from_samples` (après `split_stack`).
- `StackJson.Line(row, process, pid)` : la ligne JSON de Loginu (`timestamp`, `message`,
  `thread`, `process`, `pid`, `frames`, `samples`, `weight`), lue aussi par `cpu_profile`.
- Pièces séparées : `EventPipeRecorder.RecordAsync` (une session vers un `.nettrace`),
  `EventPipeProviders.CpuSampling()`, `SampleReader.Read(TraceLog)` / `ReadFile(path)`,
  `StackAggregator` (`Add(StackSample)`, `Drain()`, `Clean(frame)`).

### Compteurs

```csharp
var session = new CounterSession(new CounterOptions
{
    Pid = pid,
    IntervalSeconds = 1,
    EventCounterProviders = [CounterOptions.SystemRuntime, "Microsoft.AspNetCore.Hosting"],
    Meters = ["System.Net.Http", "Microsoft.EntityFrameworkCore"], // .NET 8+
})
{
    OnNotice = notice => …,  // histogramLimit, timeSeriesLimit, counterTargetError…
};
await session.RunAsync(value => { /* CounterValue */ }, stop);
```

`CounterValue(TimestampUtc, Provider, Name, DisplayName, Unit, Kind, Value, Total, Tags,
IntervalSeconds, Quantiles, Count)`, `Kind` : `Gauge`, `Rate` (augmentation pendant
l'intervalle), `UpDownCounter`, `Histogram` (centiles `CounterQuantile`), `Ended`. Lecture des
évènements adaptée de `dotnet-counters` (en-tête de provenance dans `CounterParser.cs`).

### Dump du tas

- `GcDumpCollector.CollectAsync(pid, path, timeout?, ct)` : GC complet déclenché dans le
  processus, `.gcdump` écrit (lisible par PerfView et Visual Studio), contenu renvoyé.
- `GcDumpReader.Read(path)` → `GcDumpReport(ProcessName, ProcessId, TimeCollectedUtc,
TotalBytes, Objects, References, Types, Sampled)`, `Types` : `GcDumpType(Type, Module, Count,
Bytes)`, les plus lourds d'abord.

Code repris de `dotnet-gcdump` (dotnet/diagnostics 10.0.750501, lui-même de PerfView), MIT, dans
`GcDump/ThirdParty` (voir son README) : types internes, hors des analyseurs du kit.

### Erreurs

`DiagnosticsException(Code, Subject?, Detail?)` et `DiagnosticsNotice` (avis non bloquants), codes
de `DiagnosticsErrors` : `processNotFound`, `attachFailed` (port de diagnostic injoignable :
processus terminé, autre utilisateur, .NET Framework, `DOTNET_EnableDiagnostics=0`, conteneur),
`unsupportedRuntime`, `windowUnreadable`, `gcdumpUnreadable`, `gcdumpFailed`,
`counterTargetError`, `counterCallbackError`, `histogramLimit`, `timeSeriesLimit`,
`counterSessionBusy`. Le détail est le message technique d'origine (anglais).

## Limites

- .NET Core 3.0 et plus, même utilisateur, sans droits d'administrateur ; port de diagnostic :
  tube nommé sous Windows, socket dans `$TMPDIR` ailleurs. .NET Framework n'a pas d'EventPipe.
- Échantillonnage : quelques pour cent, plus le rundown de chaque fenêtre.
- Le dump du tas suspend le processus le temps d'un GC complet.

## Vérifications

```bash
dotnet test dotnet/Bestiaire.Diagnostics.sln
```

Les tests se profilent eux-mêmes (piles, compteurs, dump du tas) : SDK .NET 8, rien d'autre.
CI : job `dotnet` de `.github/workflows/kit.yml` (Linux, filtré par chemins).
