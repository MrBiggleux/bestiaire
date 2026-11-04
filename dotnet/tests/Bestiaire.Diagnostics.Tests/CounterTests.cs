using System.Diagnostics.Metrics;

namespace Bestiaire.Diagnostics.Tests;

public class CounterTests
{
    /// <summary>
    /// Le processus de test lit ses propres compteurs : EventCounters du runtime et un `Meter`
    /// de test (compteur incrémenté, jauge observable, histogramme).
    /// </summary>
    [Fact]
    public async Task Lit_les_event_counters_et_les_compteurs_metrics()
    {
        using var meter = new Meter("Bestiaire.Diagnostics.Tests");
        var requests = meter.CreateCounter<long>("requests", "{request}");
        var duration = meter.CreateHistogram<double>("duration", "ms");
        meter.CreateObservableGauge("queue", () => 7, "{item}");
        using var stop = new CancellationTokenSource();
        var traffic = Task.Run(async () =>
        {
            while (!stop.IsCancellationRequested)
            {
                requests.Add(1, new KeyValuePair<string, object?>("route", "/orders"));
                duration.Record(12.5);
                await Task.Delay(20);
            }
        });
        var values = new List<CounterValue>();
        var session = new CounterSession(new CounterOptions
        {
            Pid = Environment.ProcessId,
            Meters = ["Bestiaire.Diagnostics.Tests"],
            Duration = TimeSpan.FromSeconds(4),
        });

        await session.RunAsync(v =>
        {
            lock (values)
            {
                values.Add(v);
            }
        }, CancellationToken.None);
        await stop.CancelAsync();
        await traffic;

        Assert.Contains(values, v => v.Provider == CounterOptions.SystemRuntime && v.Name == "cpu-usage" && v.Kind == CounterKind.Gauge);
        Assert.Contains(values, v => v.Provider == CounterOptions.SystemRuntime && v.Kind == CounterKind.Rate);
        var rate = Assert.Single(values, v => v.Name == "requests" && v.Kind == CounterKind.Rate && v.Value > 0 && v == values.Last(x => x.Name == "requests"));
        Assert.Equal("{request}", rate.Unit);
        Assert.Equal("route=/orders", rate.Tags);
        Assert.True(rate.Total >= rate.Value);
        Assert.Contains(values, v => v.Name == "queue" && v.Kind == CounterKind.Gauge && v.Value == 7);
        var histogram = values.Last(v => v.Name == "duration");
        Assert.Equal(CounterKind.Histogram, histogram.Kind);
        Assert.Contains(histogram.Quantiles, q => q.Percentile == 0.5 && q.Value > 12 && q.Value < 13);
    }

    [Fact]
    public void Lit_les_centiles_et_l_intervalle()
    {
        Assert.Equal([new CounterQuantile(0.5, 12), new CounterQuantile(0.95, 40.5)], CounterParser.Quantiles("0.5=12;0.95=40.5;x=1;;"));
        Assert.Empty(CounterParser.Quantiles(""));
        Assert.Equal(1000, CounterParser.Interval("Interval=1000"));
        Assert.Equal(0, CounterParser.Interval("autre"));
    }

    [Fact]
    public void Demande_les_fournisseurs_attendus()
    {
        var providers = CounterSession.Providers(new CounterOptions { Pid = 1, IntervalSeconds = 2, Meters = ["A", "B"] }, "session");
        Assert.Equal(["System.Runtime", "System.Diagnostics.Metrics"], providers.Select(p => p.Name));
        Assert.Equal("2", providers[0].Arguments!["EventCounterIntervalSec"]);
        Assert.Equal("A,B", providers[1].Arguments!["Metrics"]);
        Assert.Equal("session", providers[1].Arguments!["SessionId"]);
        Assert.Single(CounterSession.Providers(new CounterOptions { Pid = 1 }, "s"));
    }
}
