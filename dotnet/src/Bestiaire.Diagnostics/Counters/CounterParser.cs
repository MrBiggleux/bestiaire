// Adapté de dotnet/diagnostics 10.0.750501 (ad724c4b, MIT),
// src/Microsoft.Diagnostics.Monitoring.EventPipe/Counters/TraceEventExtensions.cs (lecture des
// EventCounters et des évènements de MetricsEventSource) et CounterFilter.cs.
// Licensed to the .NET Foundation under one or more agreements. The .NET Foundation licenses
// this file to you under the MIT license.
// Différences : une valeur `CounterValue` au lieu des classes de charge utile ; erreurs et
// limites remises en avis codés (`DiagnosticsNotice`) au lieu de messages en anglais ; pas de
// session partagée (`SHARED`, ClientId) ni de cache statique entre sessions ; filtre réduit
// aux fournisseurs demandés et à l'intervalle ; métadonnées (unité) gardées par instrument.

using System.Globalization;
using Microsoft.Diagnostics.Tracing;

namespace Bestiaire.Diagnostics;

/// <summary>Lecture des évènements de compteurs d'une session (une instance par session).</summary>
internal sealed class CounterParser
{
    private readonly string _sessionId;
    private readonly int _intervalMs;
    private readonly double _intervalSeconds;
    private readonly HashSet<string> _eventCounterProviders;
    private readonly HashSet<string> _meters;
    private readonly int _maxHistograms;
    private readonly int _maxTimeSeries;
    private readonly Dictionary<(string Meter, string Instrument), string> _units = new();

    public CounterParser(string sessionId, double intervalSeconds, IEnumerable<string> eventCounterProviders, IEnumerable<string> meters, int maxHistograms, int maxTimeSeries)
    {
        _sessionId = sessionId;
        _intervalSeconds = intervalSeconds;
        _intervalMs = (int)(intervalSeconds * 1000);
        // Les noms de fournisseurs ne tiennent pas compte de la casse, ceux des compteurs si.
        _eventCounterProviders = new HashSet<string>(eventCounterProviders, StringComparer.OrdinalIgnoreCase);
        _meters = new HashSet<string>(meters, StringComparer.OrdinalIgnoreCase);
        _maxHistograms = maxHistograms;
        _maxTimeSeries = maxTimeSeries;
    }

    /// <summary>Lit un évènement : une valeur, un avis, ou rien.</summary>
    public bool TryParse(TraceEvent traceEvent, out CounterValue? value, out DiagnosticsNotice? notice)
    {
        value = null;
        notice = null;
        if (traceEvent.EventName == "EventCounters")
        {
            value = ParseEventCounter(traceEvent);
            return value is not null;
        }
        if (traceEvent.ProviderName != EventPipeProviders.Metrics)
        {
            return false;
        }
        switch (traceEvent.EventName)
        {
            case "BeginInstrumentReporting":
                BeginInstrument(traceEvent);
                return false;
            case "HistogramValuePublished":
                value = Histogram(traceEvent);
                break;
            case "GaugeValuePublished":
                value = Gauge(traceEvent);
                break;
            case "CounterRateValuePublished":
                value = CounterRate(traceEvent);
                break;
            case "UpDownCounterRateValuePublished":
                value = UpDownCounter(traceEvent);
                break;
            case "TimeSeriesLimitReached":
                notice = Mine(traceEvent) ? new DiagnosticsNotice(DiagnosticsErrors.TimeSeriesLimit, Text(_maxTimeSeries)) : null;
                break;
            case "HistogramLimitReached":
                notice = Mine(traceEvent) ? new DiagnosticsNotice(DiagnosticsErrors.HistogramLimit, Text(_maxHistograms)) : null;
                break;
            case "Error":
                notice = Mine(traceEvent) ? new DiagnosticsNotice(DiagnosticsErrors.CounterTargetError, null, (string)traceEvent.PayloadValue(1)) : null;
                break;
            case "ObservableInstrumentCallbackError":
                notice = Mine(traceEvent) ? new DiagnosticsNotice(DiagnosticsErrors.CounterCallbackError, null, (string)traceEvent.PayloadValue(1)) : null;
                break;
            case "MultipleSessionsNotSupportedError":
                // Notre session est celle qui tourne : l'erreur vise une session arrivée après.
                notice = Mine(traceEvent) ? null : new DiagnosticsNotice(DiagnosticsErrors.CounterSessionBusy);
                break;
            default:
                break;
        }
        return value is not null || notice is not null;
    }

    private CounterValue? ParseEventCounter(TraceEvent traceEvent)
    {
        if (traceEvent.PayloadValue(0) is not IDictionary<string, object> payloadValue
            || payloadValue["Payload"] is not IDictionary<string, object> fields)
        {
            return null;
        }
        // Plusieurs sessions sur un même fournisseur reçoivent toutes les valeurs, avec le plus
        // petit intervalle demandé : seules celles de notre intervalle sont gardées.
        var series = fields["Series"].ToString() ?? "";
        var name = fields["Name"].ToString() ?? "";
        if (!_eventCounterProviders.Contains(traceEvent.ProviderName) || Interval(series) != _intervalMs)
        {
            return null;
        }
        var intervalSec = Convert.ToDouble(fields["IntervalSec"], CultureInfo.InvariantCulture);
        var displayName = fields["DisplayName"].ToString() ?? "";
        var units = fields["DisplayUnits"].ToString() ?? "";
        var kind = CounterKind.Gauge;
        double value = 0;
        if (fields["CounterType"].Equals("Mean"))
        {
            value = Convert.ToDouble(fields["Mean"], CultureInfo.InvariantCulture);
        }
        else if (fields["CounterType"].Equals("Sum"))
        {
            kind = CounterKind.Rate;
            value = Convert.ToDouble(fields["Increment"], CultureInfo.InvariantCulture);
        }
        return new CounterValue(traceEvent.TimeStamp.ToUniversalTime(), traceEvent.ProviderName, name, displayName, units, kind, value, null, "", intervalSec, [], null);
    }

    private bool Mine(TraceEvent traceEvent) => (string)traceEvent.PayloadValue(0) == _sessionId;

    /// <summary>Évènement d'un instrument suivi par cette session (identifiant et `Meter`).</summary>
    private bool Included(TraceEvent traceEvent, out string meter, out string instrument)
    {
        meter = (string)traceEvent.PayloadValue(1);
        instrument = (string)traceEvent.PayloadValue(3);
        return Mine(traceEvent) && (_meters.Count == 0 || _meters.Contains(meter));
    }

    private void BeginInstrument(TraceEvent traceEvent)
    {
        if (!Included(traceEvent, out var meter, out var instrument) || traceEvent.Version < 1)
        {
            return;
        }
        _units[(meter, instrument)] = (string)traceEvent.PayloadValue(5) ?? "";
    }

    private string UnitOf(string meter, string instrument) => _units.GetValueOrDefault((meter, instrument), "");

    private CounterValue Make(TraceEvent traceEvent, string meter, string instrument, CounterKind kind, double value, double? total, string tags,
        IReadOnlyList<CounterQuantile>? quantiles = null, int? count = null) =>
        new(traceEvent.TimeStamp.ToUniversalTime(), meter, instrument, "", UnitOf(meter, instrument), kind, value, total, tags ?? "", _intervalSeconds, quantiles ?? [], count);

    private CounterValue? Gauge(TraceEvent traceEvent)
    {
        if (!Included(traceEvent, out var meter, out var instrument))
        {
            return null;
        }
        var tags = (string)traceEvent.PayloadValue(5);
        // Une valeur vide : pas de mesure pendant l'intervalle (rappel de la jauge en échec).
        return Number((string)traceEvent.PayloadValue(6)) is { } last
            ? Make(traceEvent, meter, instrument, CounterKind.Gauge, last, null, tags)
            : Make(traceEvent, meter, instrument, CounterKind.Ended, double.NaN, null, tags);
    }

    private CounterValue? CounterRate(TraceEvent traceEvent)
    {
        if (!Included(traceEvent, out var meter, out var instrument))
        {
            return null;
        }
        var tags = (string)traceEvent.PayloadValue(5);
        // Depuis .NET 8, la valeur absolue est publiée aussi.
        var absolute = traceEvent.Version >= 1 ? Number((string)traceEvent.PayloadValue(7)) : null;
        return Number((string)traceEvent.PayloadValue(6)) is { } rate
            ? Make(traceEvent, meter, instrument, CounterKind.Rate, rate, absolute, tags)
            : Make(traceEvent, meter, instrument, CounterKind.Ended, double.NaN, null, tags);
    }

    private CounterValue? UpDownCounter(TraceEvent traceEvent)
    {
        // La version 1 a ajouté la valeur.
        if (traceEvent.Version < 1 || !Included(traceEvent, out var meter, out var instrument))
        {
            return null;
        }
        var tags = (string)traceEvent.PayloadValue(5);
        var rateText = (string)traceEvent.PayloadValue(6);
        var valueText = (string)traceEvent.PayloadValue(7);
        // Un compteur observable donne une variation vide à sa première mesure.
        if (rateText.Length == 0)
        {
            rateText = valueText;
        }
        return Number(rateText) is not null && Number(valueText) is { } value
            ? Make(traceEvent, meter, instrument, CounterKind.UpDownCounter, value, value, tags)
            : Make(traceEvent, meter, instrument, CounterKind.Ended, double.NaN, null, tags);
    }

    private CounterValue? Histogram(TraceEvent traceEvent)
    {
        if (!Included(traceEvent, out var meter, out var instrument))
        {
            return null;
        }
        var tags = (string)traceEvent.PayloadValue(5);
        var quantiles = Quantiles((string)traceEvent.PayloadValue(6));
        int? count = null;
        double sum = 0;
        if (traceEvent.Version >= 1)
        {
            count = (int)traceEvent.PayloadValue(7);
            sum = (double)traceEvent.PayloadValue(8);
        }
        return Make(traceEvent, meter, instrument, CounterKind.Histogram, sum, null, tags, quantiles, count);
    }

    /// <summary>Centiles `0.5=12;0.95=40;0.99=80` (les centiles peuvent manquer).</summary>
    internal static List<CounterQuantile> Quantiles(string text)
    {
        var quantiles = new List<CounterQuantile>();
        foreach (var part in text.Split(';', StringSplitOptions.RemoveEmptyEntries))
        {
            var pair = part.Split('=', StringSplitOptions.RemoveEmptyEntries);
            if (pair.Length == 2 && Number(pair[0]) is { } key && Number(pair[1]) is { } value)
            {
                quantiles.Add(new CounterQuantile(key, value));
            }
        }
        return quantiles;
    }

    private static double? Number(string? text) =>
        double.TryParse(text, NumberStyles.Number | NumberStyles.Float, CultureInfo.InvariantCulture, out var value) ? value : null;

    /// <summary>Intervalle (ms) d'une série `Interval=1000`.</summary>
    internal static int Interval(string series)
    {
        const string prefix = "Interval=";
        return series.StartsWith(prefix, StringComparison.OrdinalIgnoreCase)
            && int.TryParse(series.AsSpan(prefix.Length), NumberStyles.Integer, CultureInfo.InvariantCulture, out var interval)
            ? interval
            : 0;
    }

    private static string Text(int value) => value.ToString(CultureInfo.InvariantCulture);
}
