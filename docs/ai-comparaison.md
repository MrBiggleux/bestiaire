# AI layer: comparison of the four copies

Groundwork for `bestiaire-ai` and `@bestiaire/ai` (issue #10). Copies read on 3 November 2026:

| Application | Commit    | Files                                                                                             |
| ----------- | --------- | ------------------------------------------------------------------------------------------------- |
| Gitsune     | `d1e8270` | `src-tauri/src/ai.rs` (1,876 lines), `copilot.rs`, `commands.rs` (`ai_*`), `src/lib/assist.ts`    |
| Loginu      | `6e6cf01` | `src-tauri/src/ai.rs`, `copilot.rs`, `assist.rs`, `keystore.rs`, `src/lib/redact.ts`, `assist.ts` |
| Makeneko    | `2d13ff7` | `src-tauri/src/ai.rs`, `copilot.rs`, `assist.rs`, `makeneko-core` (`keystore`, `secrets.rs`)      |
| Inkoi       | `a7a2fc0` | `crates/bestiaire-ai` (`lib.rs`, `copilot.rs`, `error.rs`), `src/lib/ai/`                         |

All four start from the same code (Gitsune 0.5.0, `ae2c599`): six providers, one instruction and one
message, streamed text, Copilot through its CLI. None handles conversations or tool calls. Inkoi made
it a crate without Tauri (transport only, same error codes as Gitsune).

## Transport (`ai.rs`)

| Point                            | Gitsune / Inkoi                            | Loginu / Makeneko                              | Kept in the kit                                                              |
| -------------------------------- | ------------------------------------------ | ---------------------------------------------- | ---------------------------------------------------------------------------- |
| Error codes                      | `providerApi`, `network`, `timeout`        | `aiProvider`; Loginu: `aiTimeout`, `aiNetwork` | `aiProvider` (specific to AI), `network` / `timeout` like the kit            |
| `check_key` for Copilot or local | the key would go to Anthropic (dead code)  | refused before sending                         | refused (`invalidInput`), Loginu / Makeneko                                  |
| Context budget                   | `patch_budget` / `input_budget`            | `budget`, public constants                     | `Provider::input_budget`, `LOCAL_BUDGET`, `DEFAULT_BUDGET`                   |
| TLS                              | aws-lc (reqwest's default)                 | `install_tls`: `ring`                          | that of `bestiaire-net` (rustls, aws-lc), nothing left to install            |
| Client                           | `reqwest::Client` made by the application  | same                                           | three `bestiaire-net` clients (`cloud`, `custom`, `local`)                   |
| Response timeout                 | 300 s in total (a long response is cut)    | same                                           | bounded wait for the response then between two chunks, no total              |
| Cancellation                     | flag read at each received chunk           | same                                           | `Cancel` also wakes the wait (model loading, retry)                          |
| 429 / 503 / 529                  | immediate `aiBusy` error                   | same                                           | retries before the stream (`Retry-After`), except on an exhausted quota      |
| Stream cut before the end        | partial response taken as complete         | same                                           | `network` ("flux interrompu", stream interrupted) for Claude, OpenAI, Gemini |
| Last event without an empty line | lost                                       | lost                                           | read (`SseDecoder::finish`); `\r\r` recognised                               |
| Request too long, unknown model  | recognised for the local model only        | same                                           | also for Claude, OpenAI, Gemini (400 / 404 and their messages)               |
| Subject of local errors          | "modèle local" (French text in the engine) | same                                           | host of the address (`localhost:1234`), no text                              |
| End-to-end tests                 | local server (Gitsune, Inkoi)              | + compatible endpoint (Makeneko)               | fake server for all six providers, recorded streams                          |

Request bodies, API versions (`anthropic-version: 2026-10-21`, server-side fallback for the models that
accept it), reading of each API's events, thinking ignored, model list of a local server: identical in
the four copies, taken as they are.

## GitHub Copilot (`copilot.rs`)

| Point                                    | Gitsune / Inkoi                        | Loginu                     | Makeneko                          | Kit           |
| ---------------------------------------- | -------------------------------------- | -------------------------- | --------------------------------- | ------------- |
| The CLI's working folder                 | `tempfile`, one per request, deleted   | shared fixed folder        | shared fixed folder               | Gitsune       |
| Sign-in timeout                          | 300 s                                  | 300 s                      | 900 s (validity of GitHub's code) | Makeneko      |
| CLI older than `--device-code` (1.0.77)  | failure                                | failure                    | started again without the option  | Makeneko      |
| `login` output cut inside an accent      | character replaced                     | same                       | `take_text` (UTF-8 kept)          | Makeneko      |
| `device_code`                            | private                                | private                    | public                            | public        |
| Error codes                              | `commandFailed`, `io`, `task`          | everything as `aiProvider` | `processFailed`, `io`, `internal` | Makeneko      |
| CLI stopped while a child keeps the pipe | the request waits for the child to end | same                       | same                              | fixed (below) |

Differences specific to the kit: the output is read in a thread, the request ends as soon as the CLI
stops (npm's `.cmd` launcher on Windows, which starts `node`: tree stopped by `taskkill /T`); chosen
program (`Cli::at`, setting or tests); the whole conversation is sent (previous turns between tags);
tools are refused (the CLI runs without tools).

No copy exchanges a GitHub token for a Copilot token itself: the CLI does it, and the application never
sees any token. The kit keeps this choice (sign-in with the CLI's code, `login`, `status`); a token
exchange by the application would go through an internal GitHub API, without an agreement for a
third-party application.

## Commands (`assist.rs`, `commands.rs`)

- Workstation rule (`LOGINU_AI`, `MAKENEKO_AI`: `off`, `local`): Loginu and Makeneko only. Loginu also
  refuses the model list of a compatible endpoint in `local` mode, Makeneko doesn't (its key then left
  the machine): `Ai::models` applies the rule. Subject of the error: `LOGINU_AI` (Loginu),
  `(MAKENEKO_AI)` (Makeneko); kit: the name alone.
- Dispatching between providers (`ai_stream`): same code in the three applications; kit:
  `AiClient::stream`, and `Ai` for the rule, the keyring's key and the request's identifier.
- Copilot sign-in code: event (Gitsune, Loginu, Inkoi) or Tauri `Channel` (Makeneko); the kit gives the
  code through a function, the application chooses.

## Keys (`keystore.rs`)

Gitsune and Inkoi: `SecretStore` (Inkoi: `bestiaire-secrets`); Loginu: `keyring` directly, service
`loginu`, code `aiKeystore`; Makeneko: `makeneko_core::keystore`. Same names (`ai:anthropic`,
`ai:openai`, `ai:gemini`, `ai:compatible`). Kit: `bestiaire-secrets`, same names (keys already saved are
still read), `aiKeystore`.

## Masking

- Loginu `src/lib/redact.ts`: secrets recognised by their shape, in the interface. Taken over in Rust
  (`redact`) and in TypeScript (`@bestiaire/ai`), shared cases (`redact.cases.json`).
- Makeneko `secrets.rs` / `macros.ts` (`mask`): known values (secret macros, at least 3 characters,
  longest first), `url_credentials`. Taken over: `Redactor`, `maskValues`, `createRedactor`,
  `urlCredentials`.
- Gitsune and Inkoi: nothing (only what the user chooses is sent).

## Interface (TypeScript)

- `src/lib/assist.ts`: same catalogue in Gitsune, Loginu and Makeneko (models, prices, local servers,
  sample addresses, `withoutThinking`, `withoutFence`), Inkoi's `providers.ts` copies it with hard-coded
  French names. Differences: Loginu's provider order (Copilot second), Loginu's `promptLanguage` without
  Serbian (reply in English for an interface in Serbian). Kit: a single catalogue in Rust, generated copy
  `catalog.json`, prices as numbers formatted by `formatPrice` in the interface's language.
- Specific to each application, left in place: `store/assist.ts` (states and settings), settings and
  panels (`AiSettings`, `AiWritePanel`…), logos (`aiLogos.ts`, identical, but with the application's other
  logos), reading specific to an AI feature (`splitCommitMessage`, `parseAiResolutions`,
  `conditionOf`…).
