namespace Bestiaire.Diagnostics;

/// <summary>
/// Codes des erreurs et des avis de la bibliothèque, comme les erreurs `{ code, subject?, detail? }`
/// des crates du kit : jamais de texte traduit, chaque application traduit le code. Le détail est
/// le message technique d'origine (en anglais), à montrer tel quel sous le texte traduit.
/// </summary>
public static class DiagnosticsErrors
{
    /// <summary>Aucun processus de ce numéro (sujet : le pid).</summary>
    public const string ProcessNotFound = "processNotFound";

    /// <summary>
    /// Port de diagnostic injoignable : processus terminé, autre utilisateur, .NET Framework,
    /// `DOTNET_EnableDiagnostics=0`, conteneur ou autre `TMPDIR` (sujet : le pid).
    /// </summary>
    public const string AttachFailed = "attachFailed";

    /// <summary>Commande refusée par le runtime visé (trop ancien) (sujet : le pid).</summary>
    public const string UnsupportedRuntime = "unsupportedRuntime";

    /// <summary>Avis : une fenêtre de profilage illisible a été ignorée (détail : la cause).</summary>
    public const string WindowUnreadable = "windowUnreadable";

    /// <summary>Fichier `.gcdump` illisible (sujet : le chemin).</summary>
    public const string GcDumpUnreadable = "gcdumpUnreadable";

    /// <summary>Le dump du tas n'a pas abouti (délai dépassé, pas de tas .NET) (sujet : le pid).</summary>
    public const string GcDumpFailed = "gcdumpFailed";

    /// <summary>Avis : erreur signalée par le processus visé pour ses compteurs (détail : son message).</summary>
    public const string CounterTargetError = "counterTargetError";

    /// <summary>Avis : exception dans le rappel d'un instrument observable (détail : son message).</summary>
    public const string CounterCallbackError = "counterCallbackError";

    /// <summary>Avis : limite des histogrammes suivis atteinte (sujet : la limite).</summary>
    public const string HistogramLimit = "histogramLimit";

    /// <summary>Avis : limite des séries suivies atteinte (sujet : la limite).</summary>
    public const string TimeSeriesLimit = "timeSeriesLimit";

    /// <summary>Avis : une autre session de métriques occupe déjà le processus (.NET 7 et avant).</summary>
    public const string CounterSessionBusy = "counterSessionBusy";
}

/// <summary>Erreur codée de la bibliothèque (voir <see cref="DiagnosticsErrors"/>).</summary>
public sealed class DiagnosticsException : Exception
{
    /// <summary>Crée une erreur codée.</summary>
    public DiagnosticsException(string code, string? subject = null, string? detail = null, Exception? inner = null)
        : base(detail is null ? code : $"{code}: {detail}", inner)
    {
        Code = code;
        Subject = subject;
        Detail = detail;
    }

    /// <summary>Code stable (<see cref="DiagnosticsErrors"/>).</summary>
    public string Code { get; }

    /// <summary>Objet de l'erreur : pid, chemin, limite…</summary>
    public string? Subject { get; }

    /// <summary>Message technique d'origine.</summary>
    public string? Detail { get; }
}

/// <summary>
/// Avis non bloquant (fenêtre ignorée, limite atteinte…) : même forme qu'une erreur codée,
/// remis par le rappel `OnNotice` des sessions.
/// </summary>
public sealed record DiagnosticsNotice(string Code, string? Subject = null, string? Detail = null);
