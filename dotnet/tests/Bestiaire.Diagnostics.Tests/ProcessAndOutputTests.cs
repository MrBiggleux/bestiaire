namespace Bestiaire.Diagnostics.Tests;

public class ProcessAndOutputTests
{
    [Fact]
    public void Nomme_les_processus()
    {
        Assert.NotEqual("", DotnetProcesses.NameOf(Environment.ProcessId));
        Assert.Equal("", DotnetProcesses.NameOf(int.MaxValue - 7));
        Assert.DoesNotContain(DotnetProcesses.List(), p => p.Pid == Environment.ProcessId);
    }

    /// <summary>
    /// TraceEvent sans ses binaires natifs Windows (ETW, PDB Windows) : ils n'arrivent pas dans la
    /// sortie d'un projet qui référence la bibliothèque.
    /// </summary>
    [Theory]
    [InlineData("msdia140.dll")]
    [InlineData("KernelTraceControl.dll")]
    public void TraceEvent_sans_binaires_natifs(string file)
    {
        var found = Directory.EnumerateFiles(AppContext.BaseDirectory, file, SearchOption.AllDirectories);
        Assert.Empty(found);
        Assert.True(File.Exists(Path.Combine(AppContext.BaseDirectory, "Microsoft.Diagnostics.Tracing.TraceEvent.dll")));
    }
}
