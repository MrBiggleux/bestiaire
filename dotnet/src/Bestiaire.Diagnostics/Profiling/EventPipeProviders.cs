using System.Diagnostics.Tracing;
using Microsoft.Diagnostics.NETCore.Client;
using Microsoft.Diagnostics.Tracing.Parsers;

namespace Bestiaire.Diagnostics;

/// <summary>Fournisseurs EventPipe utilisés par les sessions de la bibliothèque.</summary>
public static class EventPipeProviders
{
    /// <summary>Échantillonnage des piles de chaque thread (environ toutes les millisecondes).</summary>
    public const string SampleProfiler = "Microsoft-DotNETCore-SampleProfiler";

    /// <summary>Évènements du runtime (JIT, chargement des modules, GC).</summary>
    public const string Runtime = "Microsoft-Windows-DotNETRuntime";

    /// <summary>Compteurs `System.Diagnostics.Metrics` (MetricsEventSource, .NET 6 et plus).</summary>
    public const string Metrics = "System.Diagnostics.Metrics";

    /// <summary>
    /// Profilage CPU : le SampleProfiler, et le chargement des méthodes (JIT) et des modules du
    /// runtime, qui nomment les cadres de pile.
    /// </summary>
    public static IReadOnlyList<EventPipeProvider> CpuSampling() =>
    [
        new(SampleProfiler, EventLevel.Informational),
        new(Runtime, EventLevel.Informational, (long)ClrTraceEventParser.Keywords.Default),
    ];
}
