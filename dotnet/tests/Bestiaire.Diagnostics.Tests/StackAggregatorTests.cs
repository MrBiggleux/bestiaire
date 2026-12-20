using System.Text.Json;

namespace Bestiaire.Diagnostics.Tests;

public class StackAggregatorTests
{
    private static readonly DateTime T0 = new(2026, 10, 19, 7, 41, 2, DateTimeKind.Utc);

    [Fact]
    public void Cumule_les_echantillons_par_fenetre_thread_et_pile()
    {
        var aggregator = new StackAggregator();
        string[] load = ["Program.Main", "OrderService.Load(int)", "SqlCommand.ExecuteReader()"];
        aggregator.Add(new StackSample(T0, 1, load, 1));
        aggregator.Add(new StackSample(T0.AddMilliseconds(30), 1, load, 1));
        // Autre thread, autre fenêtre de 100 ms.
        aggregator.Add(new StackSample(T0, 2, load, 1));
        aggregator.Add(new StackSample(T0.AddMilliseconds(150), 1, load, 1));
        // Sans cadre : ignoré.
        aggregator.Add(new StackSample(T0, 1, [], 1));

        var rows = aggregator.Drain();
        Assert.Equal(3, rows.Count);
        Assert.Equal(new StackRow(T0, 1, "Program.Main;OrderService.Load;SqlCommand.ExecuteReader", "SqlCommand.ExecuteReader", 2, 2.0), rows[0]);
        Assert.Equal(2, rows[1].ThreadId);
        Assert.Equal(0, aggregator.Count);
    }

    [Fact]
    public void Ecrit_les_lignes_json_lues_par_le_kit()
    {
        var aggregator = new StackAggregator();
        aggregator.Add(new StackSample(T0, 1, ["Program.Main", "OrderService.Load(int)"], 1.25));
        // Le document est libéré à la fin du test (CA2026, analyseurs des SDK 8.0.4xx).
        using var document = JsonDocument.Parse(StackJson.Line(aggregator.Drain()[0], "api-commandes", 42));
        var line = document.RootElement;

        Assert.Equal("2026-10-19T07:41:02.000Z", line.GetProperty("timestamp").GetString());
        Assert.Equal("OrderService.Load", line.GetProperty("message").GetString());
        Assert.Equal("1", line.GetProperty("thread").GetString());
        Assert.Equal("api-commandes", line.GetProperty("process").GetString());
        Assert.Equal(42, line.GetProperty("pid").GetInt32());
        Assert.Equal("Program.Main;OrderService.Load", line.GetProperty("frames").GetString());
        Assert.Equal(1, line.GetProperty("samples").GetInt32());
        Assert.Equal(1.25, line.GetProperty("weight").GetDouble());
    }

    [Theory]
    [InlineData("OrderService.Load(int, string)", "OrderService.Load")]
    [InlineData("Generic<A;B>.Run", "Generic<A,B>.Run")]
    [InlineData("  Program.Main  ", "Program.Main")]
    public void Nettoie_les_noms_de_cadres(string frame, string expected) =>
        Assert.Equal(expected, StackAggregator.Clean(frame));
}
