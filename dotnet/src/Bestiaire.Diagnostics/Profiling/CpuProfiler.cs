namespace Bestiaire.Diagnostics;

/// <summary>Réglages d'une session de profilage CPU.</summary>
public sealed record CpuProfilerOptions
{
    /// <summary>Processus visé.</summary>
    public required int Pid { get; init; }

    /// <summary>Durée d'une fenêtre : ses piles sont remises à sa fin (2 s).</summary>
    public TimeSpan Window { get; init; } = TimeSpan.FromSeconds(2);

    /// <summary>Durée totale (`null` : jusqu'à l'annulation).</summary>
    public TimeSpan? Duration { get; init; }

    /// <summary>
    /// Garde aussi les threads en attente ou dans du code natif (verrous, E/S, pool de threads
    /// inoccupé) : utile pour le temps d'une requête, trompeur pour le CPU.
    /// </summary>
    public bool IncludeWaits { get; init; }

    /// <summary>Cadre ajouté en feuille de ces piles : texte de l'application (code par défaut).</summary>
    public string ExternalFrame { get; init; } = SampleReader.ExternalFrame;

    /// <summary>Cellules de cumul des piles (100 ms).</summary>
    public TimeSpan Bucket { get; init; } = TimeSpan.FromMilliseconds(100);

    /// <summary>Dossier des traces des fenêtres (dossier temporaire du système par défaut).</summary>
    public string? TraceDirectory { get; init; }

    /// <summary>
    /// Garde le `.nettrace` de chaque fenêtre (<see cref="ProfileWindow.TracePath"/>) : à
    /// l'appelant de l'enregistrer ou de le supprimer. Sinon, supprimé une fois lu.
    /// </summary>
    public bool KeepTraceFiles { get; init; }
}

/// <summary>Une fenêtre de profilage lue : ses piles cumulées.</summary>
/// <param name="Pid">Processus.</param>
/// <param name="Process">Nom lisible du processus.</param>
/// <param name="Rows">Piles cumulées, dans l'ordre chronologique.</param>
/// <param name="Samples">Échantillons de la fenêtre.</param>
/// <param name="TracePath">Trace gardée (<see cref="CpuProfilerOptions.KeepTraceFiles"/>), sinon `null`.</param>
public sealed record ProfileWindow(int Pid, string Process, IReadOnlyList<StackRow> Rows, long Samples, string? TracePath);

/// <summary>
/// Profilage CPU d'un processus .NET par EventPipe (port de diagnostic : même utilisateur, pas de
/// droits d'administrateur), repris de Loginu `ProfilerSession` :
/// `Microsoft-DotNETCore-SampleProfiler` relève la pile de chaque thread environ toutes les
/// millisecondes.
///
/// Le flux est enregistré par fenêtres successives : chacune se termine par le « rundown » du
/// runtime, qui décrit les méthodes compilées, et TraceEvent en déduit les noms des méthodes de
/// chaque pile. La fenêtre suivante démarre aussitôt, pendant que la précédente est lue,
/// cumulée (<see cref="StackAggregator"/>) et remise à l'appelant.
/// </summary>
public sealed class CpuProfiler
{
    private readonly CpuProfilerOptions _options;
    private long _samples;

    /// <summary>Session aux réglages <paramref name="options"/>.</summary>
    public CpuProfiler(CpuProfilerOptions options)
    {
        ArgumentNullException.ThrowIfNull(options);
        _options = options;
    }

    /// <summary>Avis non bloquants (`windowUnreadable` : fenêtre illisible ignorée).</summary>
    public Action<DiagnosticsNotice>? OnNotice { get; init; }

    /// <summary>Nombre total d'échantillons lus (piles gardées).</summary>
    public long Samples => Interlocked.Read(ref _samples);

    /// <summary>
    /// Profile jusqu'à la fin de <see cref="CpuProfilerOptions.Duration"/> ou l'annulation : la
    /// fenêtre en cours se termine normalement et part. <paramref name="onWindow"/> reçoit chaque
    /// fenêtre lue, l'une après l'autre. Lève <see cref="DiagnosticsException"/> (`attachFailed`,
    /// `unsupportedRuntime`) si le processus est injoignable.
    /// </summary>
    public async Task RunAsync(Func<ProfileWindow, CancellationToken, Task> onWindow, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(onWindow);
        var pid = _options.Pid;
        var name = DotnetProcesses.NameOf(pid);
        var providers = EventPipeProviders.CpuSampling();
        var directory = _options.TraceDirectory ?? Path.GetTempPath();
        var end = _options.Duration is { } duration ? DateTime.UtcNow + duration : DateTime.MaxValue;
        Task? previous = null;
        while (!cancellationToken.IsCancellationRequested && DateTime.UtcNow < end)
        {
            var path = Path.Combine(directory, $"bestiaire-{pid}-{Guid.NewGuid():N}.nettrace");
            var window = _options.Window;
            if (end - DateTime.UtcNow < window)
            {
                window = end - DateTime.UtcNow;
            }
            await EventPipeRecorder.RecordAsync(pid, providers, path, window, cancellationToken: cancellationToken).ConfigureAwait(false);
            if (previous is not null)
            {
                await previous.ConfigureAwait(false);
            }
            // Lecture et remise pendant l'enregistrement de la fenêtre suivante.
            previous = Task.Run(() => ProcessAsync(path, name, onWindow), CancellationToken.None);
        }
        if (previous is not null)
        {
            await previous.ConfigureAwait(false);
        }
    }

    private async Task ProcessAsync(string path, string process, Func<ProfileWindow, CancellationToken, Task> onWindow)
    {
        var aggregator = new StackAggregator(_options.Bucket);
        long samples = 0;
        try
        {
            foreach (var sample in SampleReader.ReadFile(path, _options.IncludeWaits, _options.ExternalFrame))
            {
                aggregator.Add(sample);
                samples++;
            }
        }
        catch (Exception e) when (e is IOException or InvalidOperationException or FormatException)
        {
            OnNotice?.Invoke(new DiagnosticsNotice(DiagnosticsErrors.WindowUnreadable, EventPipeRecorder.Pid(_options.Pid), e.Message));
        }
        finally
        {
            if (!_options.KeepTraceFiles)
            {
                Files.TryDelete(path);
            }
        }
        Interlocked.Add(ref _samples, samples);
        var window = new ProfileWindow(_options.Pid, process, aggregator.Drain(), samples, _options.KeepTraceFiles ? path : null);
        await onWindow(window, CancellationToken.None).ConfigureAwait(false);
    }
}
