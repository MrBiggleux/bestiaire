# Lecteur de `.gcdump` (code tiers)

Copie des sources de `dotnet-gcdump` ([dotnet/diagnostics](https://github.com/dotnet/diagnostics)
**10.0.750501**, commit `ad724c4b`, `src/Tools/dotnet-gcdump/DotNetHeapDump/`), elles-mêmes
copiées de [PerfView](https://github.com/microsoft/perfview) (`76dc28af`). Licence MIT,
© .NET Foundation and Contributors (texte complet dans le README de `dotnet-gcdump`,
reproduit ci-dessous).

| Fichier                        | Rôle                                                                   |
| ------------------------------ | ---------------------------------------------------------------------- |
| `GCHeapDump.cs`                | Fichier `.gcdump` (FastSerialization) : lecture et écriture            |
| `Graph.cs`, `MemoryGraph.cs`   | Graphe des objets (nœuds, types, tailles, histogramme par type)        |
| `DotNetHeapInfo.cs`            | Segments et générations du tas                                         |
| `DotNetHeapDumpGraphReader.cs` | Évènements `GCBulk*` d'EventPipe → graphe                              |
| `EventPipeDotNetHeapDumper.cs` | Session EventPipe qui déclenche le GC du dump et en lit les évènements |

Différences, notées en tête de chaque fichier : types de premier niveau internes (la bibliothèque
n'expose que `GcDumpReader` et `GcDumpCollector`) ; session sans port de diagnostic explicite ni
dsrouter ; pas d'écriture sur la console. Ces fichiers restent hors des analyseurs du kit
(`.editorconfig`) : une correction se fait d'abord en amont, puis se recopie ici.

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
