using System.Runtime.CompilerServices;

namespace Bestiaire.Diagnostics.Tests;

public class CpuProfilerTests
{
    /// <summary>
    /// Le processus de test se profile lui-même (EventPipe le permet) pendant qu'un thread
    /// calcule dans une méthode connue : sa pile doit apparaître, nommée. La trace de chaque
    /// fenêtre, gardée, se relit par TraceLog sans les binaires natifs de TraceEvent.
    /// </summary>
    [Fact]
    public async Task Echantillonne_les_piles_d_un_processus_dotnet()
    {
        using var stop = new CancellationTokenSource();
        var busy = Task.Run(() => Spin(stop.Token));
        var windows = new List<ProfileWindow>();
        var profiler = new CpuProfiler(new CpuProfilerOptions
        {
            Pid = Environment.ProcessId,
            Window = TimeSpan.FromSeconds(1),
            Duration = TimeSpan.FromSeconds(2),
            KeepTraceFiles = true,
        });

        await profiler.RunAsync((window, _) =>
        {
            windows.Add(window);
            return Task.CompletedTask;
        }, CancellationToken.None);
        await stop.CancelAsync();
        await busy;

        Assert.True(profiler.Samples > 0);
        Assert.Equal(profiler.Samples, windows.Sum(w => w.Samples));
        Assert.All(windows, w => Assert.Equal(Environment.ProcessId, w.Pid));
        Assert.Contains(windows.SelectMany(w => w.Rows), r => r.Frames.Contains($"{nameof(CpuProfilerTests)}.{nameof(Spin)}", StringComparison.Ordinal));
        try
        {
            var trace = windows[0].TracePath!;
            Assert.True(File.Exists(trace));
            Assert.NotEmpty(SampleReader.ReadFile(trace, includeWaits: true));
        }
        finally
        {
            foreach (var window in windows)
            {
                File.Delete(window.TracePath!);
            }
        }
    }

    [Fact]
    public async Task Un_processus_injoignable_donne_une_erreur_codee()
    {
        var profiler = new CpuProfiler(new CpuProfilerOptions { Pid = int.MaxValue - 7, Duration = TimeSpan.FromSeconds(1) });
        var error = await Assert.ThrowsAsync<DiagnosticsException>(() => profiler.RunAsync((_, _) => Task.CompletedTask, CancellationToken.None));
        Assert.Equal(DiagnosticsErrors.AttachFailed, error.Code);
        Assert.Equal((int.MaxValue - 7).ToString(System.Globalization.CultureInfo.InvariantCulture), error.Subject);
    }

    [MethodImpl(MethodImplOptions.NoInlining)]
    internal static double Spin(CancellationToken token)
    {
        double total = 0;
        while (!token.IsCancellationRequested)
        {
            for (var i = 0; i < 100_000; i++)
            {
                total += Math.Sqrt(i);
            }
        }
        return total;
    }
}
