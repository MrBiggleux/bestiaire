namespace Bestiaire.Diagnostics;

/// <summary>Nature d'une valeur de compteur.</summary>
public enum CounterKind
{
    /// <summary>Valeur instantanée (EventCounter `Mean`, jauge, `ObservableGauge`).</summary>
    Gauge,

    /// <summary>Augmentation pendant l'intervalle (EventCounter `Sum`, `Counter`).</summary>
    Rate,

    /// <summary>Compteur qui monte et descend (`UpDownCounter`) : <see cref="CounterValue.Value"/> est sa valeur.</summary>
    UpDownCounter,

    /// <summary>Histogramme : centiles dans <see cref="CounterValue.Quantiles"/>.</summary>
    Histogram,

    /// <summary>L'instrument ne donne plus de valeur (rappel en échec, série disparue).</summary>
    Ended,
}

/// <summary>Centile d'un histogramme.</summary>
/// <param name="Percentile">Rang, de 0 à 1 (0.5, 0.95, 0.99).</param>
/// <param name="Value">Valeur au rang.</param>
public readonly record struct CounterQuantile(double Percentile, double Value);

/// <summary>Une valeur de compteur reçue.</summary>
/// <param name="TimestampUtc">Instant de la mesure.</param>
/// <param name="Provider">Fournisseur d'EventCounters (`System.Runtime`) ou nom du `Meter`.</param>
/// <param name="Name">Nom du compteur ou de l'instrument (`cpu-usage`, `http.server.request.duration`).</param>
/// <param name="DisplayName">Nom affiché donné par le fournisseur (EventCounters), sinon vide.</param>
/// <param name="Unit">Unité donnée par le fournisseur (`%`, `MB`, `ms`, `{request}`…), sinon vide.</param>
/// <param name="Kind">Nature de la valeur.</param>
/// <param name="Value">Valeur (augmentation pendant l'intervalle pour <see cref="CounterKind.Rate"/> ; somme pour un histogramme ; `NaN` si <see cref="CounterKind.Ended"/>).</param>
/// <param name="Total">Valeur absolue d'un `Counter` ou d'un `UpDownCounter` (.NET 8 et plus), sinon `null`.</param>
/// <param name="Tags">Étiquettes de la série (`clé=valeur,…`), vide sans étiquette.</param>
/// <param name="IntervalSeconds">Intervalle de la mesure.</param>
/// <param name="Quantiles">Centiles d'un histogramme, sinon vide.</param>
/// <param name="Count">Mesures d'un histogramme pendant l'intervalle, sinon `null`.</param>
public sealed record CounterValue(
    DateTime TimestampUtc,
    string Provider,
    string Name,
    string DisplayName,
    string Unit,
    CounterKind Kind,
    double Value,
    double? Total,
    string Tags,
    double IntervalSeconds,
    IReadOnlyList<CounterQuantile> Quantiles,
    int? Count);
