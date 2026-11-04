using System.Diagnostics;
using Microsoft.Diagnostics.NETCore.Client;

namespace Bestiaire.Diagnostics;

/// <summary>Processus .NET de la machine, auquel une session peut s'attacher.</summary>
/// <param name="Pid">Numéro du processus.</param>
/// <param name="Name">Nom lisible : l'assembly pour `dotnet MonApp.dll`, sinon le programme.</param>
/// <param name="CommandLine">Ligne de commande (Linux) ou chemin du programme, vide si illisible.</param>
public sealed record DotnetProcess(int Pid, string Name, string CommandLine);

/// <summary>
/// Liste des processus .NET Core 3 et plus qui publient un port de diagnostic : ceux de
/// l'utilisateur courant, dans le même `TMPDIR` (repris de Loginu `ProcessList`).
/// </summary>
public static class DotnetProcesses
{
    /// <summary>Processus .NET joignables, sauf celui-ci, triés par nom.</summary>
    public static IReadOnlyList<DotnetProcess> List()
    {
        var self = Environment.ProcessId;
        return DiagnosticsClient.GetPublishedProcesses()
            .Where(pid => pid != self)
            .Select(pid => new DotnetProcess(pid, NameOf(pid), CommandLineOf(pid)))
            .Where(p => p.Name.Length > 0)
            .OrderBy(p => p.Name, StringComparer.OrdinalIgnoreCase)
            .ToList();
    }

    /// <summary>Nom lisible d'un processus, vide s'il n'existe pas (ou plus).</summary>
    public static string NameOf(int pid)
    {
        try
        {
            using var process = Process.GetProcessById(pid);
            // `dotnet MonApp.dll` : le nom de l'assembly plutôt que « dotnet ».
            var command = CommandLineOf(pid);
            if (process.ProcessName == "dotnet" && command.Length > 0)
            {
                var dll = command.Split(' ', StringSplitOptions.RemoveEmptyEntries)
                    .FirstOrDefault(a => a.EndsWith(".dll", StringComparison.OrdinalIgnoreCase));
                if (dll is not null)
                {
                    return Path.GetFileNameWithoutExtension(dll);
                }
            }
            return process.ProcessName;
        }
        catch (ArgumentException)
        {
            return "";
        }
        catch (InvalidOperationException)
        {
            return "";
        }
    }

    /// <summary>Ligne de commande (Linux : `/proc/{pid}/cmdline` ; ailleurs : le chemin du programme).</summary>
    public static string CommandLineOf(int pid)
    {
        try
        {
            var cmdline = $"/proc/{pid}/cmdline";
            if (File.Exists(cmdline))
            {
                return File.ReadAllText(cmdline).Replace('\0', ' ').Trim();
            }
            using var process = Process.GetProcessById(pid);
            return process.MainModule?.FileName ?? "";
        }
        catch (Exception e) when (e is IOException or UnauthorizedAccessException or ArgumentException
            or InvalidOperationException or System.ComponentModel.Win32Exception)
        {
            return "";
        }
    }
}
