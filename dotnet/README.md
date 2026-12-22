# `Bestiaire.Diagnostics`: diagnostics of .NET processes

The kit's .NET 8 library (Baku's ADR 0011), taken from `Loginu.Profiler` (Loginu 5b783b6) and completed
with counters and the `.gcdump` reader. Consumers: `loginu-dotnet` (Loginu), a command-line shell, and
Baku's diagnostics host (`Baku.DiagnosticsHost`, ADR 0012). Like the crates, it carries **codes, never
translated text**: each application translates.

```text
dotnet/
  Bestiaire.Diagnostics.sln
  Directory.Build.props          common settings (warnings as errors, analyzers)
  src/Bestiaire.Diagnostics/
    DiagnosticsErrors.cs         error and notice codes, DiagnosticsException, DiagnosticsNotice
    Processes/                   reachable .NET processes (diagnostic ports)
    Profiling/                   EventPipe sessions, CPU profiling by windows, StackAggregator
    Counters/                    EventCounters and System.Diagnostics.Metrics
    GcDump/                      reading and collecting .gcdump files (ThirdParty: dotnet-gcdump code)
  tests/Bestiaire.Diagnostics.Tests/
```

## Using the library

Project reference to the submodule (never a copy):

```xml
<ProjectReference Include="..\..\..\vendor\bestiaire\dotnet\src\Bestiaire.Diagnostics\Bestiaire.Diagnostics.csproj" />
```

Dependencies (MIT): Microsoft.Diagnostics.NETCore.Client **0.2.750501** (`requireLicenseAcceptance`) and
Microsoft.Diagnostics.Tracing.TraceEvent **4.0.0**, referenced with
`ExcludeAssets="build;buildTransitive"`: its native Windows binaries (`KernelTraceControl.dll`,
`msdia140.dll`, for ETW and Windows PDBs) never reach the output of a project that references the library
(checked by a test). What remains are the package's managed assemblies, including the COM interops
`Dia2Lib.dll` and `TraceReloggerLib.dll`. To be listed in the application's `docs/licenses.md`.

### Processes

`DotnetProcesses.List()` → `DotnetProcess(Pid, Name, CommandLine)`: the user's .NET Core 3+ processes, in
the same `TMPDIR`, except this one. `NameOf(pid)` (empty if absent), `CommandLineOf(pid)`.

### CPU profiling

```csharp
var profiler = new CpuProfiler(new CpuProfilerOptions
{
    Pid = pid,
    Window = TimeSpan.FromSeconds(2),   // one window = one session ended by the rundown
    Duration = null,                    // until cancelled
    IncludeWaits = false,               // waiting threads: ExternalFrame leaf
    ExternalFrame = SampleReader.ExternalFrame, // "[external]", or the application's text
    KeepTraceFiles = false,             // true: ProfileWindow.TracePath (.nettrace) kept
})
{
    OnNotice = notice => …,             // windowUnreadable
};
await profiler.RunAsync(async (window, ct) => { /* window.Rows: StackRow */ }, stop);
```

- `ProfileWindow(Pid, Process, Rows, Samples, TracePath)`; `StackRow(TimestampUtc, ThreadId,
Frames, Leaf, Samples, WeightMs)`, `Frames` being the folded stack `root;…;leaf` read
  by `bestiaire_logparse::flame::from_samples` (after `split_stack`).
- `StackJson.Line(row, process, pid)`: Loginu's JSON line (`timestamp`, `message`, `thread`, `process`,
  `pid`, `frames`, `samples`, `weight`), also read by `cpu_profile`.
- Separate parts: `EventPipeRecorder.RecordAsync` (one session to a `.nettrace`),
  `EventPipeProviders.CpuSampling()`, `SampleReader.Read(TraceLog)` / `ReadFile(path)`, `StackAggregator`
  (`Add(StackSample)`, `Drain()`, `Clean(frame)`).

### Counters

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
IntervalSeconds, Quantiles, Count)`, `Kind`: `Gauge`, `Rate` (increase during the interval),
`UpDownCounter`, `Histogram` (`CounterQuantile` percentiles), `Ended`. Reading of the events adapted from
`dotnet-counters` (provenance header in `CounterParser.cs`).

### Heap dump

- `GcDumpCollector.CollectAsync(pid, path, timeout?, ct)`: a full GC triggered in the process, `.gcdump`
  written (readable by PerfView and Visual Studio), contents returned.
- `GcDumpReader.Read(path)` → `GcDumpReport(ProcessName, ProcessId, TimeCollectedUtc,
TotalBytes, Objects, References, Types, Sampled)`, `Types`: `GcDumpType(Type, Module, Count,
Bytes)`, heaviest first.

Code taken from `dotnet-gcdump` (dotnet/diagnostics 10.0.750501, itself from PerfView), MIT, in
`GcDump/ThirdParty` (see its README): internal types, outside the kit's analyzers.

### Errors

`DiagnosticsException(Code, Subject?, Detail?)` and `DiagnosticsNotice` (non-blocking notices), codes from
`DiagnosticsErrors`: `processNotFound`, `attachFailed` (diagnostic port unreachable: process ended, another
user, .NET Framework, `DOTNET_EnableDiagnostics=0`, container), `unsupportedRuntime`, `windowUnreadable`,
`gcdumpUnreadable`, `gcdumpFailed`, `counterTargetError`, `counterCallbackError`, `histogramLimit`,
`timeSeriesLimit`, `counterSessionBusy`. The detail is the original technical message (in English).

## Limits

- .NET Core 3.0 and later, same user, without administrator rights; diagnostic port: named pipe on
  Windows, socket in `$TMPDIR` elsewhere. .NET Framework has no EventPipe.
- Sampling: a few percent, plus the rundown of each window.
- The heap dump suspends the process for the duration of a full GC.

## Checks

```bash
dotnet test dotnet/Bestiaire.Diagnostics.sln
```

The tests profile themselves (stacks, counters, heap dump): .NET 8 SDK, nothing else. CI: `dotnet` job of
`.github/workflows/kit.yml` (Linux, filtered by paths).
