// Profils intégrés du moteur (`crates/bestiaire-logparse/src/profiles.rs`), copiés dans
// `builtin.json` : `BESTIAIRE_BLESS=1 cargo test -p bestiaire-logparse` la régénère, un test
// vérifie qu'elle est à jour. Ne jamais recopier un motif ici.

import builtin from './builtin.json';

/** Formats décodés par le moteur (`FormatKind`). */
export type FormatKind =
  | 'regex'
  | 'log4jXml'
  | 'w3c'
  | 'json'
  | 'syslog5424'
  | 'logfmt'
  | 'cri'
  | 'journalExport'
  | 'cpuProfile'
  | 'har';

export interface CustomColumn {
  name: string;
  /** Nom de la colonne source, ou `@raw` pour l'évènement complet. */
  source: string;
  pattern: string;
}

/** Profil intégré : configuration du moteur (`ParserConfig`), identifiant et exemple de ligne. */
export interface BuiltinProfile {
  id: string;
  format: FormatKind;
  pattern: string;
  multiline: boolean;
  customColumns: CustomColumn[];
  defaultLevel: string;
  sample: string;
}

const typed = (profiles: typeof builtin.profiles): BuiltinProfile[] =>
  profiles.map((p) => ({ ...p, format: p.format as FormatKind }));

/** Profils des journaux (formats de Loginu), dans l'ordre de détection. */
export const BUILTIN_PROFILES = typed(builtin.profiles);

/** Profils des sorties d'outils de build : `dotnet-build`, `tsc`, `npm` (et Angular CLI), `gcc`. */
export const BUILD_PROFILES = typed(builtin.buildProfiles);

/** Profil « texte brut » : repli quand aucun format ne convient. */
export const RAW_PROFILE_ID = 'raw';
