// Types du contrat du crate `bestiaire-connectors` (sérialisés en camelCase par serde). À
// garder alignés sur le Rust : manifeste, erreurs, sites et résultats des actions.

/* --- Manifeste et registre ------------------------------------------------------------- */

export type Permission =
  { kind: 'network'; hosts: string[] } | { kind: 'readPages' } | { kind: 'writePages' };

export interface ActionSpec {
  id: string;
  title: string;
  description: string;
  /** Schéma JSON des paramètres. */
  inputSchema: unknown;
}

export interface ConnectorManifest {
  id: string;
  name: string;
  version: string;
  description: string;
  permissions: Permission[];
  actions: ActionSpec[];
  /**
   * Connecteur dont un site peut prêter son jeton à un site de celui-ci (même hôte) : envoyer
   * `tokenFrom: <identifiant du site>` dans les réglages. Confluence ← Jira.
   */
  credentialsFrom?: string;
}

/** Connecteur tel que le présente le registre (`ConnectorRegistry::list`). */
export interface ConnectorInfo extends ConnectorManifest {
  enabled: boolean;
}

/* --- Erreurs --------------------------------------------------------------------------- */

/** Codes de `bestiaire_connectors::ErrorCode` ; l'application fournit un texte pour chacun. */
export type ConnectorErrorCode =
  /* Registre */
  | 'unknownConnector'
  | 'disabled'
  | 'unknownAction'
  | 'notConfigurable'
  | 'invalidInput'
  | 'cancelled'
  /* Sites (Jira, Confluence) et comptes GitHub */
  | 'noSite'
  | 'unknownSite'
  | 'siteNotConfigured'
  | 'duplicateSite'
  /* Références */
  | 'invalidReference'
  | 'unrecognizedUrl'
  | 'shortLink'
  | 'issueNotFound'
  | 'pageNotFound'
  | 'accountRequired'
  | 'unexpectedResponse'
  | 'tooLarge'
  | 'keyringUnavailable'
  /* GitHub */
  | 'pullRequestNotFound'
  | 'missingScope'
  | 'ssoRequired'
  | 'ownPullRequest'
  | 'deviceCodeExpired'
  | 'authorizationDenied'
  | 'deviceFlowDisabled'
  /* Réseau */
  | 'invalidUrl'
  | 'blocked'
  | 'timeout'
  | 'network'
  | 'tokenRejected'
  | 'forbidden'
  | 'notFound'
  | 'rateLimited'
  | 'api'
  /* Connecteurs propres à une application */
  | 'failed';

/** Tous les codes, dans l'ordre du Rust (pour vérifier qu'une application les traduit tous). */
export const CONNECTOR_ERROR_CODES: readonly ConnectorErrorCode[] = [
  'unknownConnector',
  'disabled',
  'unknownAction',
  'notConfigurable',
  'invalidInput',
  'cancelled',
  'noSite',
  'unknownSite',
  'siteNotConfigured',
  'duplicateSite',
  'invalidReference',
  'unrecognizedUrl',
  'shortLink',
  'issueNotFound',
  'pageNotFound',
  'accountRequired',
  'unexpectedResponse',
  'tooLarge',
  'keyringUnavailable',
  'pullRequestNotFound',
  'missingScope',
  'ssoRequired',
  'ownPullRequest',
  'deviceCodeExpired',
  'authorizationDenied',
  'deviceFlowDisabled',
  'invalidUrl',
  'blocked',
  'timeout',
  'network',
  'tokenRejected',
  'forbidden',
  'notFound',
  'rateLimited',
  'api',
  'failed',
];

export interface ConnectorError {
  code: ConnectorErrorCode;
  subject?: string;
  detail?: string;
}

/* --- Atlassian (Jira, Confluence) ------------------------------------------------------ */

/** Hébergement d'un site, choisi par l'utilisateur (jamais deviné par le moteur). */
export type Deployment = 'cloud' | 'server';

export type AtlassianAuth =
  | { type: 'none' }
  /** Cloud : e-mail + jeton d'API ; auto-hébergé : identifiant + mot de passe. */
  | { type: 'basic'; username: string; token: string; hasToken?: boolean }
  /** Auto-hébergé : jeton d'accès personnel. */
  | { type: 'bearer'; token: string; hasToken?: boolean };

interface AtlassianSiteBase {
  id: string;
  name: string;
  baseUrl: string;
  deployment: Deployment;
  auth: AtlassianAuth;
  /**
   * Serveur du réseau local (Data Center interne) : l'utilisateur lève pour ce site la
   * protection contre les adresses locales et privées. Absent : internet public seulement.
   */
  localNetwork?: boolean;
}

export interface JiraSite extends AtlassianSiteBase {
  defaultProject?: string | null;
}

export interface JiraConfig {
  sites: JiraSite[];
}

/** Catégorie de statut : sert à la couleur (à faire, en cours, terminé). */
export type StatusCategory = 'new' | 'indeterminate' | 'done';

export interface JiraIssue {
  key: string;
  siteId: string;
  siteName: string;
  url: string;
  summary: string;
  status: { name: string; category: StatusCategory | (string & {}) } | null;
  issueType: { name: string; iconUrl: string | null } | null;
  priority: { name: string; iconUrl: string | null } | null;
  assignee: { name: string; avatarUrl: string | null } | null;
  reporter: { name: string; avatarUrl: string | null } | null;
  project: string | null;
  created: string | null;
  updated: string | null;
  dueDate: string | null;
  resolution: string | null;
  labels: string[];
  description: string | null;
}

export interface JiraIssueList {
  issues: JiraIssue[];
  /** Il restait des tickets au-delà du plafond demandé. */
  truncated: boolean;
}

export interface JiraFilter {
  id: string;
  name: string;
  jql: string | null;
  favourite: boolean;
  owner: string | null;
}

export interface JiraBoardInfo {
  id: number;
  name: string;
  kind: 'scrum' | 'kanban' | 'simple' | (string & {});
  project: string | null;
}

export interface JiraBoard {
  id: number;
  name: string;
  kind: JiraBoardInfo['kind'];
  sprint: { id: number; name: string; endDate: string | null } | null;
  columns: { name: string; issues: JiraIssue[] }[];
  truncated: boolean;
}

/** Commentaire d'un ticket (actions `issue_detail`, `comments`, `comment`). */
export interface JiraComment {
  id: string;
  author: { name: string; avatarUrl: string | null } | null;
  /** Markdown (converti de l'ADF sur Cloud, du balisage wiki en auto-hébergé). */
  body: string;
  created: string | null;
  updated: string | null;
  /** `…/browse/KEY?focusedCommentId=ID`. */
  url: string;
}

/** Une page de commentaires (`nextStartAt` : début de la suivante, `null` s'il n'y en a plus). */
export interface JiraCommentPage {
  comments: JiraComment[];
  startAt: number;
  total: number;
  nextStartAt: number | null;
}

/** Champ obligatoire de l'écran d'une transition : signalé, jamais rempli par le kit. */
export interface JiraTransitionField {
  id: string;
  name: string;
  kind: string | null;
}

export interface JiraTransition {
  id: string;
  name: string;
  to: { name: string; category: StatusCategory | (string & {}) } | null;
  hasScreen: boolean;
  /**
   * Non vide : la transition échouera (`invalidInput` de sujet `fields`) ; ouvrir le ticket
   * dans Jira.
   */
  requiredFields: JiraTransitionField[];
}

/** Action `issue_detail`. */
export interface JiraIssueDetail {
  issue: JiraIssue;
  /** Description entière en Markdown. */
  description: string | null;
  comments: JiraCommentPage;
  /** Vide en lecture anonyme. */
  transitions: JiraTransition[];
  /**
   * Relations (toujours rendues par le moteur ; facultatives pour les données simulées des
   * applications) : ticket parent, sous-tâches, tickets liés, pièces jointes.
   */
  parent?: JiraIssue | null;
  subtasks?: JiraIssue[];
  links?: JiraIssueLink[];
  attachments?: JiraAttachment[];
}

/** Lien vers un autre ticket, lu depuis ce ticket (`blocks`, `is blocked by`…). */
export interface JiraIssueLink {
  id: string;
  relation: string;
  issue: JiraIssue;
}

/** Pièce jointe : jamais téléchargée par le kit ; `url` est construite sur le site. */
export interface JiraAttachment {
  id: string;
  filename: string;
  /** Octets. */
  size: number;
  mimeType: string | null;
  created: string | null;
  author: { name: string; avatarUrl: string | null } | null;
  url: string;
}

/** Action `projects`. */
export interface JiraProject {
  id: string;
  key: string;
  name: string;
}

/** Action `issue_types` : `subtask`, un type de sous-tâche (exige `parent`). */
export interface JiraIssueType {
  id: string;
  name: string;
  subtask: boolean;
}

/** Action `create_issue` (description en Markdown). */
export interface JiraNewIssue {
  project: string;
  issueTypeId: string;
  summary: string;
  description?: string;
  parent?: string;
  labels?: string[];
  siteId?: string;
}

/** Action `log_work` : l'entrée enregistrée. */
export interface JiraWorklog {
  id: string;
  timeSpentSeconds: number;
  /** Durée telle que Jira l'affiche (`1h 30m`). */
  timeSpent: string | null;
  started: string | null;
  author: { name: string; avatarUrl: string | null } | null;
}

/** Action `assignable_users` ; `accountId` est l'identifiant à rendre à `assign`. */
export interface JiraUser {
  /** `accountId` sur Cloud, identifiant de connexion (`name`) en auto-hébergé. */
  accountId: string;
  name: string;
  avatarUrl: string | null;
}

export interface JiraTestResult {
  serverTitle: string | null;
  version: string | null;
  deploymentType: string | null;
  user: string | null;
}

export interface ConfluenceSite extends AtlassianSiteBase {
  /**
   * À l'enregistrement seulement : identifiant d'un site du connecteur `credentialsFrom`
   * (Jira) de même hôte dont le jeton est repris. Le moteur le lit au trousseau et retire ce
   * champ ; l'interface ne voit jamais le jeton.
   */
  tokenFrom?: string;
}

export interface ConfluenceConfig {
  sites: ConfluenceSite[];
}

export interface ConfluencePage {
  id: string;
  siteId: string;
  siteName: string;
  url: string;
  title: string;
  kind: 'page' | 'blogpost' | (string & {});
  space: { key: string; name: string | null } | null;
  author: string | null;
  modified: string | null;
  version: number | null;
  /** Recherche sur Cloud : extrait du texte trouvé, sans balisage. */
  excerpt?: string;
  /** Action `changes` seulement : dernière modification faite par l'utilisateur lui-même. */
  byMe?: boolean;
}

export interface ConfluencePageList {
  pages: ConfluencePage[];
  truncated: boolean;
}

/** Action `spaces`. */
export interface ConfluenceSpace {
  key: string;
  name: string;
  kind: 'global' | 'personal' | (string & {}) | null;
  url: string;
}

/** Action `page_tree` : un niveau de l'arborescence d'un espace. */
export interface ConfluencePageTree {
  pages: (ConfluencePage & { hasChildren: boolean })[];
  truncated: boolean;
}

/** Action `search` : `next` se rend en `after` pour la page suivante (opaque). */
export interface ConfluencePageSearch extends ConfluencePageList {
  next: string | null;
}

/** Action `page_body` : corps d'une page en Markdown, en lecture seule. */
export interface ConfluencePageBody {
  id: string;
  siteId: string;
  title: string;
  kind: 'page' | 'blogpost' | (string & {});
  url: string;
  version: number | null;
  spaceKey: string | null;
  /**
   * Markdown (GFM) : code avec son langage, panneaux en alertes `> [!NOTE]`, tableaux,
   * cases à cocher ; une macro sans équivalent devient `` `{nom}` ``.
   */
  markdown: string;
}

/**
 * Action `comment` : commentaire en Markdown (écrit au format de stockage) au pied d'une page
 * ou d'un billet ; `url`, l'adresse du commentaire quand Confluence la donne.
 */
export interface ConfluenceComment {
  id: string;
  pageId: string;
  url: string | null;
}

/* --- Webhook --------------------------------------------------------------------------- */

/**
 * Résultat des actions `post` et `send` : le statut HTTP rendu par le service, tel quel. Un
 * webhook de connecteur Office 365 (Teams, retiré) est refusé : `invalidUrl`, détail
 * `WEBHOOK_RETIRED_TEAMS_CONNECTOR`.
 */
export interface WebhookResult {
  status: number;
}

/** Détail de `invalidUrl` pour un webhook entrant de connecteur Office 365 (Teams). */
export const WEBHOOK_RETIRED_TEAMS_CONNECTOR = 'office365-connector';

/** Service d'une notification (`send`) : la forme du message en dépend. */
export type WebhookService =
  'teams' | 'slack' | 'discord' | 'google-chat' | 'mattermost' | 'generic';
export type WebhookLevel = 'info' | 'success' | 'warning' | 'error';

/** Message de l'action `send`, textes traduits par l'application ; tout est facultatif. */
export interface WebhookMessage {
  level?: WebhookLevel;
  /** Une ligne ; vide : la première ligne de `text`. */
  title?: string;
  text?: string;
  facts?: { name: string; value: string }[];
  link?: string;
  /** Libellé du lien ; vide : son hôte. */
  linkText?: string;
  /** Application d'origine, dans la charge `generic`. */
  source?: string;
  /** Champs ajoutés à la charge `generic` (jamais à la place d'un champ commun). */
  context?: Record<string, unknown>;
}

/* --- GitHub ---------------------------------------------------------------------------- */
// Contrat du module `bestiaire_connectors::github` (repris de Gitsune ae9906a). Dates en
// secondes Unix (`UnixTime`), énumérations en kebab-case, comme Gitsune.

/** Secondes depuis l'époque Unix (UTC). */
export type UnixTime = number;

export type GitHubAuth =
  /** Lecture anonyme des dépôts publics (REST seulement). */
  | { type: 'none' }
  /** Jeton d'accès personnel, classique (`ghp_`) ou à granularité fine (`github_pat_`). */
  | { type: 'pat'; token: string; hasToken?: boolean }
  /** Jeton OAuth de la connexion par code (`login_start` puis `login_wait`). */
  | { type: 'oauth'; token: string; scopes?: string[]; hasToken?: boolean };

export interface GitHubAccount {
  id: string;
  name: string;
  /** `github.com`, hôte d'un GitHub Enterprise Server, ou origine `http://…` interne. */
  host: string;
  auth: GitHubAuth;
  /** Identifiant chez GitHub, lu à la vérification ou à la connexion. */
  login?: string;
  /** Serveur du réseau local déclaré par l'utilisateur (protection SSRF levée pour lui). */
  localNetwork?: boolean;
  /** Application OAuth de la connexion par code sur ce serveur (GHES). */
  oauthClientId?: string;
  /** Racine de l'API REST imposée (adresse d'API saisie qui ne se déduit pas de l'hôte). */
  apiRoot?: string;
}

export interface GitHubConfig {
  accounts: GitHubAccount[];
}

export interface RateLimit {
  limit: number;
  remaining: number;
  used: number;
  /** Remise à zéro (secondes Unix). */
  reset: UnixTime;
  /** `core`, `graphql`, `search`… */
  resource: string | null;
}

export type TokenKind = 'classic' | 'fineGrained' | 'oauth' | 'app' | 'unknown';

/** Résultat de l'action `test` (et `check` de `login_wait`). */
export interface AccountCheck {
  login: string;
  name: string | null;
  avatarUrl: string | null;
  email: string | null;
  tokenKind: TokenKind;
  /** Portées accordées ; `null` : illisibles (jeton à granularité fine). */
  scopes: string[] | null;
  /** Portées voulues absentes ; vide si on ne peut pas le savoir. */
  missingScopes: string[];
  rateLimit: RateLimit | null;
}

/** Résultat de `login_start` : code à afficher, page où l'entrer. */
export interface DeviceLogin {
  flowId: string;
  userCode: string;
  verificationUri: string;
  /** Durée de validité du code (secondes). */
  expiresIn: number;
  interval: number;
}

/** Résultat de `login_wait` : le compte enregistré (sans jeton) et sa vérification. */
export interface DeviceLoginResult {
  account: GitHubAccount;
  check: AccountCheck;
}

/** Dépôt d'une adresse distante Git (`parseGitRemote`). */
export interface GitRemote {
  /** En minuscules ; port gardé pour une adresse web seulement. */
  host: string;
  owner: string;
  name: string;
}

export interface RepoRef {
  owner: string;
  name: string;
}

export interface Repository {
  fullName: string;
  name: string;
  owner: string;
  description: string | null;
  httpsUrl: string;
  sshUrl: string | null;
  webUrl: string;
  private: boolean;
  fork: boolean;
  archived: boolean;
  defaultBranch: string | null;
  language: string | null;
  pushedAt: UnixTime | null;
}

export interface RepositoryList {
  items: Repository[];
  truncated: boolean;
}

/** Dépôt de la vue d'ensemble (`repository_overview`) : compteurs ouverts et dernière activité. */
export interface RepositoryOverview {
  fullName: string;
  name: string;
  owner: string;
  description: string | null;
  webUrl: string;
  private: boolean;
  fork: boolean;
  archived: boolean;
  language: string | null;
  /** Couleur du langage chez GitHub (hexadécimal sans `#`), donnée du service. */
  languageColor: string | null;
  stars: number;
  openIssues: number;
  openPullRequests: number;
  /** Secondes Unix. */
  pushedAt: number | null;
  updatedAt: number | null;
}

export interface RepositoryOverviewList {
  items: RepositoryOverview[];
  total: number;
  truncated: boolean;
}

/** État à lister : PR et issues. */
export type PrFilter = 'open' | 'closed' | 'all';

export interface IssueUser {
  login: string;
  avatarUrl: string | null;
}

export interface IssueLabel {
  name: string;
  /** Couleur de GitHub en hexadécimal sans `#` : une donnée, pas une couleur du thème. */
  color: string;
  description: string | null;
}

export type IssueState = 'open' | 'closed';
export type IssueStateReason = 'completed' | 'not-planned' | 'reopened' | 'duplicate';

export interface Issue {
  id: string;
  number: number;
  title: string;
  state: IssueState;
  stateReason: IssueStateReason | null;
  author: IssueUser | null;
  labels: IssueLabel[];
  assignees: IssueUser[];
  comments: number;
  milestone: string | null;
  url: string;
  createdAt: UnixTime;
  updatedAt: UnixTime;
  closedAt: UnixTime | null;
}

export interface IssueComment {
  id: string;
  author: IssueUser | null;
  body: string;
  url: string;
  createdAt: UnixTime;
}

export interface LinkedPullRequest {
  number: number;
  title: string;
  url: string;
  state: 'open' | 'merged' | 'closed';
}

export interface IssueProjectItem {
  itemId: string;
  projectId: string;
  projectNumber: number;
  projectTitle: string;
  projectUrl: string;
  status: string | null;
}

export interface IssueDetail {
  issue: Issue;
  body: string;
  comments: IssueComment[];
  linkedPullRequests: LinkedPullRequest[];
  projects: IssueProjectItem[];
  /** Projets illisibles (portée `read:project` absente…) : le reste est là. */
  projectsError: ConnectorError | null;
}

export interface IssueQuery {
  state?: PrFilter;
  labels?: string[];
  assignedToMe?: boolean;
  createdByMe?: boolean;
  /** Personne assignée (identifiant GitHub). */
  assignee?: string | null;
  /** Jalon (titre). */
  milestone?: string | null;
  search?: string;
  /** Résultats voulus : 50 par défaut, 1 000 au plus (`MAX_SEARCH`), par pages de 100. */
  limit?: number;
}

export interface IssueList {
  items: Issue[];
  total: number;
  viewer: string | null;
}

export interface IssueMeta {
  labels: IssueLabel[];
  assignees: IssueUser[];
  viewer: string | null;
}

export interface NewIssue {
  title: string;
  body?: string;
  labels?: string[];
  assignees?: string[];
}

export interface IssueUpdate {
  title?: string;
  body?: string;
  state?: IssueState;
  stateReason?: IssueStateReason;
  labels?: string[];
  assignees?: string[];
}

export interface IssueTitle {
  number: number;
  title: string;
  state: 'open' | 'closed' | 'merged';
  pullRequest: boolean;
  url: string;
}

export type ReviewState =
  'approved' | 'changes-requested' | 'review-required' | 'commented' | 'none';
export type CheckState = 'success' | 'failure' | 'pending' | 'neutral' | 'none';

export interface CheckRun {
  name: string;
  state: CheckState;
  url: string | null;
}

export interface Reviewer {
  name: string;
  avatarUrl: string | null;
  state: ReviewState;
}

export interface PullRequest {
  id: string;
  number: number;
  title: string;
  author: string;
  authorAvatar: string | null;
  sourceBranch: string;
  targetBranch: string;
  url: string;
  draft: boolean;
  state: 'open' | 'merged' | 'closed';
  review: ReviewState;
  reviewers: Reviewer[];
  checks: CheckState;
  /** Détail des vérifications (action `pull_requests` seulement). */
  checkRuns: CheckRun[];
  comments: number;
  additions: number | null;
  deletions: number | null;
  createdAt: UnixTime;
  updatedAt: UnixTime;
  /** Étiquettes (couleur de GitHub, donnée du service) ; absentes des réponses d'avant. */
  labels?: IssueLabel[];
  /** En conflit avec la branche cible ; `null` : pas encore calculé par GitHub. */
  conflicts?: boolean | null;
}

/** PR avec son dépôt (`propriétaire/nom`). */
export type RepoPullRequest = PullRequest & { repo: string };

export interface RepoFailure {
  repo: string;
  error: ConnectorError;
}

export interface RepoPullRequests {
  items: RepoPullRequest[];
  failed: RepoFailure[];
}

export interface MyPullRequests {
  authored: RepoPullRequest[];
  reviewRequested: RepoPullRequest[];
}

/** Listes de PR ouvertes (`pull_request_lists`) : une recherche par liste, en une requête. */
export interface PullRequestLists {
  authored: RepoPullRequest[];
  reviewRequested: RepoPullRequest[];
  assigned: RepoPullRequest[];
  /** PR des dépôts des propriétaires suivis (`owners`) ; vide sans propriétaire. */
  watched: RepoPullRequest[];
  /** Nombre total de chaque liste chez GitHub (au-delà des 50 lues). */
  totals: { authored: number; reviewRequested: number; assigned: number; watched: number };
}

/** Activité d'une semaine (début de semaine, dimanche 00:00 UTC, en secondes Unix). */
export interface WeekActivity {
  week: number;
  commits: number;
  additions: number;
  deletions: number;
}

/** Compteurs de la période (recherche GitHub, `issueCount` seul). */
export interface ContributionCounts {
  pullsOpened: number;
  pullsMerged: number;
  /** PR d'autres personnes relues (mises à jour pendant la période). */
  pullsReviewed: number;
  issuesOpened: number;
  issuesClosed: number;
}

export interface ContributorSummary {
  login: string;
  avatarUrl: string | null;
  commits: number;
}

/** Statistiques d'une personne sur un dépôt (`contributor_stats`). */
export interface ContributorStats {
  repo: string;
  login: string;
  weeksCount: number;
  /** Semaines de la période, de la plus ancienne à la plus récente (vide si `computing`). */
  weeks: WeekActivity[];
  commits: number;
  additions: number;
  deletions: number;
  counts: ContributionCounts;
  /** Personnes actives pendant la période, les plus actives d'abord (30 au plus). */
  contributors: ContributorSummary[];
  /** GitHub calcule encore les statistiques (réponse 202) : refaire l'essai plus tard. */
  computing: boolean;
}

export interface CommitPullRequest {
  number: number;
  title: string;
  url: string;
  state: 'open' | 'merged' | 'closed';
}

export type DiffSide = 'left' | 'right';
export type FileViewed = 'viewed' | 'unviewed' | 'dismissed';

export interface PrFile {
  path: string;
  previousPath: string | null;
  status: 'added' | 'modified' | 'removed' | 'renamed' | (string & {});
  additions: number;
  deletions: number;
  patch: string | null;
  viewed: FileViewed | null;
}

export interface PrComment {
  id: string;
  author: string;
  authorAvatar: string | null;
  body: string;
  createdAt: UnixTime;
  url: string | null;
}

export interface PrThread {
  id: string;
  path: string;
  line: number | null;
  startLine: number | null;
  originalLine: number | null;
  side: DiffSide;
  outdated: boolean;
  resolved: boolean;
  canResolve: boolean;
  canReply: boolean;
  comments: PrComment[];
}

export interface PrEvent {
  id: string;
  kind: 'comment' | 'review';
  author: string;
  authorAvatar: string | null;
  body: string;
  state: ReviewState | null;
  createdAt: UnixTime;
  url: string | null;
}

export interface ReviewFeatures {
  lineComments: boolean;
  approve: boolean;
  requestChanges: boolean;
  resolveThreads: boolean;
  viewedSync: boolean;
}

export interface PrDetail {
  id: string;
  number: number;
  title: string;
  body: string;
  url: string;
  author: string;
  authorAvatar: string | null;
  state: 'open' | 'merged' | 'closed';
  draft: boolean;
  sourceBranch: string;
  targetBranch: string;
  headSha: string;
  baseSha: string;
  viewer: string;
  viewerIsAuthor: boolean;
  review: ReviewState;
  reviewers: Reviewer[];
  files: PrFile[];
  truncated: boolean;
  events: PrEvent[];
  threads: PrThread[];
  features: ReviewFeatures;
}

export interface NewReviewComment {
  path: string;
  line: number;
  startLine?: number | null;
  side?: DiffSide;
  body: string;
}

export interface ReviewSubmission {
  event: 'comment' | 'approve' | 'request-changes';
  body?: string;
  /** `headSha` du détail : refusé par GitHub s'il a changé entre-temps. */
  commitId: string;
  comments?: NewReviewComment[];
}

export interface RunFilter {
  /** Identifiant numérique ou nom de fichier (`ci.yml`). */
  workflow?: string;
  branch?: string;
  event?: string;
  status?: string;
  actor?: string;
  headSha?: string;
  limit?: number;
}

export interface WorkflowRun {
  id: number;
  name: string;
  displayTitle: string;
  workflowId: number;
  runNumber: number;
  runAttempt: number;
  status:
    'queued' | 'in_progress' | 'completed' | 'waiting' | 'requested' | 'pending' | (string & {});
  /** `null` tant que l'exécution n'est pas terminée. */
  conclusion: string | null;
  event: string;
  branch: string | null;
  headSha: string;
  actor: string | null;
  url: string;
  createdAt: UnixTime;
  updatedAt: UnixTime;
  startedAt: UnixTime | null;
}

export interface RunList {
  items: WorkflowRun[];
  total: number;
  truncated: boolean;
}

export interface JobStep {
  number: number;
  name: string;
  status: string;
  conclusion: string | null;
  startedAt: UnixTime | null;
  completedAt: UnixTime | null;
}

export interface WorkflowJob {
  id: number;
  runId: number;
  name: string;
  status: string;
  conclusion: string | null;
  startedAt: UnixTime | null;
  completedAt: UnixTime | null;
  url: string;
  runnerName: string | null;
  labels: string[];
  steps: JobStep[];
}

/** Artefact d'une exécution (archive zip chez GitHub). */
export interface Artifact {
  id: number;
  name: string;
  /** Taille de l'archive, en octets. */
  size: number;
  /** Expiré (90 jours par défaut) : il ne se télécharge plus. */
  expired: boolean;
  createdAt: UnixTime | null;
  expiresAt: UnixTime | null;
  /** Exécution qui l'a produit, sa branche et son commit. */
  runId: number | null;
  branch: string | null;
  headSha: string | null;
}

export interface ArtifactList {
  items: Artifact[];
  truncated: boolean;
}

/** Journal texte d'un job : horodatage en tête de ligne, séquences ANSI gardées. */
export interface JobLog {
  jobId: number;
  text: string;
  /** Début coupé (journal de plus de 32 Mo). */
  truncated: boolean;
}

export interface ProjectSummary {
  id: string;
  number: number;
  title: string;
  url: string;
  owner: string;
  description: string | null;
  closed: boolean;
  linked: boolean;
  items: number;
}

export interface ProjectOption {
  id: string;
  name: string;
  /** Couleur nommée de GitHub (`gray`, `blue`…), à traduire en variable du thème. */
  color: string | null;
  description: string | null;
}

export interface ProjectField {
  id: string;
  name: string;
  kind: 'single-select' | 'iteration' | 'other';
  options: ProjectOption[];
}

export interface ProjectItem {
  id: string;
  kind: 'issue' | 'pull-request' | 'draft-issue' | 'redacted';
  contentId: string | null;
  number: number | null;
  title: string;
  url: string | null;
  state: 'open' | 'closed' | 'merged' | 'draft' | null;
  repository: string | null;
  labels: IssueLabel[];
  assignees: IssueUser[];
  /** Option du champ des colonnes. */
  status: string | null;
  iteration: string | null;
  /** Champ à choix unique ou itération → option ou itération de l'élément. */
  values: Record<string, string>;
}

/** Vue enregistrée d'un projet (onglet du projet sur GitHub). */
export interface ProjectView {
  id: string;
  number: number;
  name: string;
  layout: 'board' | 'table' | 'roadmap';
  /** Champ des colonnes d'un tableau. */
  columnField: string | null;
  /** Champ de regroupement des lignes. */
  groupField: string | null;
  /** Filtre saisi sur GitHub, tel quel. */
  filter: string | null;
}

export interface ProjectBoard {
  project: ProjectSummary;
  statusField: ProjectField | null;
  fields: ProjectField[];
  items: ProjectItem[];
  /** Vues enregistrées, dans l'ordre du projet. */
  views: ProjectView[];
  truncated: boolean;
}

export interface ProjectItemMove {
  projectId: string;
  itemId: string;
  fieldId: string;
  /** Option d'un champ à choix unique ; ni option ni itération : retirer la valeur. */
  optionId?: string | null;
  /** Itération d'un champ « Itération ». */
  iterationId?: string | null;
}

/** Référence GitHub, comme `bestiaire_connectors::github::GitHubRef`. */
export type GitHubRef =
  /** Issue ou PR (`#42` ne dit pas laquelle). `repo` absent : le dépôt courant. */
  | { kind: 'issue'; repo: RepoRef | null; number: number }
  | { kind: 'pullRequest'; repo: RepoRef | null; number: number }
  | { kind: 'commit'; repo: RepoRef | null; sha: string }
  | { kind: 'run'; repo: RepoRef | null; runId: number; jobId: number | null };

/** Résultat de l'action `resolve` : titre pour une issue ou une PR, `null` sinon. */
export interface ResolvedReference {
  reference: GitHubRef;
  title: IssueTitle | null;
}

/* --- GitHub Advanced Security (alertes, SARIF) ------------------------------------------- */

/** Type d'alerte, comme `github::AlertKind`. */
export type AlertKind = 'code-scanning' | 'secret-scanning' | 'dependabot';

/** Sévérité normalisée, de la moins grave à la plus grave. */
export type AlertSeverity = 'note' | 'low' | 'medium' | 'high' | 'critical';

/** Résumé d'une alerte, quel que soit son type (action `security_alerts`). */
export interface SecurityAlert {
  kind: AlertKind;
  number: number;
  severity: AlertSeverity;
  /** Règle, type de secret, ou paquet et avis (`lodash (GHSA-…)`). */
  title: string;
  /** `chemin:ligne` (code scanning), manifeste (Dependabot) ; vide pour un secret. */
  location: string;
  state: string;
  url: string;
}

export interface SecurityAlertList {
  items: SecurityAlert[];
  truncated: boolean;
}

/** Filtre d'une liste d'alertes (entrée des actions `security_alerts`, `code_scanning_alerts`). */
export interface AlertQuery {
  state?: string | null;
  /** Code scanning : `refs/heads/main`, `refs/pull/42/merge`. */
  ref?: string | null;
  toolName?: string | null;
  severity?: string | null;
  /** Pages de 100 lues au plus (50 par défaut). */
  maxPages?: number | null;
}

export interface AlertRule {
  id: string;
  name: string | null;
  description: string | null;
  fullDescription: string | null;
  /** `none`, `note`, `warning`, `error`. */
  severity: string | null;
  /** `low`, `medium`, `high`, `critical`. */
  securitySeverityLevel: string | null;
  tags: string[];
  /** Aide en Markdown (détail d'une alerte seulement). */
  help: string | null;
  helpUri: string | null;
}

export interface AlertTool {
  name: string;
  version: string | null;
  guid: string | null;
}

export interface AlertLocation {
  path: string;
  startLine: number | null;
  endLine: number | null;
  startColumn: number | null;
  endColumn: number | null;
}

export interface AlertInstance {
  ref: string;
  analysisKey: string | null;
  category: string | null;
  environment: string | null;
  state: string | null;
  commitSha: string | null;
  message: string | null;
  location: AlertLocation | null;
  classifications: string[];
  htmlUrl: string | null;
}

export interface CodeScanningAlert {
  number: number;
  state: 'open' | 'dismissed' | 'fixed' | (string & {});
  severity: AlertSeverity;
  rule: AlertRule;
  tool: AlertTool;
  mostRecentInstance: AlertInstance | null;
  url: string;
  createdAt: UnixTime;
  updatedAt: UnixTime | null;
  fixedAt: UnixTime | null;
  dismissedAt: UnixTime | null;
  dismissedBy: string | null;
  /** `false positive`, `won't fix`, `used in tests`. */
  dismissedReason: string | null;
  dismissedComment: string | null;
}

export interface CodeScanningAlertList {
  items: CodeScanningAlert[];
  truncated: boolean;
}

export type DismissReason = 'false-positive' | 'wont-fix' | 'used-in-tests';

/** Entrée de l'action `update_code_scanning_alert`. */
export interface AlertUpdate {
  state: 'open' | 'dismissed';
  /** Obligatoire pour `dismissed`. */
  dismissedReason?: DismissReason | null;
  dismissedComment?: string | null;
}

/** Réponse de l'action `upload_sarif`. */
export interface SarifReceipt {
  id: string;
  url: string | null;
}

/** Réponse de l'action `sarif_status`. */
export interface SarifStatus {
  processingStatus: 'pending' | 'complete' | 'failed' | (string & {});
  analysesUrl: string | null;
  errors: string[];
}

/** Vulnérabilité connue d'une version de dépendance (avis de sécurité de GitHub). */
export interface DependencyVulnerability {
  severity: AlertSeverity;
  /** `GHSA-…`. */
  ghsaId: string;
  summary: string;
  url: string;
}

/** Dépendance ajoutée ou retirée entre deux références (dependency review). */
export interface DependencyChange {
  changeType: 'added' | 'removed' | (string & {});
  /** Manifeste ou fichier de verrouillage (`package-lock.json`). */
  manifest: string;
  /** `npm`, `nuget`, `cargo`, `actions`… */
  ecosystem: string;
  name: string;
  version: string;
  packageUrl: string | null;
  license: string | null;
  sourceRepositoryUrl: string | null;
  /** `runtime`, `development`, `unknown`. */
  scope: string | null;
  vulnerabilities: DependencyVulnerability[];
}

/** Comparaison des dépendances de deux références (`main...ma-branche`). */
export interface DependencyReview {
  changes: DependencyChange[];
  /** Snapshots manquants d'un côté : comparaison incomplète (à relire plus tard). */
  snapshotWarnings: string | null;
}

/* État des hébergeurs (`bestiaire_connectors::status`) : pages de statut publiques. */

/** Page de statut connue. */
export type StatusSource = 'github' | 'bitbucket' | 'azure-devops' | 'gitlab';

/** Santé d'un hébergeur, d'un service ou d'un incident, de la meilleure à la pire. */
export type HostHealth =
  'operational' | 'maintenance' | 'degraded' | 'partial-outage' | 'major-outage';

/** Un service de l'hébergeur (Git Operations, API, Actions, Pipelines…). */
export interface ServiceStatus {
  name: string;
  health: HostHealth;
  /** Régions touchées (Azure DevOps : `EU`, `US`…), sinon vide. */
  regions: string[];
}

/** Incident ou maintenance en cours, textes tels que publiés (en anglais). */
export interface StatusIncident {
  name: string;
  impact: HostHealth;
  /** Étape publiée (`investigating`, `identified`, `monitoring`, `in_progress`…). */
  stage: string;
  update: string | null;
  updatedAt: UnixTime | null;
  url: string | null;
}

/** État d'un hébergeur. */
export interface HostStatus {
  source: StatusSource;
  /** La pire santé : indicateur global, services et incidents. */
  health: HostHealth;
  /** Résumé publié (« Partial System Outage »…). */
  summary: string | null;
  services: ServiceStatus[];
  incidents: StatusIncident[];
  pageUrl: string;
  updatedAt: UnixTime | null;
}
