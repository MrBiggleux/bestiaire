// Sévérité commune, comme `bestiaire_analysis::Severity` : mêmes lectures (GitHub / SARIF,
// score CVSS, SonarQube). Modifier les deux ensemble (mêmes cas dans les tests).

import type { Severity } from './types';

/** De la moins grave à la plus grave. */
export const SEVERITIES: readonly Severity[] = ['note', 'low', 'medium', 'high', 'critical'];

/** Rang de 0 (`note`) à 4 (`critical`). */
export function severityRank(severity: Severity): number {
  return SEVERITIES.indexOf(severity);
}

/** Pour trier du plus grave au moins grave : `list.sort((a, b) => compareSeverity(a.s, b.s))`. */
export function compareSeverity(a: Severity, b: Severity): number {
  return severityRank(b) - severityRank(a);
}

/** `critical`, `high` / `error`, `medium` / `moderate` / `warning`, `low` ; le reste : `note`. */
export function parseSeverity(text: string): Severity {
  switch (text.trim().toLowerCase()) {
    case 'critical':
      return 'critical';
    case 'high':
    case 'error':
      return 'high';
    case 'medium':
    case 'moderate':
    case 'warning':
      return 'medium';
    case 'low':
      return 'low';
    default:
      return 'note';
  }
}

/** Score `security-severity` (0 à 10), seuils de GitHub. */
export function severityFromScore(score: number): Severity {
  if (score >= 9) return 'critical';
  if (score >= 7) return 'high';
  if (score >= 4) return 'medium';
  if (score > 0) return 'low';
  return 'note';
}

/** Sévérité de SonarQube (ancienne ou d'impact) ; `CRITICAL` y est le deuxième niveau. */
export function sonarSeverity(text: string): Severity {
  switch (text.trim().toUpperCase()) {
    case 'BLOCKER':
      return 'critical';
    case 'CRITICAL':
    case 'HIGH':
      return 'high';
    case 'MAJOR':
    case 'MEDIUM':
      return 'medium';
    case 'MINOR':
    case 'LOW':
      return 'low';
    default:
      return 'note';
  }
}
