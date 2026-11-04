using System.Globalization;
using System.Text;
using System.Text.Json;

namespace Bestiaire.Diagnostics;

/// <summary>Un échantillon : la pile d'un thread à un instant (cadres de la racine à la feuille).</summary>
/// <param name="TimestampUtc">Instant de l'échantillon (UTC).</param>
/// <param name="ThreadId">Thread échantillonné.</param>
/// <param name="Frames">Cadres, de la racine (`Main`) à la feuille.</param>
/// <param name="WeightMs">Poids en millisecondes (période d'échantillonnage).</param>
public readonly record struct StackSample(DateTime TimestampUtc, int ThreadId, IReadOnlyList<string> Frames, double WeightMs);

/// <summary>
/// Échantillons cumulés d'une même pile, sur une fenêtre de temps et un thread : la forme des
/// lignes `frames` lues par `bestiaire-logparse` (profils CPU) et `flame::from_samples`.
/// </summary>
/// <param name="TimestampUtc">Premier échantillon de la cellule.</param>
/// <param name="ThreadId">Thread.</param>
/// <param name="Frames">Pile repliée `racine;…;feuille` (cadres nettoyés par <see cref="StackAggregator.Clean"/>).</param>
/// <param name="Leaf">Cadre en haut de la pile.</param>
/// <param name="Samples">Échantillons cumulés.</param>
/// <param name="WeightMs">Poids cumulé (ms).</param>
public sealed record StackRow(DateTime TimestampUtc, int ThreadId, string Frames, string Leaf, int Samples, double WeightMs);

/// <summary>
/// Cumule les échantillons par fenêtre de temps (100 ms par défaut), thread et pile (repris de
/// Loginu `StackAggregator`). Pas thread-safe : une instance par fenêtre lue.
/// </summary>
public sealed class StackAggregator
{
    private readonly TimeSpan _bucket;
    private readonly Dictionary<(long Bucket, int Thread, string Stack), Cell> _cells = new();

    private sealed class Cell
    {
        public DateTime First;
        public int Samples;
        public double Weight;
        public string Leaf = "";
    }

    /// <summary>Agrégateur aux cellules de <paramref name="bucket"/> (100 ms par défaut).</summary>
    public StackAggregator(TimeSpan? bucket = null)
    {
        _bucket = bucket ?? TimeSpan.FromMilliseconds(100);
        if (_bucket <= TimeSpan.Zero)
        {
            throw new ArgumentOutOfRangeException(nameof(bucket));
        }
    }

    /// <summary>Nombre de cellules (piles distinctes par fenêtre et thread) en attente.</summary>
    public int Count => _cells.Count;

    /// <summary>Ajoute un échantillon (ignoré s'il n'a pas de cadre).</summary>
    public void Add(StackSample sample)
    {
        if (sample.Frames.Count == 0)
        {
            return;
        }
        var stack = string.Join(';', sample.Frames.Select(Clean));
        var bucket = sample.TimestampUtc.Ticks / _bucket.Ticks;
        if (!_cells.TryGetValue((bucket, sample.ThreadId, stack), out var cell))
        {
            cell = new Cell { First = sample.TimestampUtc, Leaf = Clean(sample.Frames[^1]) };
            _cells[(bucket, sample.ThreadId, stack)] = cell;
        }
        if (sample.TimestampUtc < cell.First)
        {
            cell.First = sample.TimestampUtc;
        }
        cell.Samples++;
        cell.Weight += sample.WeightMs;
    }

    /// <summary>Cellules dans l'ordre chronologique (puis par thread) ; vide l'agrégateur.</summary>
    public IReadOnlyList<StackRow> Drain()
    {
        var rows = _cells
            .OrderBy(c => c.Value.First)
            .ThenBy(c => c.Key.Thread)
            .Select(c => new StackRow(c.Value.First, c.Key.Thread, c.Key.Stack, c.Value.Leaf, c.Value.Samples, c.Value.Weight))
            .ToList();
        _cells.Clear();
        return rows;
    }

    /// <summary>
    /// Nom d'un cadre sans ses paramètres (`OrderService.Load(int)` → `OrderService.Load`), ni
    /// `;` qui sépare les cadres d'une pile repliée.
    /// </summary>
    public static string Clean(string frame)
    {
        ArgumentNullException.ThrowIfNull(frame);
        var paren = frame.IndexOf('(', StringComparison.Ordinal);
        var name = paren > 0 ? frame[..paren] : frame;
        return name.Replace(';', ',').Trim();
    }
}

/// <summary>
/// Ligne JSON d'une pile cumulée (repris de Loginu) : `timestamp`, `message` (le cadre en haut
/// de la pile), `thread`, `process`, `pid`, `frames`, `samples`, `weight` (ms). Mêmes champs que
/// les profils CPU lus par `bestiaire-logparse` (`cpu_profile`) : Loginu la reçoit telle quelle.
/// </summary>
public static class StackJson
{
    /// <summary>Ligne JSON (sans fin de ligne) d'une pile cumulée du processus <paramref name="process"/>.</summary>
    public static string Line(StackRow row, string process, int pid)
    {
        ArgumentNullException.ThrowIfNull(row);
        using var buffer = new MemoryStream();
        using (var json = new Utf8JsonWriter(buffer))
        {
            json.WriteStartObject();
            json.WriteString("timestamp", row.TimestampUtc.ToString("yyyy-MM-ddTHH:mm:ss.fffZ", CultureInfo.InvariantCulture));
            json.WriteString("message", row.Leaf);
            json.WriteString("thread", row.ThreadId.ToString(CultureInfo.InvariantCulture));
            json.WriteString("process", process);
            json.WriteNumber("pid", pid);
            json.WriteString("frames", row.Frames);
            json.WriteNumber("samples", row.Samples);
            json.WriteNumber("weight", Math.Round(row.WeightMs, 3));
            json.WriteEndObject();
        }
        return Encoding.UTF8.GetString(buffer.ToArray());
    }
}
