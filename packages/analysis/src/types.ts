// Types du contrat du crate `bestiaire-analysis` (sérialisation serde : camelCase,
// énumérations en minuscules ou en kebab-case, `Option` en `null`). Modifier les deux ensemble.

/* --- Erreurs -------------------------------------------------------------------------- */

export type AnalysisErrorCode =
  | 'invalidInput'
  | 'invalidSarif'
  | 'unexpectedOutput'
  | 'projectNotFound'
  | 'issueNotFound'
  | 'taskTimeout'
  | 'unexpectedResponse'
  | 'invalidUrl'
  | 'blocked'
  | 'timeout'
  | 'network'
  | 'tokenRejected'
  | 'forbidden'
  | 'notFound'
  | 'rateLimited'
  | 'api';

/** Tous les codes (`ErrorCode::ALL`), pour vérifier que l'application les traduit tous. */
export const ANALYSIS_ERROR_CODES: readonly AnalysisErrorCode[] = [
  'invalidInput',
  'invalidSarif',
  'unexpectedOutput',
  'projectNotFound',
  'issueNotFound',
  'taskTimeout',
  'unexpectedResponse',
  'invalidUrl',
  'blocked',
  'timeout',
  'network',
  'tokenRejected',
  'forbidden',
  'notFound',
  'rateLimited',
  'api',
];

export interface AnalysisError {
  code: AnalysisErrorCode;
  subject?: string;
  detail?: string;
}

/** Sévérité commune, de la moins grave à la plus grave (`Severity`). */
export type Severity = 'note' | 'low' | 'medium' | 'high' | 'critical';

/* --- SARIF (vue à plat : `sarif::SarifReport`) ----------------------------------------- */

export type SarifLevel = 'none' | 'note' | 'warning' | 'error';

export interface ToolInfo {
  name: string;
  version: string | null;
  /** `automationDetails.id` (`/language:csharp/`). */
  category: string | null;
}

export interface SarifRule {
  id: string;
  /** Outil ou pack de requêtes qui la définit (`codeql/csharp-queries`). */
  tool: string;
  name: string | null;
  shortDescription: string | null;
  fullDescription: string | null;
  helpText: string | null;
  helpMarkdown: string | null;
  helpUri: string | null;
  level: SarifLevel;
  securitySeverity: number | null;
  severity: Severity;
  precision: string | null;
  tags: string[];
  /** `problem`, `path-problem`… */
  kind: string | null;
}

/** Emplacement : chemin décodé (relatif à la racine des sources le plus souvent), zone. */
export interface Place {
  id: number | null;
  path: string | null;
  startLine: number | null;
  startColumn: number | null;
  endLine: number | null;
  /** Exclue. */
  endColumn: number | null;
  message: string | null;
  snippet: string | null;
}

/** Chemin des données : de la source au puits. */
export interface Flow {
  message: string | null;
  steps: Place[];
}

export interface Finding {
  /** Clé stable (règle et empreinte) : pour écarter un résultat localement. */
  key: string;
  ruleId: string;
  tool: string;
  category: string | null;
  level: SarifLevel;
  severity: Severity;
  securitySeverity: number | null;
  /** Texte brut. */
  message: string;
  location: Place | null;
  related: Place[];
  flows: Flow[];
  fingerprint: string | null;
  suppressed: boolean;
  suppressionJustification: string | null;
  baselineState: string | null;
  run: number;
}

export interface SarifReport {
  tools: ToolInfo[];
  rules: SarifRule[];
  findings: Finding[];
}

/* --- CodeQL ------------------------------------------------------------------------- */

export type BuildMode = 'none' | 'autobuild' | 'manual';

export type CodeqlSuite = 'code-scanning' | 'security-extended' | 'security-and-quality';

export interface CodeqlCli {
  program: string;
  /** `["codeql"]` pour `gh codeql`. */
  prefix: string[];
}

export interface CodeqlVersion {
  major: number;
  minor: number;
  patch: number;
  text: string;
}

/* --- SonarQube / SonarCloud ---------------------------------------------------------- */

export type Scanner = 'dotnet' | 'cli';

export type SonarFlavor = 'sonarqube' | 'sonarcloud';

export type TokenScheme = 'bearer' | 'basic';

/** Serveur configuré (le jeton n'est jamais sérialisé). */
export interface SonarServer {
  url: string;
  flavor: SonarFlavor;
  scheme: TokenScheme;
  organization?: string;
  localNetwork: boolean;
}

/** Branche ou PR analysée ; vide : la branche principale. */
export interface SonarTarget {
  branch?: string | null;
  pullRequest?: string | null;
}

export interface ProjectBinding {
  projectKey: string | null;
  projectName: string | null;
  organization: string | null;
  hostUrl: string | null;
}

export interface ReportTask {
  projectKey: string | null;
  serverUrl: string | null;
  serverVersion: string | null;
  dashboardUrl: string | null;
  ceTaskId: string | null;
  ceTaskUrl: string | null;
  branch: string | null;
  pullRequest: string | null;
}

export interface TextRange {
  startLine: number;
  endLine: number;
  startOffset: number | null;
  endOffset: number | null;
}

export interface Impact {
  softwareQuality: 'SECURITY' | 'RELIABILITY' | 'MAINTAINABILITY' | (string & {});
  severity: 'BLOCKER' | 'HIGH' | 'MEDIUM' | 'LOW' | 'INFO' | (string & {});
}

export interface IssueLocation {
  component: string;
  path: string | null;
  textRange: TextRange | null;
  message: string | null;
}

export interface IssueFlow {
  kind: string | null;
  description: string | null;
  locations: IssueLocation[];
}

export interface SonarIssue {
  key: string;
  rule: string;
  level: Severity;
  severity: string | null;
  type: 'BUG' | 'VULNERABILITY' | 'CODE_SMELL' | (string & {}) | null;
  component: string;
  path: string | null;
  project: string | null;
  line: number | null;
  textRange: TextRange | null;
  message: string;
  status: string | null;
  resolution: string | null;
  issueStatus: string | null;
  author: string | null;
  assignee: string | null;
  tags: string[];
  effort: string | null;
  creationDate: string | null;
  updateDate: string | null;
  impacts: Impact[];
  cleanCodeAttribute: string | null;
  flows: IssueFlow[];
  transitions: string[];
  actions: string[];
}

export interface RuleSummary {
  key: string;
  name: string | null;
  lang: string | null;
  langName: string | null;
}

export interface SonarIssueList {
  items: SonarIssue[];
  total: number;
  truncated: boolean;
  rules: RuleSummary[];
}

export interface SonarIssueQuery {
  resolved?: boolean | null;
  statuses?: string[];
  issueStatuses?: string[];
  types?: string[];
  severities?: string[];
  impactSeverities?: string[];
  rules?: string[];
  tags?: string[];
  inNewCodePeriod?: boolean;
  limit?: number | null;
}

export interface Hotspot {
  key: string;
  ruleKey: string | null;
  component: string;
  path: string | null;
  project: string | null;
  securityCategory: string | null;
  vulnerabilityProbability: 'HIGH' | 'MEDIUM' | 'LOW' | (string & {}) | null;
  level: Severity;
  status: 'TO_REVIEW' | 'REVIEWED' | (string & {}) | null;
  resolution: string | null;
  line: number | null;
  textRange: TextRange | null;
  message: string;
  author: string | null;
  assignee: string | null;
  creationDate: string | null;
  updateDate: string | null;
  flows: IssueFlow[];
}

export interface HotspotList {
  items: Hotspot[];
  total: number;
  truncated: boolean;
}

export interface HotspotQuery {
  status?: string | null;
  resolution?: string | null;
  inNewCodePeriod?: boolean;
  limit?: number | null;
}

export type GateStatus = 'ok' | 'warn' | 'error' | 'none';

export interface GateCondition {
  status: GateStatus;
  metricKey: string;
  comparator: string | null;
  errorThreshold: string | null;
  actualValue: string | null;
}

export interface QualityGate {
  status: GateStatus;
  conditions: GateCondition[];
  ignoredConditions: boolean;
}

export type TaskStatus = 'pending' | 'in-progress' | 'success' | 'failed' | 'canceled';

export interface CeTask {
  id: string;
  kind: string | null;
  componentKey: string | null;
  status: TaskStatus;
  analysisId: string | null;
  errorMessage: string | null;
  branch: string | null;
  pullRequest: string | null;
  submittedAt: string | null;
  startedAt: string | null;
  executedAt: string | null;
  executionTimeMs: number | null;
  warnings: string[];
}

export interface RuleSection {
  key: string;
  /** HTML. */
  content: string;
  context: string | null;
}

export interface RuleDetail {
  key: string;
  repo: string | null;
  name: string;
  lang: string | null;
  langName: string | null;
  severity: string | null;
  type: string | null;
  /** HTML (à assainir avant affichage). */
  htmlDesc: string | null;
  mdDesc: string | null;
  descriptionSections: RuleSection[];
  impacts: Impact[];
  cleanCodeAttribute: string | null;
  tags: string[];
}
