using Microsoft.Diagnostics.NETCore.Client;

namespace Bestiaire.Diagnostics;

/// <summary>Sessions EventPipe enregistrées dans un fichier `.nettrace`.</summary>
public static class EventPipeRecorder
{
    /// <summary>
    /// Enregistre une session EventPipe du processus <paramref name="pid"/> pendant
    /// <paramref name="duration"/> dans <paramref name="path"/>. Une annulation termine la session
    /// normalement (rundown compris) : le fichier reste lisible. Lève
    /// <see cref="DiagnosticsException"/> (`attachFailed`, `unsupportedRuntime`) si le port de
    /// diagnostic ne répond pas.
    /// </summary>
    /// <param name="pid">Processus visé.</param>
    /// <param name="providers">Fournisseurs activés.</param>
    /// <param name="path">Fichier `.nettrace` écrit.</param>
    /// <param name="duration">Durée de l'enregistrement.</param>
    /// <param name="requestRundown">Rundown à la fin (noms des méthodes compilées).</param>
    /// <param name="circularBufferMB">Tampon du runtime.</param>
    /// <param name="cancellationToken">Arrête l'enregistrement avant la fin.</param>
    public static async Task RecordAsync(
        int pid,
        IReadOnlyList<EventPipeProvider> providers,
        string path,
        TimeSpan duration,
        bool requestRundown = true,
        int circularBufferMB = 256,
        CancellationToken cancellationToken = default)
    {
        var client = new DiagnosticsClient(pid);
        using var session = Start(client, pid, providers, requestRundown, circularBufferMB);
        var file = File.Create(path);
        await using (file.ConfigureAwait(false))
        {
            var copy = session.EventStream.CopyToAsync(file, CancellationToken.None);
            try
            {
                await Task.Delay(duration, cancellationToken).ConfigureAwait(false);
            }
            catch (OperationCanceledException)
            {
                // Arrêt demandé : la session se termine normalement (rundown compris).
            }
            await session.StopAsync(CancellationToken.None).ConfigureAwait(false);
            await copy.ConfigureAwait(false);
        }
    }

    /// <summary>Démarre une session, erreurs du client converties en erreurs codées.</summary>
    internal static EventPipeSession Start(
        DiagnosticsClient client,
        int pid,
        IReadOnlyList<EventPipeProvider> providers,
        bool requestRundown,
        int circularBufferMB)
    {
        try
        {
            return client.StartEventPipeSession(providers, requestRundown, circularBufferMB);
        }
        catch (ServerNotAvailableException e)
        {
            throw new DiagnosticsException(DiagnosticsErrors.AttachFailed, Pid(pid), e.Message, e);
        }
        catch (UnsupportedCommandException e)
        {
            throw new DiagnosticsException(DiagnosticsErrors.UnsupportedRuntime, Pid(pid), e.Message, e);
        }
    }

    internal static string Pid(int pid) => pid.ToString(System.Globalization.CultureInfo.InvariantCulture);
}
