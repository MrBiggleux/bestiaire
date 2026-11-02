// Emplacements `fichier:ligne[:colonne]` dans un texte de log, pour les rendre cliquables :
// `src/a.ts:12:5`, `Program.cs(12,5)`, `C.java:12`, ` in C:\src\x.cs:line 42` (.NET),
// `File "x.py", line 12` (Python). Les URL (`http://hôte:8080`) et les adresses IP n'en sont pas.

/** Emplacement trouvé : plage `[start, end)` (UTF-16) du texte cliquable, fichier, ligne, colonne. */
export interface PathLocation {
  start: number;
  end: number;
  path: string;
  line: number;
  column?: number;
}

const LOCATION =
  /File "([^"\n]+)", line (\d+)|((?:(?<![A-Za-z])[A-Za-z]:(?=[\\/])(?!\/\/))?[\w.@~+\\/-]*?[\w@~+-]\.[A-Za-z]\w*)(?::line (\d+)|:(\d+)(?::(\d+))?|\((\d+)(?:,\s*(\d+))?\))/g;

/** Emplacements d'un texte, dans l'ordre (au-delà de `limit` caractères, le reste est ignoré). */
export function findLocations(text: string, limit = 100_000): PathLocation[] {
  const head = text.length > limit ? text.slice(0, limit) : text;
  const found: PathLocation[] = [];
  LOCATION.lastIndex = 0;
  for (let m = LOCATION.exec(head); m; m = LOCATION.exec(head)) {
    const start = m.index;
    const end = start + m[0].length;
    if (m[1] !== undefined) {
      found.push({ start, end, path: m[1], line: Number(m[2]) });
      continue;
    }
    const path = m[3];
    // `http://hôte.fr:443` : le chemin d'une URL n'est pas un fichier.
    if (
      path.startsWith('//') ||
      path.includes('://') ||
      head[start - 1] === ':' ||
      head[start - 1] === '/'
    )
      continue;
    const line = Number(m[4] ?? m[5] ?? m[7]);
    const column = m[6] ?? m[8];
    found.push({ start, end, path, line, ...(column ? { column: Number(column) } : {}) });
  }
  return found;
}
