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
  /* Sites */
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
  | 'keyringUnavailable'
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
  'keyringUnavailable',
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
  /** Action `changes` seulement : dernière modification faite par l'utilisateur lui-même. */
  byMe?: boolean;
}

export interface ConfluencePageList {
  pages: ConfluencePage[];
  truncated: boolean;
}

/* --- Webhook --------------------------------------------------------------------------- */

/** Résultat de l'action `post` : le statut HTTP rendu par le service, tel quel. */
export interface WebhookResult {
  status: number;
}
