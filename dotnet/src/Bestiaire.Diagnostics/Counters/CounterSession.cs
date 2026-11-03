// Fournisseurs et arguments de session adaptés de dotnet/diagnostics 10.0.750501 (ad724c4b, MIT),
// src/Microsoft.Diagnostics.Monitoring.EventPipe/Configuration/MetricSourceConfiguration.cs.
// Licensed to the .NET Foundation under one or more agreements. The .NET Foundation licenses
// this file to you under the MIT license.
// Différences : réglages réunis dans `CounterOptions` ; pas de session partagée.

using System.Diagnostics.Tracing;
using System.Globalization;
using Microsoft.Diagnostics.NETCore.Client;
using Microsoft.Diagnostics.Tracing;

namespace Bestiaire.Diagnostics;

/// <summary>Réglages d'une session de compteurs.</summary>
public sealed record CounterOptions
{
    /// <summary>Compteurs du runtime : processeur, GC, pool de threads, exceptions, verrous…</summary>
    public const string SystemRuntime = "System.Runtime";

    /// <summary>Processus visé.</summary>
    public required int Pid { get; init; }

    /// <summary>Intervalle des mesures, en secondes (1).</summary>
    public double IntervalSeconds { get; init; } = 1;

    /// <summary>
    /// Fournisseurs d'EventCounters (.NET Core 3.0 et plus) : `System.Runtime`,
    /// `Microsoft.AspNetCore.Hosting`, `System.Net.Http`, `Microsoft.EntityFrameworkCore`…
    /// </summary>
    public IReadOnlyList<string> EventCounterProviders { get; init; } = [SystemRuntime];

    /// <summary>
    /// `Meter` de `System.Diagnostics.Metrics` suivis (.NET 8 et plus pour les valeurs
    /// absolues ; `System.Runtime` est un `Meter` depuis .NET 9). Vide : aucun.
    /// </summary>
    public IReadOnlyList<string> Meters { get; init; } = [];

    /// <summary>Histogrammes suivis au plus par le processus visé.</summary>
    public int MaxHistograms { get; init; } = 10;

    /// <summary>Séries (instrument et étiquettes) suivies au plus par le processus visé.</summary>
    public int MaxTimeSeries { get; init; } = 1000;

    /// <summary>Durée totale (`null` : jusqu'à l'annulation).</summary>
    public TimeSpan? Duration { get; init; }
}

/// <summary>
/// Compteurs en direct d'un processus .NET par EventPipe : EventCounters et compteurs
/// `System.Diagnostics.Metrics`, lus au fil de l'eau (pas de fichier).
/// </summary>
public sealed class CounterSession
{
    /// <summary>Mot-clé `TimeSeriesValues` de MetricsEventSource.</summary>
    private const long TimeSeriesValuesKeyword = 0x2;

    private readonly CounterOptions _options;

    /// <summary>Session aux réglages <paramref name="options"/>.</summary>
    public CounterSession(CounterOptions options)
    {
        ArgumentNullException.ThrowIfNull(options);
        if (options.IntervalSeconds <= 0)
        {
            throw new ArgumentOutOfRangeException(nameof(options), "IntervalSeconds");
        }
        _options = options;
    }

    /// <summary>Avis non bloquants (limites atteintes, erreurs du processus visé).</summary>
    public Action<DiagnosticsNotice>? OnNotice { get; init; }

    /// <summary>Fournisseurs EventPipe de la session (identifiant de session de MetricsEventSource).</summary>
    internal static List<EventPipeProvider> Providers(CounterOptions options, string sessionId)
    {
        var interval = options.IntervalSeconds.ToString(CultureInfo.InvariantCulture);
        var providers = options.EventCounterProviders
            .Select(name => new EventPipeProvider(name, EventLevel.Informational, 0,
                new Dictionary<string, string> { ["EventCounterIntervalSec"] = interval }))
            .ToList();
        if (options.Meters.Count > 0)
        {
            providers.Add(new EventPipeProvider(EventPipeProviders.Metrics, EventLevel.Informational, TimeSeriesValuesKeyword,
                new Dictionary<string, string>
                {
                    ["SessionId"] = sessionId,
                    ["Metrics"] = string.Join(',', options.Meters),
                    ["RefreshInterval"] = interval,
                    ["MaxTimeSeries"] = options.MaxTimeSeries.ToString(CultureInfo.InvariantCulture),
                    ["MaxHistograms"] = options.MaxHistograms.ToString(CultureInfo.InvariantCulture),
                    ["ClientId"] = Guid.NewGuid().ToString(),
                }));
        }
        return providers;
    }

    /// <summary>
    /// Lit les compteurs jusqu'à la fin de <see cref="CounterOptions.Duration"/> ou
    /// l'annulation ; <paramref name="onValue"/> est appelé sur le fil de lecture, une valeur à la
    /// fois. Lève <see cref="DiagnosticsException"/> (`attachFailed`, `unsupportedRuntime`) si le
    /// processus est injoignable.
    /// </summary>
    public async Task RunAsync(Action<CounterValue> onValue, CancellationToken cancellationToken)
    {
        ArgumentNullException.ThrowIfNull(onValue);
        var sessionId = Guid.NewGuid().ToString();
        var parser = new CounterParser(sessionId, _options.IntervalSeconds, _options.EventCounterProviders, _options.Meters,
            _options.MaxHistograms, _options.MaxTimeSeries);
        var client = new DiagnosticsClient(_options.Pid);
        using var session = EventPipeRecorder.Start(client, _options.Pid, Providers(_options, sessionId), requestRundown: false, circularBufferMB: 64);
        using var source = new EventPipeEventSource(session.EventStream);
        source.Dynamic.All += traceEvent =>
        {
            if (!parser.TryParse(traceEvent, out var value, out var notice))
            {
                return;
            }
            if (value is not null)
            {
                onValue(value);
            }
            if (notice is not null)
            {
                OnNotice?.Invoke(notice);
            }
        };
        var reading = Task.Run(source.Process, CancellationToken.None);
        try
        {
            await Task.Delay(_options.Duration ?? Timeout.InfiniteTimeSpan, cancellationToken).ConfigureAwait(false);
        }
        catch (OperationCanceledException)
        {
            // Arrêt demandé : la session se ferme normalement.
        }
        await session.StopAsync(CancellationToken.None).ConfigureAwait(false);
        await reading.ConfigureAwait(false);
    }
}
