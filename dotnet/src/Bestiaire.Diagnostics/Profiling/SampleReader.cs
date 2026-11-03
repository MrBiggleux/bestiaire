using Microsoft.Diagnostics.Tracing.Etlx;

namespace Bestiaire.Diagnostics;

/// <summary>
/// Échantillons du `Microsoft-DotNETCore-SampleProfiler` d'une trace EventPipe, piles résolues en
/// noms de méthodes par TraceEvent (rundown de la fin de la trace) ; repris de Loginu
/// `ProfilerSession.ReadSamples`.
/// </summary>
public static class SampleReader
{
    /// <summary>
    /// Cadre ajouté en feuille d'une pile de thread en attente ou dans du code natif, si elles
    /// sont gardées : un code, que l'application remplace par son texte (option
    /// <see cref="CpuProfilerOptions.ExternalFrame"/>).
    /// </summary>
    public const string ExternalFrame = "[external]";

    /// <summary>Période du SampleProfiler : durée d'un échantillon (ms).</summary>
    public const double SampleMs = 1.0;

    /// <summary>Échantillons d'une trace déjà convertie (<see cref="TraceLog"/>).</summary>
    /// <param name="trace">Trace ouverte.</param>
    /// <param name="includeWaits">Garde les threads en attente ou dans du code natif.</param>
    /// <param name="externalFrame">Cadre ajouté à ces piles.</param>
    public static IEnumerable<StackSample> Read(TraceLog trace, bool includeWaits, string externalFrame = ExternalFrame)
    {
        ArgumentNullException.ThrowIfNull(trace);
        foreach (var ev in trace.Events)
        {
            if (ev.ProviderName != EventPipeProviders.SampleProfiler || !ev.EventName.Contains("Sample", StringComparison.Ordinal))
            {
                continue;
            }
            // Type 1 : code managé en cours d'exécution ; 2 : code natif ou attente.
            var external = ev.PayloadByName("Type") is uint type && type == 2;
            if (external && !includeWaits)
            {
                continue;
            }
            var frames = new List<string>();
            for (var frame = ev.CallStack(); frame is not null; frame = frame.Caller)
            {
                var name = frame.CodeAddress.FullMethodName;
                if (string.IsNullOrEmpty(name))
                {
                    var module = frame.CodeAddress.ModuleName;
                    name = string.IsNullOrEmpty(module) ? "?" : $"{module}!?";
                }
                frames.Add(name);
            }
            if (frames.Count == 0)
            {
                continue;
            }
            frames.Reverse();
            if (external)
            {
                frames.Add(externalFrame);
            }
            yield return new StackSample(ev.TimeStamp.ToUniversalTime(), ev.ThreadID, frames, SampleMs);
        }
    }

    /// <summary>
    /// Échantillons d'un fichier `.nettrace` : converti en `.etlx` à côté (supprimé ensuite),
    /// puis lu. Lève <see cref="IOException"/>, <see cref="InvalidOperationException"/> ou
    /// <see cref="FormatException"/> pour une trace illisible.
    /// </summary>
    public static IReadOnlyList<StackSample> ReadFile(string nettracePath, bool includeWaits, string externalFrame = ExternalFrame)
    {
        string? etlx = null;
        try
        {
            etlx = TraceLog.CreateFromEventPipeDataFile(nettracePath);
            using var trace = new TraceLog(etlx);
            return Read(trace, includeWaits, externalFrame).ToList();
        }
        finally
        {
            if (etlx is not null)
            {
                Files.TryDelete(etlx);
            }
        }
    }
}

internal static class Files
{
    public static void TryDelete(string path)
    {
        try
        {
            File.Delete(path);
        }
        catch (IOException)
        {
        }
        catch (UnauthorizedAccessException)
        {
        }
    }
}
