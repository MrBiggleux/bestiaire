using Graphs;

namespace Bestiaire.Diagnostics;

/// <summary>Objets d'un type dans un `.gcdump` (comme `dotnet-gcdump report`).</summary>
/// <param name="Type">Nom du type tel que le runtime le décrit (`System.String`, `Marker[] (Bytes > 10K)` pour les grands tableaux regroupés par taille).</param>
/// <param name="Module">Module (chemin ou nom de l'assembly), vide si inconnu.</param>
/// <param name="Count">Objets du type.</param>
/// <param name="Bytes">Taille cumulée de ces objets (octets, sans ce qu'ils retiennent).</param>
public sealed record GcDumpType(string Type, string Module, int Count, long Bytes);

/// <summary>Contenu d'un `.gcdump` : totaux et objets par type, les plus lourds d'abord.</summary>
/// <param name="ProcessName">Processus du dump, vide si inconnu.</param>
/// <param name="ProcessId">Son numéro, 0 si inconnu.</param>
/// <param name="TimeCollectedUtc">Date du dump.</param>
/// <param name="TotalBytes">Taille du tas (octets).</param>
/// <param name="Objects">Objets du tas.</param>
/// <param name="References">Références entre objets.</param>
/// <param name="Types">Objets par type, triés par taille puis par nombre.</param>
/// <param name="Sampled">Tas échantillonné : les nombres sont des estimations (grands tas).</param>
public sealed record GcDumpReport(
    string ProcessName,
    int ProcessId,
    DateTime TimeCollectedUtc,
    long TotalBytes,
    int Objects,
    long References,
    IReadOnlyList<GcDumpType> Types,
    bool Sampled);

/// <summary>
/// Lecture des fichiers `.gcdump` (`dotnet-gcdump collect`, PerfView, Visual Studio) par le code
/// de `dotnet-gcdump` (sources MIT copiées dans `GcDump/ThirdParty`).
/// </summary>
public static class GcDumpReader
{
    /// <summary>
    /// Lit un `.gcdump`. Lève <see cref="DiagnosticsException"/> (`gcdumpUnreadable`, sujet : le
    /// chemin) si le fichier n'en est pas un ou est abîmé, <see cref="FileNotFoundException"/>
    /// s'il n'existe pas.
    /// </summary>
    public static GcDumpReport Read(string path)
    {
        using var stream = File.OpenRead(path);
        GCHeapDump dump;
        try
        {
            dump = new GCHeapDump(stream, Path.GetFileName(path));
        }
        catch (Exception e) when (e is not OutOfMemoryException)
        {
            throw new DiagnosticsException(DiagnosticsErrors.GcDumpUnreadable, path, e.GetBaseException().Message, e);
        }
        return Report(dump.MemoryGraph, dump.ProcessName ?? "", dump.ProcessID, dump.TimeCollected.ToUniversalTime(),
            dump.AverageCountMultiplier > 1 || dump.AverageSizeMultiplier > 1);
    }

    /// <summary>Totaux et histogramme par type d'un graphe (repris de `PrintReportHelper`).</summary>
    internal static GcDumpReport Report(MemoryGraph graph, string processName, int processId, DateTime timeCollectedUtc, bool sampled)
    {
        // Différence avec `PrintReportHelper` : la taille cumulée des objets du type (celle de
        // l'histogramme), pas la taille du premier objet rencontré.
        var types = new List<GcDumpType>();
        var storage = graph.AllocTypeNodeStorage();
        foreach (var entry in graph.GetHistogramByType())
        {
            if (entry.Count == 0 || entry.Size == 0)
            {
                continue;
            }
            var type = graph.GetType(entry.TypeIdx, storage);
            if (string.IsNullOrEmpty(type.Name))
            {
                continue;
            }
            types.Add(new GcDumpType(type.Name, type.ModuleName ?? "", entry.Count, entry.Size));
        }
        types.Sort((a, b) => b.Bytes != a.Bytes ? b.Bytes.CompareTo(a.Bytes) : b.Count.CompareTo(a.Count));
        return new GcDumpReport(processName, processId, timeCollectedUtc, graph.TotalSize, (int)graph.NodeCount,
            graph.TotalNumberOfReferences, types, sampled);
    }
}

/// <summary>
/// Dump du tas d'un processus .NET par EventPipe (GC complet déclenché dans le processus, objets
/// et références lus de ses évènements), comme `dotnet-gcdump collect` dont le code est repris.
/// </summary>
public static class GcDumpCollector
{
    /// <summary>
    /// Écrit le dump du tas du processus <paramref name="pid"/> dans <paramref name="path"/>
    /// (format `.gcdump`, lisible par PerfView et Visual Studio) et en renvoie le contenu. Lève
    /// <see cref="DiagnosticsException"/> : `attachFailed` (processus injoignable),
    /// `gcdumpFailed` (délai dépassé, pas de tas .NET).
    /// </summary>
    /// <param name="pid">Processus visé.</param>
    /// <param name="path">Fichier `.gcdump` écrit.</param>
    /// <param name="timeout">Délai maximal (30 s par défaut).</param>
    /// <param name="cancellationToken">Abandonne le dump.</param>
    public static Task<GcDumpReport> CollectAsync(int pid, string path, TimeSpan? timeout = null, CancellationToken cancellationToken = default) =>
        Task.Run(() => Collect(pid, path, timeout ?? TimeSpan.FromSeconds(30), cancellationToken), CancellationToken.None);

    private static GcDumpReport Collect(int pid, string path, TimeSpan timeout, CancellationToken cancellationToken)
    {
        var pidText = EventPipeRecorder.Pid(pid);
        var name = DotnetProcesses.NameOf(pid);
        if (name.Length == 0)
        {
            throw new DiagnosticsException(DiagnosticsErrors.ProcessNotFound, pidText);
        }
        var graph = new MemoryGraph(50_000);
        var log = new StringWriter(System.Globalization.CultureInfo.InvariantCulture);
        // Le code repris attrape toutes les exceptions et les écrit dans son journal (en anglais).
        var done = Microsoft.Diagnostics.Tools.GCDump.EventPipeDotNetHeapDumper.DumpFromEventPipe(
            cancellationToken, pid, null, graph, TextWriter.Synchronized(log), (int)Math.Ceiling(timeout.TotalSeconds), new DotNetHeapInfo());
        cancellationToken.ThrowIfCancellationRequested();
        if (!done && log.ToString().Contains(nameof(Microsoft.Diagnostics.NETCore.Client.ServerNotAvailableException), StringComparison.Ordinal))
        {
            throw new DiagnosticsException(DiagnosticsErrors.AttachFailed, pidText, LastLines(log.ToString()));
        }
        if (!done)
        {
            // Le journal (en anglais) de dotnet-gcdump dit où la collecte s'est arrêtée.
            throw new DiagnosticsException(DiagnosticsErrors.GcDumpFailed, pidText, LastLines(log.ToString()));
        }
        graph.AllowReading();
        GCHeapDump.WriteMemoryGraph(graph, path, "Bestiaire.Diagnostics");
        return GcDumpReader.Report(graph, name, pid, DateTime.UtcNow, sampled: false);
    }

    private static string LastLines(string log)
    {
        var lines = log.Split('\n', StringSplitOptions.RemoveEmptyEntries | StringSplitOptions.TrimEntries);
        return string.Join(" | ", lines.TakeLast(3));
    }
}
