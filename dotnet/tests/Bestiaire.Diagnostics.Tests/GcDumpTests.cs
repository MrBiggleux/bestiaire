namespace Bestiaire.Diagnostics.Tests;

public class GcDumpTests
{
    private sealed class Marker
    {
        public int Value { get; init; }
    }

    /// <summary>
    /// Le processus de test fait le dump de son propre tas, l'écrit en `.gcdump`, puis le relit :
    /// les objets gardés en vie y figurent, avec leur type.
    /// </summary>
    [Fact]
    public async Task Ecrit_et_relit_le_dump_du_tas()
    {
        var kept = Enumerable.Range(0, 2_000).Select(i => new Marker { Value = i }).ToList();
        var path = Path.Combine(Path.GetTempPath(), $"bestiaire-test-{Guid.NewGuid():N}.gcdump");
        try
        {
            var collected = await GcDumpCollector.CollectAsync(Environment.ProcessId, path, TimeSpan.FromSeconds(60));
            var read = GcDumpReader.Read(path);

            foreach (var report in new[] { collected, read })
            {
                // Le runtime décrit un type imbriqué par son seul nom.
                var marker = Assert.Single(report.Types, t => t.Type == nameof(Marker));
                Assert.Equal(kept.Count, marker.Count);
                Assert.True(marker.Bytes >= kept.Count * 16L, $"{marker.Bytes} octets");
                Assert.Equal(report.TotalBytes, report.Types.Sum(t => t.Bytes));
                Assert.True(report.Objects > kept.Count);
                Assert.True(report.Types[0].Bytes >= report.Types[^1].Bytes);
            }
            // Le fichier écrit (comme celui de dotnet-gcdump) ne garde pas le processus d'origine.
            Assert.Equal(Environment.ProcessId, collected.ProcessId);
            GC.KeepAlive(kept);
        }
        finally
        {
            File.Delete(path);
        }
    }

    [Fact]
    public void Un_fichier_illisible_donne_une_erreur_codee()
    {
        var path = Path.Combine(Path.GetTempPath(), $"bestiaire-test-{Guid.NewGuid():N}.gcdump");
        File.WriteAllText(path, "pas un gcdump");
        try
        {
            var error = Assert.Throws<DiagnosticsException>(() => GcDumpReader.Read(path));
            Assert.Equal(DiagnosticsErrors.GcDumpUnreadable, error.Code);
            Assert.Equal(path, error.Subject);
        }
        finally
        {
            File.Delete(path);
        }
    }

    [Fact]
    public async Task Un_processus_absent_donne_une_erreur_codee()
    {
        var error = await Assert.ThrowsAsync<DiagnosticsException>(() => GcDumpCollector.CollectAsync(int.MaxValue - 7, "absent.gcdump"));
        Assert.Equal(DiagnosticsErrors.ProcessNotFound, error.Code);
    }
}
