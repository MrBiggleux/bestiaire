// Regroupement et tri des résultats d'un rapport SARIF (`SarifReport`) pour un panneau :
// par règle, par sévérité ou par fichier, les plus graves d'abord. Fonctions pures.

import { compareSeverity, SEVERITIES } from './severity';
import type { Finding, Severity } from './types';

export type FindingGrouping = 'rule' | 'severity' | 'file';

export interface FindingGroup {
  /** Identifiant de la règle, sévérité ou chemin (`''` : sans fichier). */
  key: string;
  /** Sévérité la plus forte du groupe. */
  severity: Severity;
  findings: Finding[];
}

/** Du plus grave au moins grave, puis par fichier et par ligne. */
export function compareFindings(a: Finding, b: Finding): number {
  return (
    compareSeverity(a.severity, b.severity) ||
    (a.location?.path ?? '').localeCompare(b.location?.path ?? '') ||
    (a.location?.startLine ?? 0) - (b.location?.startLine ?? 0)
  );
}

function groupKey(finding: Finding, by: FindingGrouping): string {
  switch (by) {
    case 'rule':
      return finding.ruleId;
    case 'severity':
      return finding.severity;
    case 'file':
      return finding.location?.path ?? '';
  }
}

/** Groupes triés : les plus graves d'abord, puis par clé ; résultats triés dans chaque groupe. */
export function groupFindings(findings: readonly Finding[], by: FindingGrouping): FindingGroup[] {
  const groups = new Map<string, Finding[]>();
  for (const finding of findings) {
    const key = groupKey(finding, by);
    const list = groups.get(key);
    if (list) list.push(finding);
    else groups.set(key, [finding]);
  }
  return [...groups]
    .map(([key, list]) => {
      const sorted = [...list].sort(compareFindings);
      return { key, severity: sorted[0]!.severity, findings: sorted };
    })
    .sort((a, b) => compareSeverity(a.severity, b.severity) || a.key.localeCompare(b.key));
}

/** Nombre de résultats non supprimés par sévérité, comme `SarifReport::counts`. */
export function countBySeverity(findings: readonly Finding[]): Record<Severity, number> {
  const counts = Object.fromEntries(SEVERITIES.map((s) => [s, 0])) as Record<Severity, number>;
  for (const finding of findings) if (!finding.suppressed) counts[finding.severity] += 1;
  return counts;
}
