# Couche IA : comparaison des quatre copies

Préalable à `bestiaire-ai` et `@bestiaire/ai` (issue #10). Copies lues le 3 novembre 2026 :

| Application | Commit    | Fichiers                                                                                          |
| ----------- | --------- | ------------------------------------------------------------------------------------------------- |
| Gitsune     | `d1e8270` | `src-tauri/src/ai.rs` (1 876 lignes), `copilot.rs`, `commands.rs` (`ai_*`), `src/lib/assist.ts`   |
| Loginu      | `6e6cf01` | `src-tauri/src/ai.rs`, `copilot.rs`, `assist.rs`, `keystore.rs`, `src/lib/redact.ts`, `assist.ts` |
| Makeneko    | `2d13ff7` | `src-tauri/src/ai.rs`, `copilot.rs`, `assist.rs`, `makeneko-core` (`keystore`, `secrets.rs`)      |
| Inkoi       | `a7a2fc0` | `crates/bestiaire-ai` (`lib.rs`, `copilot.rs`, `error.rs`), `src/lib/ai/`                         |

Les quatre partent du même code (Gitsune 0.5.0, `ae2c599`) : six fournisseurs, une consigne et un
message, texte en flux, Copilot par sa CLI. Aucune ne gère de conversation ni d'appel d'outil.
Inkoi en a fait un crate sans Tauri (transport seulement, mêmes codes d'erreur que Gitsune).

## Transport (`ai.rs`)

| Point                               | Gitsune / Inkoi                                  | Loginu / Makeneko                                | Gardé dans le kit                                                 |
| ----------------------------------- | ------------------------------------------------ | ------------------------------------------------ | ----------------------------------------------------------------- |
| Codes d'erreur                      | `providerApi`, `network`, `timeout`              | `aiProvider` ; Loginu : `aiTimeout`, `aiNetwork` | `aiProvider` (propre à l'IA), `network` / `timeout` comme le kit  |
| `check_key` pour Copilot ou local   | la clé partirait chez Anthropic (code mort)      | refusé avant l'envoi                             | refusé (`invalidInput`), Loginu / Makeneko                        |
| Budget du contexte                  | `patch_budget` / `input_budget`                  | `budget`, constantes publiques                   | `Provider::input_budget`, `LOCAL_BUDGET`, `DEFAULT_BUDGET`        |
| TLS                                 | aws-lc (reqwest par défaut)                      | `install_tls` : `ring`                           | celui de `bestiaire-net` (rustls, aws-lc), plus rien à installer  |
| Client                              | `reqwest::Client` fait par l'application         | idem                                             | trois clients `bestiaire-net` (`cloud`, `custom`, `local`)        |
| Délai d'une réponse                 | 300 s au total (une longue réponse est coupée)   | idem                                             | attente bornée de la réponse puis entre deux morceaux, sans total |
| Annulation                          | drapeau lu à chaque morceau reçu                 | idem                                             | `Cancel` réveille aussi l'attente (modèle qui se charge, reprise) |
| 429 / 503 / 529                     | erreur `aiBusy` immédiate                        | idem                                             | reprises avant le flux (`Retry-After`), sauf quota épuisé         |
| Flux coupé avant la fin             | réponse partielle prise pour complète            | idem                                             | `network` (« flux interrompu ») pour Claude, OpenAI, Gemini       |
| Dernier évènement sans ligne vide   | perdu                                            | perdu                                            | lu (`SseDecoder::finish`) ; `\r\r` reconnu                        |
| Demande trop longue, modèle inconnu | reconnus pour le modèle local seulement          | idem                                             | aussi pour Claude, OpenAI, Gemini (400 / 404 et leurs messages)   |
| Sujet des erreurs du local          | « modèle local » (texte français dans le moteur) | idem                                             | hôte de l'adresse (`localhost:1234`), aucun texte                 |
| Tests de bout en bout               | serveur local (Gitsune, Inkoi)                   | + point d'accès compatible (Makeneko)            | faux serveur pour les six fournisseurs, flux enregistrés          |

Corps des requêtes, versions d'API (`anthropic-version: 2026-10-21`, repli côté serveur des
modèles qui l'acceptent), lecture des évènements de chaque API, réflexion ignorée, liste des
modèles d'un serveur local : identiques dans les quatre copies, repris tels quels.

## GitHub Copilot (`copilot.rs`)

| Point                                     | Gitsune / Inkoi                           | Loginu               | Makeneko                           | Kit                  |
| ----------------------------------------- | ----------------------------------------- | -------------------- | ---------------------------------- | -------------------- |
| Dossier de travail de la CLI              | `tempfile`, propre à la demande, supprimé | dossier fixe partagé | dossier fixe partagé               | Gitsune              |
| Délai de connexion                        | 300 s                                     | 300 s                | 900 s (validité du code de GitHub) | Makeneko             |
| CLI antérieure à `--device-code` (1.0.77) | échec                                     | échec                | relancée sans l'option             | Makeneko             |
| Sortie de `login` coupée dans un accent   | caractère remplacé                        | idem                 | `take_text` (UTF-8 gardé)          | Makeneko             |
| `device_code`                             | privé                                     | privé                | public                             | public               |
| Codes d'erreur                            | `commandFailed`, `io`, `task`             | tout en `aiProvider` | `processFailed`, `io`, `internal`  | Makeneko             |
| CLI arrêtée dont un enfant garde le tube  | la demande attend la fin de l'enfant      | idem                 | idem                               | corrigé (ci-dessous) |

Écarts propres au kit : lecture de la sortie dans un fil, la demande se termine dès l'arrêt de la
CLI (lanceur `.cmd` de npm sous Windows, qui lance `node` : arbre arrêté par `taskkill /T`) ;
programme choisi (`Cli::at`, réglage ou tests) ; conversation envoyée entière (tours précédents
entre balises) ; les outils sont refusés (la CLI tourne sans outils).

Aucune copie n'échange elle-même de jeton GitHub contre un jeton Copilot : la CLI le fait, et
l'application ne voit jamais aucun jeton. Le kit garde ce choix (connexion par code de la CLI,
`login`, `status`) ; l'échange d'un jeton par l'application passerait par une API interne de
GitHub, sans accord pour une application tierce.

## Commandes (`assist.rs`, `commands.rs`)

- Règle du poste (`LOGINU_AI`, `MAKENEKO_AI` : `off`, `local`) : Loginu et Makeneko seulement.
  Loginu refuse aussi la liste des modèles d'un point d'accès compatible en mode `local`,
  Makeneko non (sa clé partait alors hors de la machine) : `Ai::models` applique la règle.
  Sujet de l'erreur : `LOGINU_AI` (Loginu), `(MAKENEKO_AI)` (Makeneko) ; kit : le nom seul.
- Aiguillage entre fournisseurs (`ai_stream`) : même code dans les trois applications ; kit :
  `AiClient::stream`, et `Ai` pour la règle, la clé du trousseau et l'identifiant de la demande.
- Code de connexion de Copilot : évènement (Gitsune, Loginu, Inkoi) ou `Channel` Tauri
  (Makeneko) ; le kit rend le code par une fonction, l'application choisit.

## Clés (`keystore.rs`)

Gitsune et Inkoi : `SecretStore` (Inkoi : `bestiaire-secrets`) ; Loginu : `keyring` direct,
service `loginu`, code `aiKeystore` ; Makeneko : `makeneko_core::keystore`. Mêmes noms
(`ai:anthropic`, `ai:openai`, `ai:gemini`, `ai:compatible`). Kit : `bestiaire-secrets`, mêmes
noms (les clés déjà enregistrées restent lues), `aiKeystore`.

## Masquage

- Loginu `src/lib/redact.ts` : secrets reconnus à leur forme, dans l'interface. Repris en Rust
  (`redact`) et en TypeScript (`@bestiaire/ai`), cas communs (`redact.cases.json`).
- Makeneko `secrets.rs` / `macros.ts` (`mask`) : valeurs connues (macros secrètes, 3 caractères
  au moins, les plus longues d'abord), `url_credentials`. Repris : `Redactor`, `maskValues`,
  `createRedactor`, `urlCredentials`.
- Gitsune et Inkoi : rien (seul ce que l'utilisateur choisit est envoyé).

## Interface (TypeScript)

- `src/lib/assist.ts` : même catalogue dans Gitsune, Loginu et Makeneko (modèles, prix, serveurs
  locaux, exemples d'adresses, `withoutThinking`, `withoutFence`), Inkoi `providers.ts` le
  recopie avec des noms en français écrits en dur. Écarts : ordre des fournisseurs de Loginu
  (Copilot en deuxième), `promptLanguage` de Loginu sans le serbe (réponse en anglais pour une
  interface en serbe). Kit : catalogue unique en Rust, copie générée `catalog.json`, prix en
  nombres mis en forme par `formatPrice` dans la langue de l'interface.
- Propre à chaque application, laissé en place : `store/assist.ts` (états et réglages),
  réglages et panneaux (`AiSettings`, `AiWritePanel`…), logos (`aiLogos.ts`, identiques, mais
  avec les autres logos de l'application), lecture propre à une aide (`splitCommitMessage`,
  `parseAiResolutions`, `conditionOf`…).
