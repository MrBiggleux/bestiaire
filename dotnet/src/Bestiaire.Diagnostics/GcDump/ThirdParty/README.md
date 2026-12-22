# `.gcdump` reader (third-party code)

Copy of the sources of `dotnet-gcdump` ([dotnet/diagnostics](https://github.com/dotnet/diagnostics)
**10.0.750501**, commit `ad724c4b`, `src/Tools/dotnet-gcdump/DotNetHeapDump/`), themselves copied from
[PerfView](https://github.com/microsoft/perfview) (`76dc28af`). MIT licence, © .NET Foundation and
Contributors (full text in the README of `dotnet-gcdump`, reproduced below).

| File                           | Role                                                               |
| ------------------------------ | ------------------------------------------------------------------ |
| `GCHeapDump.cs`                | `.gcdump` file (FastSerialization): reading and writing            |
| `Graph.cs`, `MemoryGraph.cs`   | Object graph (nodes, types, sizes, histogram by type)              |
| `DotNetHeapInfo.cs`            | Heap segments and generations                                      |
| `DotNetHeapDumpGraphReader.cs` | EventPipe `GCBulk*` events → graph                                 |
| `EventPipeDotNetHeapDumper.cs` | EventPipe session that triggers the dump's GC and reads its events |

Differences, noted at the top of each file: internal top-level types (the library only exposes `GcDumpReader`
and `GcDumpCollector`); session without an explicit diagnostic port or dsrouter; nothing written to the
console. These files stay outside the kit's analyzers (`.editorconfig`): a fix is made upstream first, then
copied here.

## Licence

```text
The MIT License (MIT)

Copyright (c) .NET Foundation and Contributors

All rights reserved.

Permission is hereby granted, free of charge, to any person obtaining a copy
of this software and associated documentation files (the "Software"), to deal
in the Software without restriction, including without limitation the rights
to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
copies of the Software, and to permit persons to whom the Software is
furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all
copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
SOFTWARE.
```
