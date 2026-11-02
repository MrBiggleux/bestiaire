// Connecteurs de la suite Bestiaire côté interface (docs/KIT.md) : types du contrat du crate
// `bestiaire-connectors`, reconnaissance des clés et adresses Jira / Confluence, liens vers
// les tickets dans les textes (règles de Gitsune). Fonctions pures, sans React ni texte.

export {
  atlassianDate,
  looksLocal,
  normalizeBaseUrl,
  suggestDeployment,
  urlBelongsTo,
} from './atlassian';
export {
  confluencePageFromUrl,
  isConfluencePageUrl,
  isConfluenceShortLink,
  parseConfluenceId,
  type ConfluencePageRef,
} from './confluence';
export { compactIssue, findJiraKeys, jiraKeyFromUrl, MY_ISSUES_JQL, parseJiraKey } from './jira';
export {
  compileTracker,
  hasTrackerMatch,
  hostedRules,
  linkify,
  trackerMatches,
  trackerRules,
  TRACKER_PRESETS,
  type HostedRepoRef,
  type IssueTracker,
  type LinkRule,
  type RuleMatch,
  type Segment,
} from './links';
export {
  CONNECTOR_ERROR_CODES,
  type ActionSpec,
  type AtlassianAuth,
  type ConfluenceConfig,
  type ConfluencePage,
  type ConfluencePageList,
  type ConfluenceSite,
  type ConnectorError,
  type ConnectorErrorCode,
  type ConnectorInfo,
  type ConnectorManifest,
  type Deployment,
  type JiraBoard,
  type JiraBoardInfo,
  type JiraConfig,
  type JiraFilter,
  type JiraIssue,
  type JiraIssueList,
  type JiraSite,
  type JiraTestResult,
  type Permission,
  type StatusCategory,
  type WebhookResult,
} from './types';
