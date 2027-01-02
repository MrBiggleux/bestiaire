# Kit: the suite's shared code

Besides the website, this repository holds the code common to the suite's applications (Gitsune,
Inkoi, Loginu, Baku…), instead of copies marked "taken from …: fix together". Decision: Baku's
ADR 0004 (`MrBiggleux/baku`, `docs/adr/0004-shared-packages-in-bestiaire.md`); inventory and
migration order: `docs/shared-packages.md` in the same repository.

## Layout

```text
Cargo.toml            Cargo workspace (members: crates/*), release profile
Cargo.lock            versions checked by the kit's CI
rust-toolchain.toml   stable toolchain + rustfmt + clippy (like Gitsune)
rustfmt.toml          max_width = 120 (like Inkoi)
crates/
  bestiaire-secrets/  secrets in the system keyring, memory cache, test stores
  bestiaire-net/      HTTP client: rustls, user agent, timeouts, SSRF, retries, coded errors
  bestiaire-logparse/ log parsing engine: formats, byte decoder, profiles, ANSI
  bestiaire-logingest/ log reception: followed files and streams, folders, in-memory streams,
                      HTTP (Seq), log4j UDP, syslog and OTLP listeners
  bestiaire-connectors/ connectors: manifest, registry, Jira, Confluence, GitHub, webhooks
  bestiaire-analysis/ code analysis: SARIF, CodeQL CLI, SonarQube scanners and Web API
  bestiaire-coverage/ code coverage: Cobertura, OpenCover, LCOV, Istanbul, merge, diff
  bestiaire-ai/       AI layer: providers and models, SSE streams, tools, Copilot CLI, masking
  bestiaire-agents/   local coding agents: Copilot CLI (ACP), Claude Code (JSON stream),
                      common events, permissions
  bestiaire-slint/    Slint kit: components, theme, icons (.slint) and chart paths
  bestiaire-terminal/ terminals: pseudo-terminal (ConPTY, pty), sessions, resizing,
                      answering a prompt, system shells
packages/
  tsconfig.json       type checking of the packages (npm run kit:typecheck)
  vitest.config.ts    tests of the packages (npm run kit:test)
  log-render/         @bestiaire/log-render: syntax, ANSI colours, levels, <LogLines>
  connectors/         @bestiaire/connectors: contract types, keys and addresses, GitHub
                      references, links
  analysis/           @bestiaire/analysis: bestiaire-analysis types, severities, CodeQL
                      suites, grouping of findings
  coverage/           @bestiaire/coverage: bestiaire-coverage types, line status,
                      totals, merge, sorting
  ai/                 @bestiaire/ai: bestiaire-ai types, model catalogue, masking,
                      reading replies, conversation; bestiaire-agents types and an agent's
                      thread (`threadItems`)
  ef/                 @bestiaire/ef: neutral schema model, EF 6 EDMX, EF Core code
  diagram/            @bestiaire/diagram: entity-relationship diagrams (layout,
                      alignment, SVG, differences, tables of an EDMX, undo / redo)
  terminal/           @bestiaire/terminal: xterm.js emulator outside React, theme
                      colours, copy and paste, <TerminalHost>
  seasons/            @bestiaire/seasons: seasons and holidays (Christmas, New Year, Easter,
                      astronomical seasons), animated sky, logo accessories, surprises
dotnet/
  Bestiaire.Diagnostics.sln
  src/Bestiaire.Diagnostics/  .NET 8: EventPipe sessions, CPU profiling, counters, processes,
                      .gcdump (from loginu-dotnet; dotnet-gcdump code in GcDump/ThirdParty)
  tests/              xUnit tests (the test process profiles itself)
tools/
  edmx-check/         .NET 8: EDMX files from @bestiaire/ef validated by Entity Framework 6
  efcore-check/       .NET 8: code from @bestiaire/ef compiled and run by EF Core 8
```

The website stays at the root and depends on neither `crates/` nor `packages/`: its build
(`tsc -b`, Vite) and its tests (`npm test`) don't read them. ESLint and Prettier run on the
whole repository, packages included (same rules).

## Rust crates

2024 edition, `rust-version` 1.96 (what the dependencies require), common version (`[workspace.package]`). No
Tauri, no translated text: errors carry a code that each application's interface translates.

- **`bestiaire-secrets`** (from Inkoi `d5ddf2a`): `SecretStore`, `KeyringStore` (the system
  keyring under a service name, with a cache), `MemoryStore` and `UnavailableStore` for tests.
  Linux: persistent Secret Service (`linux-native-sync-persistent` + `crypto-rust`, like
  Gitsune); building requires `libdbus-1-dev`.
- **`bestiaire-net`**: `ClientConfig::new(AppIdentity::new("Gitsune", version))` →
  `HttpClient`. reqwest 0.13 with rustls; user agent `Name/version`; 30 s per request, 10 s to
  connect; public internet only by default (literal IP addresses, DNS resolution and redirects
  checked, from Inkoi `notylus-net`), lifted explicitly by `allow_local_network()` for a server
  declared by the user (Jira or Confluence Data Center, GitHub Enterprise Server…); `send`
  retries idempotent requests (3 attempts, exponential backoff, `Retry-After` honoured on
  429 / 503 up to 20 s), `send_retrying` for a `POST` without side effects (GraphQL read),
  `send_unchecked` to read an error response yourself (same retries; body of a Jira 400, status
  of a webhook), `send_unchecked_retrying` for both at once (GitHub GraphQL read, scope and SSO
  headers read by the caller). Errors `{ code, subject?, detail? }`: `invalidUrl`, `blocked`,
  `timeout`, `network`, `tokenRejected`, `forbidden`, `notFound`, `rateLimited`, `api`
  (modelled on Gitsune, `check_status` / `net_error`).

  **Refused address (`blocked`).** The refusal says what was obtained, without weakening the
  protection: subject = the refused host (the requested name, or a literal IP address; a
  connector may replace it with the site's name), detail = each refused address followed by a
  space and the code of its category, separated by `; `:

  ```text
  198.18.0.12 benchmark; 10.1.2.3 private
  ```

  Same form for a literal IP address refused by `ssrf::check_url` (`127.0.0.1 loopback`), a
  redirect, and a name that only resolves to non-public addresses (`ssrf::keep_public`, each
  address once, in resolution order). A resolution with no address at all keeps the chain of
  causes as its detail. The category codes (`ssrf::AddressCategory::code`, stable, kebab-case)
  are for the application to translate:

  | Code           | Ranges                                       | Common case                               |
  | -------------- | -------------------------------------------- | ----------------------------------------- |
  | `loopback`     | `127.0.0.0/8`, `::1`                         | the computer itself (`localhost`)         |
  | `private`      | `10/8`, `172.16/12`, `192.168/16` (RFC 1918) | server on the local network               |
  | `link-local`   | `169.254.0.0/16`, `fe80::/10`                | a cloud host's metadata                   |
  | `shared`       | `100.64.0.0/10` (CGNAT, RFC 6598)            | VPN or corporate proxy (Tailscale…)       |
  | `benchmark`    | `198.18.0.0/15` (RFC 2544)                   | a proxy's "fake DNS" (Zscaler, Netskope…) |
  | `unique-local` | `fc00::/7`                                   | IPv6 local network                        |
  | `reserved`     | null, broadcast, documentation, `240/4`…     | non-routable address                      |

  An IPv6 address that carries an IPv4 one (NAT64 `64:ff9b::/96`, 6to4 `2002::/16`) gets the
  category of that IPv4 address, and stays public when it is public; Teredo `2001::/32`, the
  local-use NAT64 prefix `64:ff9b:1::/48` and the former site-local `fec0::/10` are `reserved`.

  On the interface side, `parseBlockedAddresses` from `@bestiaire/connectors` reads this
  detail; for all these categories, the application can offer the site's "local network" option
  (`localNetwork` of a site, `allow_local_network()` of a client), the only way to lift the
  protection, always chosen by the user.

- **`bestiaire-logparse`** (from Loginu `crates/loginu-core`, 0239938): from bytes to events
  split into columns, with no followed file and no global state (Loginu keeps its views, its
  network streams and its progress bar). `LineDecoder::new(&config)` then `push(&bytes)` /
  `flush()` (finished events, for a process's output) or `feed` / `entries` (followed file, last
  incomplete line provisional); UTF-8, Windows-1252 and UTF-16 (BOM). `.with_ansi(true)` strips
  ANSI sequences before parsing and keeps each event's colours (`Entry::ansi`, SGR 16 / 256 /
  24-bit, bold, dim, italic, underline; `ansi::utf16_spans` for the interface). Formats:
  line-by-line regex (multi-line, custom columns, `name__2` groups that fill the `name` column),
  log4j XML, W3C, JSON (CLEF, pino and winston with their error object, GELF, Docker, .NET's
  JSON console whose `State` and `Scopes` become properties: `TraceId`, `RequestId`…), syslog
  RFC 5424, logfmt, CRI, systemd journal export, CPU profiles, HAR. .NET consoles: `aspnetcore`
  (simple), `aspnetcore-systemd` (leading `<6>` priority, level names `<0>` to `<7>`),
  `serilog-console` (`[HH:mm:ss INF]`). `detect_format_bytes` (start of the data) and
  `detect_format` (file); `level` (TRACE to FATAL), `time`, `query` (search and filters evaluated
  event by event, `FieldAccess` implemented by `Entry`). Profiles: `builtin_profiles()` (logs,
  Loginu's own) and `build_profiles()` (`dotnet-build`: MSBuild / `dotnet build`, .NET 8's
  terminal logger included; `tsc`; `npm`: npm and Angular CLI, `ng build` and `ng serve`; `gcc`:
  gcc / g++ as run by arduino-cli, make or CMake, with arduino-cli's end of compilation and
  upload errors): one line per event, columns `file`, `line`, `column`, `level`, `code`,
  `message`, `project`… Chosen according to the task (they look too much alike to be detected).
  Coded errors `{ code, subject?, detail? }` (same codes as Loginu). Fictitious samples in
  `fixtures/` (never real logs).

  **Flame graph** (`flame`, from Loginu `crates/loginu-core/src/flame.rs`, 5b783b6):
  `from_samples(&[SampleInput { frames, weight, count }])` (sampled stacks, from root to leaf;
  `split_stack("main;Load;Query")`) and `from_spans(&[SpanInput])` (trace spans accumulated by
  call path, per-endpoint statistics `EndpointStats` with the slowest requests `SpanRef`,
  `MAX_ENDPOINTS`) → `FlameNode { name, service,
operation, total, self_time, count, errors, p50, p95, children }` (camelCase in JSON):
  children sorted by total time, at most `MAX_CHILDREN` (60) per node, small nodes gathered
  under `OTHERS` ("…", less than `MIN_SHARE` of the total), bounded depth (`MAX_DEPTH`).
  `FlameProfile` and `FlameMode` carry the complete profile of a view (Loginu). Here rather than
  in a `bestiaire-flame` crate: same consumers (Loginu, Baku), it reads the `frames` / `weight` /
  `samples` columns produced by `cpu_profile` and `Bestiaire.Diagnostics`, and its dependencies
  are already here (rayon, serde; only `rustc-hash` is added). TypeScript copy (demo, layout):
  `flame.ts` in `@bestiaire/log-render`, same rule (change both together).

  A single source for the patterns and the level table: Rust. Their copy for the interfaces,
  `packages/log-render/src/builtin.json`, is regenerated by
  `BESTIAIRE_BLESS=1 cargo test -p bestiaire-logparse` (a test checks that it is up to date;
  outside Prettier).

- **`bestiaire-logingest`** (from Loginu 6e6cf01: `crates/loginu-ingest`,
  `loginu-core/src/stream.rs`, `folder.rs`, `source.rs` and the stream detection of
  `detect.rs`): what brings the bytes to the decoder. A separate crate rather than modules of
  `bestiaire-logparse`, which stays free of global state, followed files and networking:
  reception holds a global registry of streams and pulls in axum and tokio.
  - `Source<P: ReadProgress = NoProgress>`: a file or a stream (`stream://name`) read
    incrementally (`poll` → `SourceChange { first_changed, old_len, reset,
columns_changed }`), provisional last line, truncation and rotation reread from the start,
    CPU profiles and HAR reread in full. `ReadProgress` (functions without `self`: `cancelled`,
    `advance`) plugs in the application's progress bar (Loginu); `detect_format(path,
candidates)` reads the start of a file or stream.
  - `folder`: `NamePattern` (`*.log;app-??.txt`, case-insensitive), `scan` (the 200 most recent,
    sub-folders down to 8 levels), `matching_files` (all).
  - `stream`: global registry of received streams (`append`, `list`, `remove`, `read(name,
generation, position)`), each one bounded (`set_max_bytes`, 32 MiB by default: the first half
    is dropped at an event boundary, the generation is incremented, readers start again from
    zero), `revision()` which changes with every submission (a view has nothing to reread while it
    doesn't move), `sanitize_name`.
  - `listen` (feature `listen`, on by default; `default-features = false` for an engine without
    networking): `listen(&IngestConfig)` → `Listener` (`reconfigure` only reopens the protocols
    that changed, `shutdown` waits for the ports to close), `router()` for an axum server.
    HTTP `POST /ingest`, `/ingest/{source}` and `/api/events/raw` (Seq's ingestion API:
    `Serilog.Sinks.Seq` with no other setting; stream name from `?source=`, `x-loginu-source` or
    `x-log-source`), UDP (one log4j XML event per datagram: log4net `UdpAppender`, NLog; JSON
    otherwise), syslog on the same port over UDP and TCP (RFC 5424 and 3164, octet counting or
    line ending, RFC 6587), OTLP/HTTP `POST /v1/traces` and `/v1/logs` (protobuf or JSON, gzip):
    one span or log per JSON line in `otel-<service>` (`traceId`, `spanId`, `parentSpanId`,
    `duration`, `kind`, `operation`: `request`, `http`, `sql`…). **Safety**: nothing listens by
    default (empty `IngestConfig`); `IngestPorts { http, udp, syslog, otlp, network }` gives
    loopback addresses, all interfaces only with `network`; bounded submissions (`MAX_BODY`
    16 MiB, `otlp::MAX_INFLATED` 64 MiB decompressed, one datagram, `syslog::MAX_MESSAGE` 256 KiB
    without a line ending); bounded number of streams created by the network
    (`stream::set_max_streams`, 64 by default: beyond it HTTP and OTLP answer `429`, UDP and
    syslog drop the submission; `stream::append` for the application's own streams is not
    bounded) and of syslog TCP connections (`syslog::MAX_CONNECTIONS`). A web page cannot write
    to the streams: an HTTP request with an `Origin` header gets `403` (`router()` included),
    and a port opened on the loopback only serves requests whose `Host` names it (`localhost`,
    `127.0.0.1`, `[::1]`, `host.docker.internal`…; DNS rebinding). Opening failures as text (`IngestStatus.error`, Loginu's) and coded
    (`failures`: protocol, address, `inUse`, `denied`). Suggested ports: 5341 (Seq), 7071 (UDP),
    5514 (syslog, 514 requires privileges), 4318 (OTLP).

- **`bestiaire-connectors`** (from Inkoi `crates/notylus-connectors` d5ddf2a, and from Gitsune,
  branch `claude/jolly-turing-klsrc2` 2bfee43 `src-tauri/src/jira.rs`): `Connector` trait
  (manifest, actions described in JSON Schema, `config` / `configure` settings with masked
  secrets, `Host`, `take_updates`), `ConnectorRegistry` (connectors enabled by the user;
  `with_builtins(&ClientConfig)`: webhook, Jira, Confluence, GitHub), coded errors
  `{ code, subject?, detail? }` (`noSite`, `issueNotFound`, `accountRequired`… and the network
  codes of `bestiaire-net`). One `bestiaire-net` client per connector, built with the
  application's identity (user agent), retries on 429 / 503 according to `Retry-After`.
  - `atlassian`: site, credentials (`none`, `basic`, `bearer`) and hosting common to Jira and
    Confluence. The hosting (`cloud` or `server`) is **chosen by the user** and saved in the
    site, never guessed from the host; normalised address. Public internet only, except for a
    site declared `localNetwork: true` (internal Data Center).
  - `jira`: issues by key or address, batches `key in (…)` (100 keys, unknown keys removed then
    the request sent again once), search (`/rest/api/3/search/jql` + `nextPageToken` on Cloud,
    `/rest/api/2/search` + `startAt` when self-hosted; a site declared self-hosted that answers
    410 to the old search, removed from Jira Cloud, is remembered as Cloud until it is next
    configured and the request goes out again on the Cloud API: a custom address, or a type
    chosen to get the "local network" option behind a corporate proxy), filters, Agile boards,
    mentions, "my open issues" (`my_issues`), status category for the colour.
    Detail and writes (API v3 in ADF on Cloud, v2 in wiki markup when self-hosted, converted by
    `markup`):
    - `issue_detail` → `JiraIssueDetail` (`issue`, full `description` in Markdown,
      `comments`: `CommentPage`, `transitions`, `parent`, `subtasks`, `links`: `JiraIssueLink`
      read from this issue, `attachments`: `JiraAttachment` whose address
      `…/secure/attachment/ID/NAME` is built on the site) in two parallel requests (issue with
      `expand=transitions,transitions.fields`, comments); `comments` → a page of `JiraComment`
      (`startAt`, `limit` ≤ 100, `newestFirst`, `nextStartAt` for the rest);
    - `transitions` → `JiraTransition` (target status, `hasScreen`, `requiredFields`: mandatory
      fields without a default value, reported, never filled in; those Cloud marks as
      unavailable are removed); `transition` (`POST`, never repeated): a refusal is explained by
      reading the transitions again, `invalidInput` with subject `transitionId` (no longer
      possible; detail: its identifier) or `fields` (detail: the fields);
    - `comment`: Markdown → ADF (Cloud) or wiki markup (self-hosted), returns the saved
      `JiraComment`;
    - `assignable_users` → `JiraUser` (`accountId` on Cloud, login name when self-hosted;
      disabled accounts removed); `assign` (`PUT`, `accountId: null` removes the assignment, a
      missing `accountId` is refused);
    - `projects` → `JiraProject`; `issue_types { project }` → `JiraIssueType` (`subtask`);
      `create_issue` (`project`, `issueTypeId`, `summary`, `description` in Markdown, `parent`
      for a sub-task, `labels`; `POST` never repeated, then the issue is read back; fields
      required by the creation screen: `invalidInput` with subject `fields`); `log_work`
      (`timeSpent` in Jira's format, `1h 30m`, or `timeSpentSeconds` ≥ 60, `comment` in
      Markdown, optional `started`) → `JiraWorklog`;
    - active sprint: `boards { project }` then `board` (Scrum: `sprint` and its issues);
    - writes: `accountRequired` when reading anonymously, `X-Atlassian-Token: no-check`.
  - `confluence`: favourite and watched pages through CQL, pages by identifier or address,
    changes (`changes`), watch / unwatch; manifest `credentials_from: "jira"`. `search`: text of
    the title or body (`title ~ … or text ~ …`, by relevance; recent ones when empty), within a
    space (`space`), one CQL request per page (`limit` ≤ 100), `next` to pass back as `after` for
    the rest (`cursor` on Cloud, `start` when self-hosted), `excerpt` of Cloud results →
    `PageSearch`. `page_body` → `PageBody` (title, address, version, space key, `markdown`),
    read-only: API v2 on Cloud (`pages`, then `blogposts`),
    `/rest/api/content/{id}?expand=body.storage,version,space` when self-hosted.
    `comment { id, body }`: a Markdown comment written in the storage format
    (`markdown_to_storage`) at the bottom of a page (`POST /content`, once) →
    `ConfluenceComment` (identifier, address). Tree (REST API v1, common to Cloud and
    self-hosted): `spaces` → `ConfluenceSpace` (by name, at most 200), `page_tree` (`space`: root
    pages, `/space/{key}/content/page?depth=root`; `parentId`: children,
    `/content/{id}/child/page`) → `PageTree` (one level, each page with `hasChildren`); `recent`:
    recently viewed pages (CQL `recentlyViewedContent`, account required).
  - `webhook`: `post` (free-form JSON to the public internet, status returned as is, never
    repeated) and `send` (`WebhookService`: `teams`, `slack`, `discord`, `google-chat`,
    `mattermost`, `generic`; `WebhookMessage`: level, title, text, `Fact` details, link, `source`
    and `context` of the generic payload); layouts from Makeneko (`actions/notify.rs`: adaptive
    card for a Teams Workflows webhook, coloured Slack / Mattermost attachments, Discord embed,
    Google Chat card, maximum lengths) and from Baku (Discord `content`, richer generic payload):
    `webhook::payload`, `parse_facts`, `retired_teams_connector` (Office 365 connector refused:
    `invalidUrl`, detail `office365-connector`). No text: the label of a link without text is its
    host.
  - `markup`: conversions without networking, through a common tree rendered as Markdown (GFM:
    tables, checkboxes, `> [!NOTE]` alerts): `adf_to_markdown` / `adf_plain_text` /
    `markdown_to_adf` (Jira Cloud), `wiki_to_markdown` / `markdown_to_wiki` (self-hosted Jira:
    headings, nested lists, tables, `{code}`, `{noformat}`, `{quote}`, `{panel}`, links, `[~name]`
    mentions), `storage_to_markdown` (Confluence, tolerant XHTML reader: HTML entities, CDATA,
    badly closed tags; code macros with their language, `info` / `tip` / `note` / `warning` /
    `panel` and ADF panels as alerts, tables, tasks, links to pages, attachments and spaces,
    `status`, `jira`, `expand`, layout containers; any other macro becomes the opaque marker
    `` `{name}` ``), `markdown_to_storage` (the reverse for a comment: `> [!NOTE]` alerts as
    `info` / `tip` / `note` / `warning` macros, code as a `code` macro, tasks as
    `ac:task-list`). Typed Markdown is read by `pulldown-cmark` (MIT, without its default
    features); a single line break is kept (a comment typed in a text area).
  - No error code was added for these features: Gitsune and Inkoi convert `ErrorCode` with an
    exhaustive `match`, which a new code would break; specific cases go through an existing code
    and its subject or detail.
  - `credentials`: secrets of the settings in the keyring (`connector:<id>:<path>`, path by
    item identifier) and `borrow_tokens` (token of a site of the `credentials_from` connector,
    only towards the same host).
  - `github` (from Gitsune ae9906a: `accounts.rs` and, in `src-tauri/src/providers/`, `mod.rs`,
    `github.rs`, `github_issues.rs`, `github_review.rs`, `github_org.rs`, `my_prs.rs`; decoupled
    from `gitsune_core`):
    - two uses: `GitHubApi` (typed functions, account passed to each call:
      `GitHubAccount::with_token(host, token)`, for Gitsune) or `GitHubConnector` (accounts in
      its settings, JSON actions, for Baku and Inkoi);
    - accounts: `github.com` (API `api.github.com`) or GitHub Enterprise Server
      (`<host>/api/v3`, `<host>/api/graphql`), local network when declared (`localNetwork`);
      personal access token (`pat`) or OAuth (`oauth`), anonymous reading;
    - sign-in with a code (OAuth device flow, `device`): `login_start` → code and page to show,
      `login_wait` → polls GitHub at the requested pace (`slow_down` lengthens the interval;
      `deviceCodeExpired`, `authorizationDenied`, `deviceFlowDisabled`, `cancelled` through
      `login_cancel`), checks the account and saves it (`take_updates`). No client secret: the
      client identifier is the application's (`with_oauth_client_id`), or the GHES account's
      (`oauthClientId`);
    - rights (`scopes`): missing scopes (`X-OAuth-Scopes`, scopes that include others), kind of
      token (classic, fine-grained, OAuth), diagnosed refusals: `missingScope` (404 / 403 with
      `X-Accepted-OAuth-Scopes`, GraphQL errors `INSUFFICIENT_SCOPES`), `ssoRequired`
      (`X-GitHub-SSO`), `rateLimited` (429, secondary limit 403 retried according to
      `Retry-After`, primary limit exhausted with `reset`); last limit seen (`last_rate_limit`)
      and `rate_limits`;
    - pagination: `Link` header (pages read in parallel waves when `rel="last"` is known,
      otherwise `next` links followed, never to another host), GraphQL cursors; GraphQL: reads
      retried, mutations never, partial data by alias;
    - features: repositories; issues (search by state, labels, assignee, milestone and text: 50
      by default, at most 1,000 in cursor pages of 100, `limit`; detail with linked PRs and
      projects, titles of several numbers in one aliased request, creation, editing, comment);
      PRs (list with reviews and checks in one request, open PRs of several repositories in
      aliased batches, "my PRs", open PR lists `pull_request_lists`: mine, to review, assigned
      and those of the followed owners' repositories, one search per list in a single request;
      labels and conflicts of each PR, PRs of a commit); a person's statistics on a repository
      `contributor_stats` (commits, lines added and removed per week from `/stats/contributors`,
      PRs opened, merged and reviewed, issues opened and closed in one GraphQL request of
      counters; a 202 response is returned as `computing: true`, the application tries again);
      review (GraphQL detail + REST files in parallel, "viewed" state, review submitted as a
      whole, `ownPullRequest`, replying to and resolving a thread); Actions (filtered runs, jobs,
      a job's text log, the end kept beyond 32 MB; artifacts of the repository or of a run with
      their branch and commit, `artifacts` / `run_artifacts`, zip archive read by
      `download_artifact` under a byte limit set by the caller, `tooLarge` beyond it); overview
      of the repositories of the account and its organisations (`repository_overview`: one
      GraphQL request per page of 100, language and its colour, stars, open issues and PRs, last
      push; 300 by default, at most 1,000); Projects v2 (a repository's projects,
      `account_projects`: projects of the account and its organisations in one request; board
      with its saved views `ProjectView` and the value of each single-select or iteration field
      `ProjectItem.values`; moving by option or `iterationId`; adding, creating); references
      (`#42`, `owner/repo#42`, addresses of an issue, PR, commit or job: `resolve`); GitHub
      Advanced Security (from Makeneko `actions/ghas.rs`): typed code scanning alerts
      (`code_scanning_alerts`, `code_scanning_alert` with the rule's help,
      `code_scanning_instances`, `update_code_scanning_alert`: dismiss with a reason or reopen),
      summaries of code scanning, secret scanning and Dependabot alerts with a normalised
      severity (`security_alerts`, `SecurityAlert::from_api`, never the value of a secret),
      upload of a SARIF (`upload_sarif`: gzip then base64, `encode_sarif`) and tracking of its
      processing (`sarif_status`), dependency review between two references
      (`dependency_review`: dependencies added or removed, licences, known vulnerabilities,
      missing snapshot warning). Alert lists in numbered pages (`state`, `per_page`, `page`, then
      `ref`, `tool_name`, `severity`), at most 50 pages; a disabled feature answers `notFound`
      (subject: the repository);
    - public status of the hosts (`status`, `StatusClient`, without account or token, public
      internet only): GitHub and Bitbucket (Statuspage), Azure DevOps (health API, by region),
      GitLab.com (status.io), brought to a common form `HostStatus` (health from `operational` to
      `major-outage`, services, ongoing incidents and maintenance, texts as published);
      `StatusSource::of_host` (`statusSourceOf` on the TypeScript side) gives a host's page, none
      for a self-hosted server. One request per read: spacing and caching are up to the
      application. Real responses in `fixtures/status/` (GitHub during an incident);
    - API address typed as is (`GitHubAccount::from_api_url`): `api.github.com` gives
      github.com, `https://<host>/api/v3` a GHES, any other address is kept as the API root
      (`apiRoot`).
  - Trying it on a real site:
    `cargo run -p bestiaire-connectors --example jira -- <site> <key>`; on a real GitHub account
    (header of `examples/github.rs`):
    `GITHUB_TOKEN=… cargo run -p bestiaire-connectors --example github -- <repository> [n | runs]`,
    sign-in with a code: `GITHUB_CLIENT_ID=… cargo run … --example github -- login`.

- **`bestiaire-analysis`** (from Makeneko `crates/makeneko-core/src/actions/quality.rs`, 08ae795:
  `sarif_alerts`, `default_suite`, `sonar_arguments`, arguments of the CodeQL action): code
  analysis with no tool supplied or downloaded (the application drives the CodeQL CLI and the
  scanners installed and licensed by the user; the SonarQube server goes through its Web API).
  Coded errors `{ code, subject?, detail? }` (`invalidSarif`, `unexpectedOutput`,
  `projectNotFound`, `issueNotFound`, `taskTimeout`, `unexpectedResponse` and the network codes of
  `bestiaire-net`; `ErrorCode::ALL`); common `Severity` (`note` to `critical`: `parse` for GitHub
  and SARIF, `from_score` for `security-severity` with GitHub's thresholds, `from_sonar`).
  - `sarif`: SARIF 2.1.0 model (tool and extensions, rules with text and Markdown help, default
    level, `security-severity`, `precision`, tags; results, locations and related locations,
    `codeFlows` / `threadFlows`, `partialFingerprints`, `suppressions`, `automationDetails`,
    `invocations`), tolerant reading (`SarifLog::parse`: a field of the wrong type takes its
    default value, an unreadable result is ignored; only a missing `runs` is an error),
    `count_results` (like Makeneko) and flat view `SarifLog::report()` → `SarifReport`:
    deduplicated cited rules (`Rule`), results (`Finding`: resolved level and severity, message as
    plain text, decoded path, data flow steps, fingerprint, suppression, stable key `key`),
    `counts()`. Rules found through `rule.toolComponent.index` (CodeQL packs), `ruleIndex` or
    identifier.
  - `codeql`: `DatabaseCreate` (`--language`, `--build-mode none|autobuild|manual`,
    `--source-root`, `--overwrite`, `--command`, `--threads`, `--ram`) and `DatabaseAnalyze`
    (suites, packs or files, `--format=sarif-latest`, `--output`, `--sarif-category`,
    `--download`) → `args()`; `Suite` (`code-scanning`, `security-extended`,
    `security-and-quality`), `suite_reference`, `default_suite`, `pack_language` (aliases
    `javascript-typescript`, `c#`…); `resolve_languages_args` / `parse_languages`,
    `version_args` / `parse_version` (`CodeqlVersion::at_least`); finding the CLI (`candidates` /
    `locate`: setting, `codeql` from the `PATH`, `gh codeql`, `CodeqlCli::args`). Nothing is
    started: the application runs the arguments with its own process engine.
  - `sonar`: `scanner_arguments(Scanner::Dotnet | Cli, &ScannerSettings)` and `end_arguments`
    (same arguments as Makeneko), `parse_properties`; settings files: `read_properties`
    (`sonar-project.properties`, Java format), `read_analysis_xml` (`SonarQube.Analysis.xml`),
    `ProjectBinding`, `ReportTask` (`report-task.txt`, `REPORT_TASK_FILES`); client
    `SonarClient::new(ClientConfig)` on a `SonarServer` (SonarQube, or SonarCloud and its
    organisation, `bearer` token or `basic` for SonarQube 9.9, never serialised, `localNetwork`)
    and a `Target` (branch or PR): `issues` (`api/issues/search`, `IssueQuery`), `hotspots`,
    `quality_gate` / `analysis_gate`, `task` / `wait_task` (`api/ce/task`), `transition`
    (`api/issues/do_transition`), `assign`, `review_hotspot`, `rule` / `rules`
    (`api/rules/show`, cached), `version`, `validate`. Lists in pages of 500, total read on the
    first page, the next ones in parallel waves, at most 10,000; old and new fields read
    (`severity` and `impacts`, `status` and `issueStatus`).
  - Samples: SARIF in the format of CodeQL 2.19 (C#, JavaScript / TypeScript) and a mangled file
    in `fixtures/sarif/`, responses from SonarQube 10.x and 9.9 in `fixtures/sonar/` (fictitious,
    never real analysis results: a project's paths and secrets).

- **`bestiaire-coverage`** (Baku's ADR 0014, `docs/adr/0014-code-coverage.md`): reads the coverage
  reports produced by the projects' collectors, with no tool supplied or started (the application
  drives coverlet, Microsoft.CodeCoverage, Vitest or Jest and reads their reports here). Coded
  errors `{ code, subject?, detail? }` (`invalidReport`, `unknownFormat`, `io`;
  `ErrorCode::ALL`). First consumer: Baku; Makeneko will follow (coverage of its .NET test
  actions, thresholds, macros).
  - Common model: `CoverageReport` → `FileCoverage` (`/` path, `package`: assembly or module) →
    `LineCoverage` (`line`, `hits`, `branches`, `coveredBranches`, zero fields omitted),
    `LineStatus` (`covered`, `partial`, `uncovered`), `Totals` (`line_rate`, `branch_rate`).
    Within one report, two mentions of a line keep the larger; `merge` of two reports adds up the
    hits and keeps the larger number of branches taken (lower bound: the formats don't say which
    ones). `resolve(sources, base)` locates relative paths (against Cobertura's `sources`, the
    first whose file exists, otherwise the folder where the tests ran); `relative_to(root)` makes
    them relative to a workspace (case ignored on Windows); `normalize_path`, `join_path`,
    `is_absolute`.
  - Readers: `cobertura::parse` (streaming quick-xml; the class's lines, those of the methods
    only as a fallback; `condition-coverage="50% (1/2)"`; `sources`), `opencover::parse`
    (`SequencePoint` from `sl` to `el`, `BranchPoint`, `skippedDueTo` modules ignored, `uid` per
    module), `lcov::parse` (`SF`, `DA`, `BRDA`, `-` for a branch never evaluated),
    `istanbul::parse` (`coverage-final.json`: a line takes the largest hit count of the
    statements that start on it, like `istanbul-lib-coverage`; `data` wrapper of old nyc
    versions). `detect` recognises a text's format (XML root element, `{`, `SF:` / `TN:`);
    `parse(text, base)` reads and locates; `read_file`, `find_reports` (known names:
    `*.cobertura.xml`, `*.opencover.xml`, `lcov.info`, `*.lcov`, `coverage.info`,
    `coverage-final.json`, over four levels: coverlet and Microsoft write to
    `<folder>/<guid>/`) and `read_dir` (all the reports of a folder together).
  - `cobertura::write(report, source, timestamp)`: export to Cobertura 1.9 (one `package` per
    package, one `class` per file), read back identically by `cobertura::parse`.
  - `diff::diff_coverage(report, &[ChangedLines])`: changed lines that are instrumented, covered,
    never executed (`uncovered`) or with a missing branch (`partial`), per file; a relative path
    is compared with the end of the report's paths.
  - Real samples in `fixtures/` (paths replaced by `/home/dev/…`): Cobertura from
    coverlet.collector 10.1.0 and Microsoft.CodeCoverage 17.6 (`Format=cobertura`), OpenCover and
    LCOV from coverlet.console 10.1.0, `coverage-final.json` and LCOV from
    `@vitest/coverage-v8` 5.1.0; a test checks that coverlet's formats give the same totals as
    the header of their report.

- **`bestiaire-agents`**: **local** coding agents driven by an application (Gitsune's Assistant
  panel), without Tauri or translated text.
  - GitHub Copilot CLI through the **Agent Client Protocol** (`copilot --acp --stdio`, JSON-RPC 2.0
    over NDJSON, GitHub public preview): `initialize` (neither files nor terminals offered: the
    agent works in its folder by itself), `session/new`, resuming with `session/resume` or
    `session/load` (replayed history not relayed), `session/prompt`, `session/update` (text,
    thinking, tool calls with diffs, plan), `session/request_permission`, `session/cancel`
    (pending permissions refused); any other request from the agent is answered
    "Method not found".
  - Claude Code through its **JSON stream**, like the Agent SDKs: `claude --output-format
stream-json --verbose --input-format stream-json --permission-prompt-tool stdio
[--resume=<id>]`, stdin kept open between turns, `control_request` `initialize` then
    `can_use_tool` → `control_response` (`allow` with `updatedInput`, and `updatedPermissions`
    for "for the session"; `deny`), interruption by `control_request` `interrupt`. `TodoWrite`
    becomes the plan; `Edit` / `MultiEdit` / `Write` give their diffs.
  - A single form of events (`AgentEvent`, camelCase, `type` in kebab-case): `ready`, `message`,
    `thought`, `tool` (partial update: missing fields unchanged), `plan`, `permission` (coded
    choices `allow_once`… that the application translates), `permission-cancelled`, `turn-ended`,
    `error` (codes: `notInstalled`, `spawnFailed`, `authRequired`, `protocol`, `agent`,
    `exited`), `exited`.
  - Nothing is allowed automatically; credentials are left to the CLIs (`copilot login`, Claude
    account). `start` launches the CLI (PATH extended with the usual folders, no console on
    Windows, process killed on closing); `status` / `program` for detection.
  - Tests: both drivers against fake in-memory agents (full turn, permission, resuming,
    interruption, sign-in needed). `@bestiaire/ai`: types and `threadItems` (a displayable thread
    from the saved entries).
- **`bestiaire-ai`** (issue #10): the applications' AI layer, taken from the four "fix together"
  copies (Gitsune `d1e8270` `src-tauri/src/ai.rs` and `copilot.rs`, Loginu `6e6cf01` and Makeneko
  `2d13ff7` `ai.rs`, `copilot.rs`, `assist.rs`, Inkoi `a7a2fc0` `crates/bestiaire-ai`); what comes
  from each: [ai-comparaison.md](ai-comparaison.md). Without Tauri or translated text: the
  instructions specific to each AI feature stay in the application.
  - Providers (`Provider`, kebab-case): `anthropic` (Messages API, `anthropic-version` 2026-10-21,
    server-side fallback for the models that accept it), `openai` (Responses API,
    `store: false`), `gemini` (`streamGenerateContent`), `copilot` (the user's GitHub Copilot
    CLI), `local` (Chat Completions, without key or proxy), `compatible` (Chat Completions with a
    key: Azure OpenAI, Mistral, OpenRouter…). `key_name` (`ai:<id>`), `label`, `input_budget`
    (24,000 characters for local, 60,000 otherwise), `supports_tools`.
  - Catalogue (`CATALOG`, `ProviderInfo`, `KnownModel`: identifier, name, `Tier` range, price in
    dollars per million tokens), `LOCAL_SERVERS`, `COMPATIBLE_EXAMPLES`, `COPILOT_AUTO`,
    `COPILOT_INSTALL_URL`; copy generated for the interfaces: `packages/ai/src/catalog.json`
    (`BESTIAIRE_BLESS=1 cargo test -p bestiaire-ai`, a test checks that it is up to date).
  - Contract (`message.rs`, camelCase): `Prompt` (instruction + message, the form of the current
    AI features), `Request` (instruction, `messages`, `tools`, `maxTokens`, `effort`), `Message`
    (`role`, `content`: `Part::Text` / `ToolCall` / `ToolResult`, tool results in a `user`
    message), `Tool` (JSON Schema), `ToolCall` (`signature`: Gemini's thought signature, to send
    back), `StreamEvent` (`text`, `toolCallStart`, `toolCall`), `Reply` (text, calls, `stop`:
    `end` / `max-tokens` / `tool-use` / `cancelled`, `usage`, `cancelled`; `message()` for the
    next turn), `AiText` (text, `cancelled`).
  - `AiClient::new(AppIdentity)`: three `bestiaire-net` clients (`cloud`: public internet, proxy;
    `custom`: compatible endpoint and addresses replaced by `with_base_url`, local network
    allowed; `local`: no proxy, 5 s to connect). `stream(&Target, key, &Request, &Cancel,
on_event)` → `Reply`; `complete(…, &Prompt, …,
on_text)` → `AiText`; `check_key` (Claude, OpenAI, Gemini: model list, one page);
    `models(&Target, key)` (list read from the service: Claude, OpenAI without the models that
    don't write text, Gemini with `generateContent`, server `GET /models` sorted without the
    embeddings, `auto` for Copilot). `Target`: `{ provider, model, endpoint? }` (empty model: the
    catalogue's). `local_endpoint` validates an `http(s)` address.
  - Streams: SSE read by bytes (`sse::SseDecoder`: accent split between two packets, `\r\n`, `\r`,
    comments, last event without an empty line), assembled tool calls (arguments in chunks from
    Claude, OpenAI and Chat Completions, Ollama's index without identifier, Gemini's whole calls
    numbered `call_1`…), thinking ignored, refusals (`aiRefused` and its category). Retries before
    the stream on 429 / 502 / 503 / 504 / 529 (`RetryPolicy` of `bestiaire-net`, `Retry-After` up
    to 20 s, never on an exhausted quota `insufficient_quota`); after the first byte, no more
    retries (text already shown). Timeouts: waiting for the response, then between two chunks
    (`Timeouts`: 300 s online, 1,800 s then 600 s for a local model), no overall timeout. A
    Claude, OpenAI or Gemini stream cut before its end: `network` ("flux interrompu", stream
    interrupted).
  - Cancellation: `Cancel` (cloneable, wakes the wait for the response, for a retry or for a
    chunk), `AiJobs` (requests by operation identifier: `run`, `cancel`).
  - `Ai::new(AiClient, Arc<dyn SecretStore>)` (`.with_policy(Policy::from_env("LOGINU_AI"))`):
    `key`, `set_key` (empty: deletes), `key_status` → `KeyStatus` (booleans only),
    `check(provider, typed key?)`, `models(&Target, typed key?)`, `stream(op_id, …)`,
    `complete(op_id, &Target, &Prompt, on_text)`, `cancel(op_id)`. Workstation rule (`Policy`)
    applied to sending, checks and lists; it fails closed: unset, empty, `on`, `1`, `true`,
    `yes`, `enabled` or `all` allow everything; `local`, `local-only` or `local_only` allow the
    local model only (not the compatible endpoint), and only at an address of the computer or
    of the local network (`Policy::check_target`, `bestiaire_net::ssrf::is_local_host`: a
    loopback, private, link-local or unique-local IP address, `localhost`, a single-label name,
    or a name in `.localhost`, `.local`, `.lan`, `.internal` or `.home.arpa`; no DNS lookup);
    `off`, `0`, `false`, `no`, `disabled`, `disable`, `none` and any other value disable the
    helpers (`aiDisabled`).
  - `copilot`: CLI searched in the PATH and the usual folders (`program`, `Cli::locate`) or chosen
    (`Cli::at`, `AiClient::with_copilot`); `status` (version, account: variable, `copilot login`,
    `gh`, without networking), `login(on_code)` (code from `copilot login --device-code`, an older
    CLI started again without the option, 15 minutes at most, `cancel_login`), `complete` /
    `complete_request` (without tools, an empty working folder of its own for each request,
    cancellable, process tree stopped on Windows). The application sees no token.
  - Instructions (`prompt`): `AiOptions` (flattened `Target` + `language`), `prompt_language`
    (`fr` → `French`), `system_prompt(intro, rules)`, `tagged`, `bounded`, `tail`,
    `bounded_lines`, `os_name`, `MASK_RULE`.
  - Masking: `redact` (same patterns as Loginu's `redact.ts`: `key=value`, compound key names
    such as `dbPassword` (but not `cancellationToken`, paging cursors such as `nextPageToken`,
    nor the values `true`, `false`, `null`, `default`…), JSON, `Bearer`, JWT, whole `Authorization` / `Cookie` header values,
    credentials in an address, prefixes `sk-`, `ghp_`, `AKIA`, `AIza`…, Slack and Discord
    webhooks, PEM and PGP private keys, even truncated, e-mails), `Redactor`
    (values known to the application, at least 3 characters, longest first, then `redact`),
    `url_credentials`, `MASK`. Cases shared with `@bestiaire/ai`:
    `packages/ai/src/redact.cases.json`.
  - Coded errors `{ code, subject?, detail? }` (`ErrorCode::ALL`, camelCase): `aiDisabled`,
    `aiKeyMissing`, `aiKeyRejected`, `aiKeystore`, `aiBusy`, `aiContextExceeded`,
    `aiModelMissing`, `aiServerUnreachable`, `aiRefused`, `aiProvider`, `invalidInput`,
    `copilotMissing`, `copilotLogin`, `processFailed`, `io`, `internal`, `invalidUrl`, `blocked`,
    `timeout`, `network`. Subject: the brand (`Claude`), the host of a server or endpoint, the
    model or the rule's variable. `From<bestiaire_net::Error>` (token refused → `aiKeyRejected`,
    limit → `aiBusy`) and `From<SecretError>`.
  - Tests: streams recorded per provider in `fixtures/` (text, tool calls, error mid-stream;
    fictitious, outside Prettier) read by each API, then end to end against a fake server
    (`tests/mock`) that sends them in small chunks: two tool-call turns, retries after 429 and
    529, exhausted quota, refused key, cancellation mid-stream and while waiting, cut stream,
    silent service, model lists, complete service (in-memory keyring, workstation rule); Copilot
    CLI simulated by a script (Linux, macOS): stream, model, cancellation, CLI not signed in,
    sign-in with a code.

- **`bestiaire-slint`** (from native Vigil): the interface kit for native Slint applications,
  detailed below ("Slint kit"). The crate doesn't depend on Slint: it provides the `ui/` folder
  (`library_path()`, `library_paths()`), compiled by the application's `build.rs`, and the chart
  paths (`chart`). Gallery: `cargo run -p bestiaire-slint --example galerie` (`-- --clair` for the
  light theme).
- **`bestiaire-terminal`** (Datanuki issue #112): a program started in a pseudo-terminal
  (`portable-pty` from WezTerm: ConPTY on Windows, pty on macOS and Linux), for the applications'
  Terminal panels; desktop only (no iPad).
  - `Terminal::spawn(Command, Size, sink)`: `Command::new(program).args(…).cwd(…)`; environment
    variables **for the program only** (`env`, `env_remove`: this is where a password goes,
    `PGPASSWORD`, never on the command line visible in `ps`), `TERM=xterm-256color`,
    `COLORTERM=truecolor`, `LANG=en_US.UTF-8` on macOS when the application has no language
    setting (started from the Finder). The `sink` receives on another thread
    `Event::Output(bytes)` (raw UTF-8, decoded by the emulator), `Event::Answered`, then always
    last, only once, `Event::Exit(ExitStatus)`. `write` (input), `resize`, `kill`; dropping the
    terminal stops the program.
  - End of the program: reading has 300 ms to drain the output, otherwise the pseudo-terminal is
    closed (ConPTY only closes its output with the console; a program left in the background keeps
    the pty open on Unix): never an endless wait.
  - `Prompt::new("password:", secret)` (`Command::answer`): the secret is written **once** when
    the output ends with the prompt (escape sequences ignored, case ignored, 30 s at most), only
    once the pty's echo is off (`tcgetattr`, waited for 1 s; Windows: 100 ms), otherwise never (it
    would be displayed). Wiped from memory (`zeroize`), absent from `Debug`, never handed back to
    the application.
  - `Terminals`: open terminals by identifier (`open`, `write`, `resize`, `close`, `close_all`),
    removed by themselves when the program ends.
  - `shells`: `system_shells()` (Windows: PowerShell 7, Windows PowerShell, cmd, Git Bash; macOS
    and Linux: zsh, bash, fish, sh, as login shells on macOS; the default first: `$SHELL`,
    otherwise PowerShell), `find_program` / `find_program_or` (`PATH`, then the usual places;
    `PATHEXT` on Windows; relative entries such as `.` are ignored, here as in the lookups of
    `bestiaire-ai`, `bestiaire-agents` and `bestiaire-analysis`: a program lying in the working
    folder, possibly an unknown repository, is never picked). The interface asks for a profile, never a free-form command line.
  - Errors `{ code, subject?, detail? }`: `pty`, `spawn` (subject: the program), `io`, `closed`.
    Real tests with `/bin/sh` (Unix): output, input, size, environment, prompt (and refusal when
    the echo stays on), program left in the background, registry.

Checks (Linux: `sudo apt-get install libdbus-1-dev libfontconfig-dev pkg-config`, fontconfig for
the `bestiaire-slint` gallery):

```sh
cargo fmt --all --check && cargo clippy --workspace --all-targets -- -D warnings && cargo test --workspace
```

The network tests run against a fake local HTTP server (`TcpListener`, like Inkoi's connectors): no
internet access. Responses from Jira (Cloud, API v3; Data Center, API v2) and Confluence (Cloud,
API v2 and search; Data Center) are recorded in `crates/bestiaire-connectors/fixtures/`
(fictitious data, `{base}` replaced by the fake server's address; outside Prettier).

## .NET library (`dotnet/`)

Decision: Baku's ADR 0011 (`docs/adr/0011-dotnet-code-in-the-kit.md`), same rules as the crates and
packages (fixed here, submodule bumped in each application). One library,
**`Bestiaire.Diagnostics`** (net8.0), taken from `Loginu.Profiler` (Loginu 5b783b6): used by
`loginu-dotnet` (command-line shell) and by Baku's diagnostics host (ADR 0012). Full description of
its API: `dotnet/README.md`.

- **Processes**: `DotnetProcesses.List()` (diagnostic ports), `NameOf`, `CommandLineOf`.
- **CPU profiling**: `CpuProfiler` (2 s EventPipe windows ended by the rundown,
  `Microsoft-DotNETCore-SampleProfiler`), windows delivered through a callback (`ProfileWindow`:
  `StackRow` accumulated by `StackAggregator`, `.nettrace` trace kept on request);
  `StackJson.Line` writes the JSON line `frames` read by `cpu_profile` and `flame::from_samples`.
  Parts: `EventPipeRecorder`, `EventPipeProviders`, `SampleReader`.
- **Counters**: `CounterSession` (EventCounters `System.Runtime` and other providers, `Meter` from
  `System.Diagnostics.Metrics`), `CounterValue` values delivered as they come. Reading adapted from
  `dotnet-counters` (MIT, provenance header).
- **Heap dump**: `GcDumpCollector.CollectAsync` and `GcDumpReader.Read` → `GcDumpReport` (objects by
  type). `dotnet-gcdump` code (dotnet/diagnostics 10.0.750501, PerfView; MIT) copied into
  `GcDump/ThirdParty` with provenance headers, internal types, outside the analyzers.
- **Errors**: `DiagnosticsException` and `DiagnosticsNotice`, `DiagnosticsErrors` codes
  (`attachFailed`, `windowUnreadable`, `gcdumpUnreadable`…): never translated text, the detail is
  the original technical message.
- **Dependencies** (MIT): Microsoft.Diagnostics.NETCore.Client 0.2.750501
  (`requireLicenseAcceptance`) and Microsoft.Diagnostics.Tracing.TraceEvent 4.0.0 with
  `ExcludeAssets="build;buildTransitive"`: its native Windows binaries (`KernelTraceControl.dll`,
  `msdia140.dll`) don't reach the outputs (checked by a test; `TraceLog` does read a `.nettrace`
  back). To be listed in `docs/licenses.md` of the application that embeds it.
- **Staying in Loginu**: the SQL capture projects (`Loginu.Sql`, `Loginu.EntityFrameworkCore`,
  `Loginu.EntityFramework6`, `Loginu.StartupHook`), whose users reference the public names.

Usage: project reference to
`vendor/bestiaire/dotnet/src/Bestiaire.Diagnostics/Bestiaire.Diagnostics.csproj`; the application's
CI then reads the submodule (`submodules: true`) for its .NET jobs too. Checks:
`dotnet test dotnet/Bestiaire.Diagnostics.sln`. The target is `net8.0`, but the machine's most
recent SDK compiles, with its analyzers (`AnalysisLevel` `latest`, warnings as errors): the CI
(`ubuntu-latest`, .NET 11 SDK preinstalled) can therefore refuse what an SDK 8 accepts (CA2026 on
`JsonDocument.Parse(…).RootElement`). Check with the most recent SDK too.

## TypeScript packages

One package per folder, `packages/<name>/`, sources only (no build step):

```text
packages/connectors/
  package.json        { "name": "@bestiaire/connectors", "private": true, "type": "module",
                        "exports": "./src/index.ts", "peerDependencies": { … } }
  src/index.ts        entry point
  src/*.test.ts       tests (Vitest)
```

- Dependencies in `peerDependencies` only (React, `@xmldom/xmldom`…): the application installs
  them, in its `dependencies`, at a compatible version. The kit puts them in the root
  `devDependencies` for its own tests and types (`npm run kit:test`). A module imported from
  `vendor/bestiaire/packages/…` is resolved by walking up the folders to the application's
  `node_modules`. Never run `npm install` in `vendor/bestiaire` (two Reacts in the same bundle).
  Every dependency of a package is also listed in `docs/licenses.md` of the application that embeds
  it.
- A package imports another by its name (`@bestiaire/diagram` from `@bestiaire/ef`), resolved by the
  same alias as in the applications (`paths` in `packages/tsconfig.json`, `alias` in
  `packages/vitest.config.ts`); never a relative path from one package to another.
- No hard-coded colour (CSS variables of the application's themes), no hard-coded text (texts passed
  as props or translation keys), no dependency on an application.
- The code must pass the suite's strictest TypeScript settings: the application checks the files it
  imports with its own options.

### `@bestiaire/connectors`

No dependency. Contract types of `bestiaire-connectors` (manifest, `ConnectorErrorCode` and
`CONNECTOR_ERROR_CODES` to check that the application translates each code, sites, issues, pages;
Jira detail and writes: `JiraIssueDetail`, `JiraComment`, `JiraCommentPage`, `JiraTransition`,
`JiraTransitionField`, `JiraUser`, `JiraIssueLink`, `JiraAttachment`, `JiraProject`,
`JiraIssueType`, `JiraNewIssue`, `JiraWorklog`; Confluence: `ConfluencePageSearch`,
`ConfluencePageBody`, `ConfluenceSpace`, `ConfluencePageTree`; webhooks: `WebhookService`,
`WebhookLevel`, `WebhookMessage`) and pure functions: `parseJiraKey`, `jiraKeyFromUrl`,
`findJiraKeys`, `findJiraKeyRanges` (keys and UTF-16 positions in a text), `branchJiraKey` (issue
key of a branch name: `feature/SHOP-142-titre` → `SHOP-142`), `compactIssue`, `MY_ISSUES_JQL`
(from Inkoi `src/lib/jira.ts`); `confluencePageFromUrl`, `isConfluenceShortLink`,
`parseConfluenceId` (Inkoi `src/lib/confluence.ts`); `normalizeBaseUrl`, `urlBelongsTo`,
`suggestDeployment` (a form's suggestion, never a decision), `looksLocal`; links to issues in a
text, from Gitsune `src/lib/links.ts` (ae9906a): `hostedRules` (`#42`, `GH-3`, `AB#45`, `!7`),
`trackerRules`, `linkify`, `trackerMatches`, `TRACKER_PRESETS`. GitHub: contract types of the
`github` module (accounts, PRs, review, Actions, projects; dates in Unix seconds) and references,
read the same way as `github::refs`: `parseGitHubReference` (`#42`, `GH-42`, `owner/repo#42`,
`owner/repo@sha`), `gitHubReferenceFromUrl` (issue, PR, commit, Actions run and job, hosts of the
accounts), `findGitHubReferences`, `formatGitHubReference`, `gitHubReferenceUrl`, `parseRepoRef`,
`isCommitSha`, `parseGitRemote` (host, owner and name of a Git remote address: https, ssh, scp
`git@host:o/r.git`, GitHub Enterprise; `GitRemote`). GitHub Advanced Security: `SecurityAlert`,
`CodeScanningAlert`, `AlertInstance`, `AlertQuery`, `AlertUpdate`, `SarifReceipt`, `SarifStatus`.
Refused addresses: `parseBlockedAddresses(detail)` reads the detail of a `blocked` error
(`198.18.0.12 benchmark; 10.1.2.3 private`) into `BlockedAddress[]` (`{ ip, category }`, `[]` for
any other form; an unknown category is read as `reserved`), `BLOCKED_CATEGORIES` to check that the
application translates each `BlockedCategory`.

### `@bestiaire/analysis`

No dependency. Contract types of `bestiaire-analysis` (`AnalysisErrorCode` and
`ANALYSIS_ERROR_CODES`, `SarifReport` / `Finding` / `SarifRule`, CodeQL, `SonarIssue`, `Hotspot`,
`QualityGate`, `CeTask`, `RuleDetail`…) and pure functions, read the same way as in Rust:
`parseSeverity`, `severityFromScore`, `sonarSeverity`, `severityRank`, `compareSeverity`,
`SEVERITIES`; `packLanguage`, `suiteReference`, `CODEQL_SUITES`; `groupFindings` (by rule, severity
or file, most serious first), `compareFindings`, `countBySeverity`.

### `@bestiaire/coverage`

No dependency. Contract types of `bestiaire-coverage` (`CoverageErrorCode` and
`COVERAGE_ERROR_CODES`, `CoverageReport`, `FileCoverage`, `LineCoverage`, `LineStatus`, `Totals`,
`CoverageFormat`, `ChangedLines`, `DiffCoverage`, `DiffFile`) and pure functions, read the same way
as in Rust: `lineStatus`, `fileTotals`, `reportTotals`, `addTotals`, `lineRate`, `branchRate`,
`mergeReports` (like `CoverageReport::merge`), `findLine` (binary search);
`compareRows(key, descending)` sorts a panel's rows (`name`, `lines`, `branches`, `uncovered`;
without branches: after the others). Without going back through the engine (the report is already in
the interface): `toCobertura(report, source, timestamp)` gives the same text as `cobertura::write`
(checked on both sides), `diffCoverage(report, changes)` the same result as `diff::diff_coverage`,
`normalizePath` like `normalize_path`, `escapeXml`, `formatRate`.

### `@bestiaire/ai`

No dependency. Contract types of `bestiaire-ai` (`AiProvider`, `AiTarget`, `AiOptions`,
`AiKeyStatus`, `AiPolicy`, `AiErrorCode` and `AI_ERROR_CODES`, `Message`, `Part`, `Tool`,
`ToolCall`, `ToolResult`, `AiRequest`, `Prompt`, `StreamEvent`, `Reply`, `StopReason`, `Usage`,
`AiText`, `AiChunk` / `AiStreamChunk` for the applications' events, `CopilotStatus`, `DeviceCode`,
`KnownModel`, `ProviderInfo`, `LocalServer`) and pure functions:

- catalogue, read from `catalog.json` (copy generated from the crate, outside Prettier):
  `AI_PROVIDERS`, `KEYED_PROVIDERS`, `MODEL_TIERS`, `providerInfo`, `knownModels`,
  `DEFAULT_MODELS`, `COPILOT_AUTO`, `COPILOT_INSTALL_URL`, `LOCAL_SERVERS`, `DEFAULT_LOCAL_URL`,
  `localServerOf`, `COMPATIBLE_EXAMPLES`, `inputBudget`, `formatPrice(model, language)`
  (`0,10 $ / 0,50 $`, `$0.10 / $0.50`);
- masking, read the same way as the crate: `redact`, `maskValues`, `createRedactor`,
  `urlCredentials`, `MASK`, `MIN_LENGTH`;
- reading replies (from Gitsune `src/lib/assist.ts`): `withoutThinking`, `withoutFence`,
  `promptLanguage`;
- conversation: `emptyReply`, `applyEvent` (reply built along the stream, without modifying the
  old one), `pendingToolCalls`, `replyMessage`, `toolResultsMessage`, `userMessage`,
  `messageText`.

### `@bestiaire/ef`

From Datanuki (`src/lib/edmx/`, `src/lib/efcore/`, `tools/`, 1ceb776; decision 19 of Baku's
ADR 0018); dependency `@xmldom/xmldom` ^0.9.12 (MIT, peer) and `@bestiaire/diagram` (scale of the
designer's diagrams). No translated text: changes, notes and errors are codes.

- **Neutral schema model** (`schema.ts`), which each application fills with its own types:
  `DbProvider` (`sqlite`, `postgres`, `sql-server`, `oracle`, `mysql`, `mariadb`, `duckdb`,
  `salesforce`; `DB_PROVIDERS`), `DbColumn` (`name`, `dataType` as written by the database,
  `nullable`, `primaryKey`, `default`, `autoIncrement`, `comment`), `DbTable` (`schema`, `name`,
  `kind`: `table` / `view`, `columns`), `DbRelation` (foreign key: `name`, `schema`, `table`,
  `columns`, `refSchema`, `refTable`, `refColumns`), `DbRoutine` (`kind`: `function` /
  `procedure`, `parameters`: `DbRoutineParameter` with `DbParameterMode`, `returns`, `columns` of
  the returned rows). Datanuki: same shapes as `ColumnInfo`, `Relation`, `RoutineParameter` and
  `Provider` of its engine.
- **EF 6 (EDMX v3)**: `generateEdmx(tables, relations, options, positions, routines)`, `updateEdmx`
  (like Visual Studio's "Update Model from Database": the storage model is regenerated, only the
  differences are carried over to the conceptual model, renames kept; `target` / `mirror` for a
  designer diagram), readers `edmxTables`, `edmxRoutines`, `edmxOptions`, `edmxSummary` (compact
  text for the AI features), `designerDiagrams` and `edmxDiagram` (in the EDMX or its
  `.edmx.diagram` file, positions at the `DESIGNER_SCALE` scale); `EdmxChange` / `EdmxChangeKind`
  describe each change. `EF_PROVIDERS`: ADO.NET provider and manifest token per database. Names and
  types: `identifier`, `singular`, `plural`, `unique`, `storeType`, `storeTypeFor` (names from
  Npgsql's manifest, `nvarchar(max)`), `conceptualType`, `isIdentity`, `keyColumns`. Refactoring of
  the conceptual model (`applyModelChanges`, `checkModelChange`, `MODEL_CHANGE_KINDS`,
  `parseModelChanges` for an AI reply): renames followed through references, mappings and diagrams.
  Official "EF 6.x DbContext Generator" T4 templates (`t4Templates`, `.tt` files from
  dotnet/ef6tools, MIT, imported with `?raw`: the application provides `vite/client`). Refused EDMX:
  `EdmxError` (`code`: `edmxUnreadable`, detail from the parser's message, `edmxNotV3`,
  `edmxIncomplete`), in the suite's `{ code, subject?, detail? }` error form.
- **EF Core**: `scaffoldEfCore(tables, relations, routines, options)` writes what
  `dotnet ef dbcontext scaffold` would produce (one class per table or view, context in Fluent API,
  keyless views, navigations named after the foreign keys, `HasPrincipalKey`), plus functions and
  procedures as methods of the context (interpolated queries, therefore parameterised);
  `EfCoreFile`, `EfCoreNote` (`EfCoreNoteKind`), `EFCORE_PROVIDERS` (NuGet package and `Use…`
  method). CLR types per database: `clrType`, `propertyType`; C# identifiers: `csIdentifier`,
  `pascal`, `csString`. The `/// <summary>` comment of the methods for functions and procedures
  stays in French (generated code, as in Datanuki).
- SQL names (from Datanuki `src/lib/sql/ident.ts`): `quoteIdent`, `qualifiedName`, `isReserved`.

**Validation by Entity Framework** (.NET 8 SDK, locally; no job in the kit's CI): after a change to
the EDMX or the EF Core code, from the repository root,

```sh
BESTIAIRE_EDMX_SAMPLES=/tmp/edmx BESTIAIRE_EFCORE_SAMPLES=/tmp/efcore npm run kit:test -- packages/ef
dotnet run --project tools/edmx-check -- /tmp/edmx/*.edmx
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/sqlserver -- sql-server
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/postgres -- postgres
dotnet run --project tools/efcore-check -p:Generated=/tmp/efcore/mysql -- mysql
```

(`tools/*/README.md`: a provider's types, running on a real PostgreSQL database.)

### `@bestiaire/diagram`

No dependency. Entity-relationship diagrams, pure functions from Datanuki (`src/lib/diagram/`, stack
from `src/store/diagramHistory.ts`, 1ceb776):

- dimensions and layout: `NODE_WIDTH`, `HEADER_HEIGHT`, `ROW_HEIGHT`, `MAX_ROWS`, `nodeHeight`,
  `shownHeight`, `rowCenter`, `autoLayout(nodes, edges)` (columns by the longest foreign key path,
  barycentre of the parents, a column that is too tall is split), `relationPath` (curve from one
  column to another, loop on the right), `bounds`;
- `align(boxes, alignment)` / `canAlign` / `ALIGNMENTS` (edges, centres, distribution);
- `diagramSvg(nodes, edges, palette, icons, measure)`: standalone SVG image (crow's feet), already
  resolved colours passed by the application (`ExportPalette`), `ellipsize`;
- `validationIssues` (differences between an EDMX diagram and the database, in reading order) and
  `centeredView`;
- `mergeEdmxNodes` (tables of a diagram mirroring an EDMX: positions kept, new tables at their
  designer position) and `diagramEntries` (diagrams grouped by EDMX);
- undo / redo stack without a store: `recordStep`, `undoStep`, `redoStep`, `mapSteps`,
  `emptyStacks`, `HISTORY_LIMIT` (the application keeps the stacks wherever it wants);
- `DiagramNode` (`schema`, `name`, `kind`, `x`, `y`).

**Next step: the entity-relationship canvas without a store.** Planned by Baku's ADR 0018, not
extracted yet: Datanuki's view (`DiagramView.tsx`, `DiagramNodeView.tsx`, `NodeBody.tsx`) still reads
its stores (sessions, diagrams, schema events, dragging from the tree). It will take:

- a controlled `<ErCanvas>` component: tables (`DiagramNode` + displayed columns), relations,
  selection, view (`View`) and positions as props; moving, rectangle selection, multiple selection,
  drawing a relation by dragging a column, deletion, context menus rendered by callbacks;
- texts (titles, tooltips, "+ n columns") and icons passed by the application, colours through the
  theme's CSS variables (`diagram.css` sheet under a root class, like `log-render.css`);
- Baku's view infrastructure: panning and zooming, drawing only the visible tables, keyboard from
  one table to another, accessible list view, `@dagrejs/dagre` in a worker (peer dependency to add,
  MIT);
- shortcuts and history stay with the application (`recordStep` at the end of a move); peer
  dependency `react`, tests of the calculation functions (rectangle geometry, target of a drop) like
  the other packages;
- Datanuki connected to this canvas without changing its behaviour (it then gains Baku's keyboard
  support and list view), Baku for class (#54) and EF diagrams.

### `@bestiaire/terminal`

Emulator of the Terminal panel (Datanuki issue #112), with the `bestiaire-terminal` crate on the
engine side; peer dependencies `@xterm/xterm`, `@xterm/addon-fit`, `@xterm/addon-webgl` (loaded on
demand) and `react`.

- `TerminalView`: an xterm.js kept **outside React** (output keeps arriving when the tab is hidden,
  the history survives unmounting); `attach(host)` / `detach()`, `fit()` (nothing while hidden),
  `write(bytes)`, `onInput` (bytes to write to the program), `onResize`, `onTitle`, `setTheme`,
  `setFont`, `setRenderer('webgl' | 'dom')` (DOM for the light display; WebGL falls back to the DOM
  if it loses its context), `dispose()`.
- `<TerminalHost view autoFocus>`: attaches it to the screen and fits it at every size change
  (`ResizeObserver`, one measurement per frame).
- Keys (`keyAction`, tested): macOS ⌘C (with a selection) / ⌘V, the other ⌘ go to the application;
  elsewhere Ctrl+Shift+C, Ctrl+C with a selection (otherwise interrupt), Ctrl+Shift+V, Shift+Insert,
  Ctrl+V on Windows. `appShortcut`: application shortcuts never sent to the program. Pasting is left
  to the browser (xterm.js's bracketed paste).
- Colours (`terminalTheme`, `readTerminalTheme`, tested): variables **`--terminal-background`,
  `--terminal-foreground`, `--terminal-cursor`, `--terminal-selection`,
  `--terminal-selection-inactive`, `--terminal-scrollbar`, `--terminal-scrollbar-hover`,
  `--terminal-black` … `--terminal-bright-white`**, otherwise `--bg`, `--text`, `--accent`,
  `--accent-soft`, `--bg-hover`, `--border`, `--border-strong`, `--ansi-*`; read the theme again when
  the palette changes.
- `terminal.css` (everything under `.bl-terminal`) and `@xterm/xterm/css/xterm.css`, to be imported by
  the application. CSP: `style-src 'unsafe-inline'` (xterm.js styles).

### `@bestiaire/seasons`

Datanuki's holiday theme (6a39788: `lib/festive.ts`, `components/Snowfall.tsx`), made dynamic: the
occasion changes with the date, like "doodles". Peer dependency `react`. No settings, no text, no
colour: the application keeps its settings, translates the names of the occasions and the greetings,
and gives its colours in its theme.

- Calendar (`calendar.ts`, tested, always in local time): `occasionOn(date, options)` → `christmas`
  (1 to 29 December), `newYear` (30 December to 2 January), `easter` (Palm Sunday to Easter Monday),
  otherwise the astronomical season `winter` / `spring` / `summer` / `autumn` (Meeus equinoxes and
  solstices, to within a minute, `solsticesAndEquinoxes`). Options: `hemisphere` (`south` reverses
  the seasons) and `calendar` (`orthodox`: Julian Easter, Christmas on 7 January). `greetingOn`: the
  day's greeting (24 to 26 December, 31 December and 1 January, Easter Sunday and Monday, first day
  of each season); `dayKey` to show it only once a day; `msUntilTomorrow` to change occasion at
  midnight.
- `<SeasonalSky occasion palette onBurst>`: canvas above the application (below modal windows:
  `--season-sky-z`, 450 by default), 30 frames per second, stopped when the window is hidden. Snow
  and settled snow (Christmas, winter), confetti and fireworks (New Year), petals (Easter, spring),
  fireflies (summer), leaves (autumn); the mouse pushes them aside; a rare passer-by (every 6 to 14
  minutes): sleigh, rabbit, butterfly, shooting star, migrating birds. Konami code: a ten-second
  burst and a passer-by, `onBurst` to announce it. Logic in `sky.ts` (tested). **Mount only if
  animations are allowed** (application setting, `prefers-reduced-motion`, light display).
- `<SeasonalAccessory occasion>`: the logo's accessory (Santa hat, party hat, rabbit ears, woolly hat,
  flower crown, straw hat, beret), in a `.seasonal-logo` container that also holds the logo; position
  and tilt through `--season-accessory-width`, `-left`, `-top`, `-rotate`. Shapes alone in
  `ACCESSORIES` (SVG paths, `new Path2D(d)` to draw a window icon). `logoClick` (five quick clicks) to
  put it on or take it off.
- Colours, theme variables: sky **`--season-particle-1` to `-3`** (otherwise `--text`),
  **`--season-ridge`**, **`--season-passer`** (otherwise `--text-muted`), **`--season-glow`**
  (otherwise `--accent`); accessories **`--season-<tone>`** for each tone of `ACCESSORY_TONES`
  (`red`, `fur`, `gold`, `party`, `pink`, `wool`, `wool-band`, `petal`, `petal-heart`, `leaf`,
  `straw`, `straw-shade`, `ribbon`, `beret`, `beret-band`, `leaf-warm`, `leaf-gold`),
  **`--season-shadow`**. Read the sky again when the palette changes (`palette`).
- `seasons.css` to be imported by the application (`.seasonal-sky`, `.seasonal-logo`,
  `.seasonal-accessory`, the accessory's entrance under `[data-motion='on']`).

### `@bestiaire/log-render`

From Loginu (`src/lib/syntax.ts`, `spans.ts`, `text.ts`, levels of `rules.ts`, `SyntaxText.tsx`,
0239938); dependencies `react` and `@tanstack/react-virtual` (peers).

- Pure functions: `highlightSyntax` / `syntaxSegments` (JSON, call stacks, levels…), `findLocations`
  (`file:line[:column]`, `file(line,column)`, .NET's `:line N`, `File "x.py", line N`),
  `ansiToSpans` / `stripAnsi` (read the same way as the engine), `normalizeLevel` / `levelTone`,
  `splitHighlights`, `formatBytes` / `formatDuration` / `formatOffset` (translated units and language
  passed by the application), span durations; `BUILTIN_PROFILES`, `BUILD_PROFILES`, `LEVEL_NAMES`
  (copy of the engine's).
- Stateless components: `<SyntaxText text ranges enabled onPathClick>` (`syn-*` classes, `<mark>` for
  search results; without `onPathClick`, rendered exactly like Loginu's) and
  `<LogLines rows onPathClick rowHeight syntax follow label>` (virtualised lines, ANSI or syntax
  colours, tint by level, locations that can be activated with the mouse and the keyboard; without
  `follow`, the line at the top of the screen stays there when lines disappear at the start of a
  bounded output, found again by identity with `shiftedIndex`). Other links (`TextLink`: issue keys,
  `#12` references, found by the application): `<SyntaxText links onLinkClick>` and
  `<LogLines findLinks onLinkClick>`, rendered like the locations (`.log-path.log-link`), never over
  one of them (`freeLinks`).
- `log-render.css`, to be imported by the application (submodule path): everything is under
  `.bl-log`, only theme variables (`--text`, `--text-muted`, `--error`, `--warn`, `--info`,
  `--debug`, optional `--syn-*`, `--ansi-black` … `--ansi-bright-white`).
- **Flame graph** (from Loginu `src/lib/flame.ts`, `components/FlameGraph.tsx` and the call tree of
  `ProfilePanel.tsx`, 5b783b6):
  - pure functions of `flame.ts`: contract types (`FlameNode`, `FlameProfile`, `EndpointStats`,
    `SpanRef`, `FlameMode`), `flameFromSamples` / `flameFromSpans` (same rule as
    `bestiaire_logparse::flame`, for demo engines), `splitStack`, layout
    `flameLayout(root, focus, minWidth)` → `FlameRect`, `nodeAt`, `hottestPath`, `matchedShare`,
    `nameMatches`, paths by names that survive updates (`pathNames`, `resolveNames`), `groupOf`
    (service or namespace), `serviceColor`, `operationClass`;
  - `<FlameGraph root focus onFocus search color format centiles labels locale>`: rectangles as
    buttons (click or Enter: zoom, on the zoomed node: go up), tooltip on hover, search; `color`:
    `operation` (spans) or `service`;
  - `<CallTree root spans search format onFocus labels locale className>`: the graph's **keyboard and
    table alternative** (sorting by column, branches unfolded by a button, `aria-expanded`, costliest
    path unfolded on opening);
  - texts passed through `labels` (`FlameLabels`: `all`, `total`, `self`, `calls`, `samples`,
    `errors`, `name`, `expand`, `collapse`), values formatted by `format`: no hard-coded text and no
    application store;
  - `flame.css`, to be imported by the application (submodule path), everything under `.bl-flame`.
    Colours: theme variables **`--flame-1` … `--flame-6`** (groups: services of the spans, namespaces
    of the stacks, `FLAME_COLORS`) and **`--flame-http`, `--flame-db`, `--flame-rpc`,
    `--flame-messaging`, `--flame-internal`** (operation types), to be defined in the application's
    `themes.css` for each palette (high contrast included), plus the common tokens (`--bg`,
    `--bg-elev`, `--bg-elev-2`, `--bg-hover`, `--text`, `--text-muted`, `--accent`, `--error`,
    `--border`, `--border-strong`, `--shadow`, `--radius`, `--radius-sm`, `--font-log`, optional
    `--ease`). Animations are turned off by "reduce motion".

Checks:

```sh
npx prettier --check packages && npx eslint packages && npm run kit:typecheck && npm run kit:test
```

## Using the kit in an application

### Submodule

```sh
git submodule add https://github.com/MrBiggleux/bestiaire.git vendor/bestiaire
git -C vendor/bestiaire checkout kit-v0.1.0   # or a specific commit
git add .gitmodules vendor/bestiaire
git commit -m "build(kit): vendor/bestiaire submodule (kit-v0.1.0)"
```

After a clone: `git submodule update --init` (or `git clone --recurse-submodules`).

### Rust

The submodule has its own Cargo workspace: exclude it from the application's, otherwise Cargo refuses
("member of the wrong workspace") or doesn't inherit the `workspace = true` fields.

```toml
# The application's Cargo.toml
[workspace]
members = ["crates/*", "src-tauri"]
exclude = ["vendor"]

[workspace.dependencies]
bestiaire-net = { path = "vendor/bestiaire/crates/bestiaire-net" }
bestiaire-secrets = { path = "vendor/bestiaire/crates/bestiaire-secrets" }
```

```toml
# src-tauri/Cargo.toml
[dependencies]
bestiaire-net.workspace = true
bestiaire-secrets.workspace = true
```

The application's `cargo fmt --all --check` also checks these crates, with the kit's `rustfmt.toml`:
only reformat them here. `cargo clippy --workspace` doesn't analyse them (they are not members): that
is the job of the kit's CI.

### Slint kit (`bestiaire-slint`)

For native applications (Rust + Slint, no webview, like Vigil): the same components, theme and icons,
without copying any `.slint`.

**Slint's licence.** Slint is offered under GPL-3.0 or under its free licence ("Royalty-free") for
desktop applications. A public application under GPL-3.0 can take the first; an application that is
private or under another licence takes the second, which asks for an attribution (the `AboutSlint`
widget in the application, or "Made with Slint" on its page: check the terms of the licence in force).
The kit itself is under MPL-2.0 and imposes nothing more.

**Plugging in the library.** A `path` dependency (build and normal), then in `build.rs`:

```toml
# The application's Cargo.toml
[dependencies]
bestiaire-slint = { path = "vendor/bestiaire/crates/bestiaire-slint" }
[build-dependencies]
bestiaire-slint = { path = "vendor/bestiaire/crates/bestiaire-slint" }
slint-build = "1.18"
```

```rust
// build.rs
let config = slint_build::CompilerConfiguration::new().with_library_paths(bestiaire_slint::library_paths());
slint_build::compile_with_config("ui/app.slint", config).unwrap();
```

```slint
import { Theme, Icons, Card, Button, ButtonKind } from "@bestiaire/kit.slint";
```

The kit follows the application's version of Slint (1.18 here): it doesn't pin it.

**Components** (`ui/kit/`, all re-exported by `ui/kit.slint`):

| File                                              | Components                                                                                                                                                                 |
| ------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `button.slint`                                    | `Button` (`ButtonKind`: plain, primary, danger, danger-ghost, ghost, link, mini, mini-danger, ai), `IconButton`                                                            |
| `card.slint`                                      | `Card` (`masked`: content that touches the edges follows the rounding; `surface`: the background), `Panel` (rounded background of any height), `SectionTitle`, `CardTitle` |
| `chip.slint`                                      | `StatusChip`, `Pill`, `Count`, `Badge`, `FilterChip`, `Tag`                                                                                                                |
| `banner.slint`                                    | `Banner`, `Notice`, `Spinner`                                                                                                                                              |
| `facts.slint`                                     | `Fact`, `KeyValue`, `FactGrid` (`FactItem`)                                                                                                                                |
| `shape.slint`                                     | `CornerMask`, `RoundedFill`, `AccentBar`, `AccentCallout`, `BarPiece`, `SegmentBar` (`BarSeg`)                                                                             |
| `fill-bar.slint`, `orb.slint`                     | `FillBar`, `StatusOrb`                                                                                                                                                     |
| `line-chart.slint`                                | `LineChart` (`ChartSeries`, `ChartBand`, `XTick`), paths computed by `bestiaire_slint::chart`                                                                              |
| `info-tip.slint`                                  | `InfoTip`, `Tip` (global), `TipLayer`                                                                                                                                      |
| `modal.slint`                                     | `Modal` (confirmation), `Dialog` (resizable window, maximise, close)                                                                                                       |
| `search.slint`, `select.slint`, `segmented.slint` | `SearchBox`, `TextField`, `Select`, `Segmented`                                                                                                                            |
| `toggle.slint`, `checkbox.slint`                  | `Toggle`, `ToggleRow`, `CheckBox`                                                                                                                                          |
| `icon.slint`, `focus.slint`                       | `Icon` (tint), `Kbd`, `FocusRing`                                                                                                                                          |

**Texts.** The kit contains none: labels, help and tooltips come in through the properties, translated
by the application (`@tr`). Symbols are icons, never characters: many fonts lack ✕, □ or ❚, which then
show as a square or not at all (Vigil on Windows).

**Theme.** `Theme` (global) holds the dark and light tokens under the same names (backgrounds,
surfaces, borders, texts, states `calm` / `busy` / `hot` / `info`, chart series, radii). `Theme.dark`
follows the system; the application can force it. Each application sets its accent and its gradient
without copying the kit, like the website's `[data-app]` (`--app-1` / `--app-2`):

```slint
export component AppWindow inherits Window {
    init => {
        Theme.accent-dark = #f0663b;   // accent in the dark theme
        Theme.accent-light = #9e2416;  // accent in the light theme
        Theme.app-1 = #f0663b;         // the application's gradient (logo, headers)
        Theme.app-2 = #9e2416;
    }
}
```

Colours specific to an application (measures, categories) stay with it, in its own global (Vigil:
`VigilTheme`).

**Icons.** `Icons` (global): single-colour 24 × 24 line icons, from Vigil (`check`, `chevron`,
`chevron-down`, `chevron-up`, `close`, `external`, `info`, `maximize`, `plus`, `restore`, `search`,
`settings`, `sliders`,
`sparkle`, `shield`, `calendar`, `bulb`), tinted by
`Icon { source: Icons.search; tint: Theme.text-3; }`. Icons specific to an application (navigation,
categories) stay with it.

**Pitfalls of the software renderer.** Slint's software renderer (the default, without a GPU: virtual
machines, remote desktops) has limits that caused real defects. Rules:

1. _Whole-number path coordinates._ Slint writes the decimal numbers of a `Path { commands: "…" }`
   composed in Slint in the display language: in French "4.06" becomes "4,06", the path is invalid and
   nothing is shown (invisible accents, missing loading wheel, in French only). Compute in rounded
   hundredths of a pixel (`Math.round(x / 1px * 100)`) with a `viewbox` at the same scale. Paths
   written by Rust (`bestiaire_slint::chart`) always use the point.
2. _No `clip: true` for rounding._ It clips to the square box, not to `border-radius`: whatever touches
   the edge of a rounded card (mini chart, bar) sticks out at the corners. Use
   `Card { masked: true; }` or `CornerMask` as the last child.
3. _No rounded gradient._ A `background: @linear-gradient(…)` with `border-radius` stays square. Use
   `RoundedFill` (gradient in the middle, ends as paths). A radial gradient that is transparent at the
   inscribed circle draws a crisp disc (see `StatusOrb`).
4. _No gradient on a path._ A flat tint, possibly with a veil on top.
5. _No image rotation._ Two images (chevrons) or an arc drawn in steps (`Spinner`).
6. _Tooltips through `TipLayer`._ Drawn inside a card, a bubble is cut by the card and hidden by its
   neighbours: `InfoTip` hands the text to the `Tip` global, and a single `TipLayer`, last in the
   window, draws it above everything, within the window.
7. _One component per pattern._ Accent on the left of a rounded box: `AccentBar` / `AccentCallout`
   (never a narrow `Rectangle`); fact tiles: `FactGrid` (equal columns and heights); stacked or
   progress bar: `SegmentBar` / `BarPiece` / `FillBar` (rounded ends, gaps). Joints between paths and
   rectangle overlap by one pixel for opaque colours (otherwise anti-aliasing leaves a light line).
8. _Text that wraps inside an inline `if` or `for`:_ it doesn't make its container grow; turn it into
   a component (see `card.slint`).
9. _Cost of animations._ Without a GPU, each frame redraws the affected area: animate only on change
   (bars), place what is animated by hand (outside the layout), and no endless animation at rest.
10. _No large rounded rectangle._ A rectangle with `border-radius` taller than about 32,000 physical
    pixels makes Slint panic (`Overflow` in `draw_rounded_rectangle_line`) as soon as it is partly
    visible: 16,000 px on a Retina screen, less than 11,000 at 300%. A card holding a long list gets
    there quickly (Vigil crash on macOS, then on Windows). It happens even when the rectangle is
    transparent and has no border. `Card` and `Panel` only round two small bands and draw a straight
    middle, in pieces of 8,000 px (`tests/grandes_cartes.rs` draws a 44,000 px card): any rounded background that can grow with a list is a `Panel` (or a `Card`),
    never a rounded `Rectangle`.
11. _Always a `y` (or an `x`) on elements placed by hand._ Without a position, Slint centres an element
    in its parent: a band that should stick to the top (`height` alone) is drawn in the middle. It
    happened to the top band of `Panel`: the top of every card was missing and a translucent rounded
    band appeared in the middle (Vigil). Write `y: 0;`.

**Checks.** `cargo test -p bestiaire-slint` compiles the gallery, hence every component, with Slint's
interpreter (no error or warning allowed), and tests the paths. Screenshot:
`cargo run -p bestiaire-slint --example galerie` (on Linux without a screen: Xvfb).

### TypeScript (Vite, Vitest)

```ts
// The application's vite.config.ts
import { fileURLToPath } from 'node:url';

const kit = fileURLToPath(new URL('./vendor/bestiaire/packages', import.meta.url));

export default defineConfig({
  resolve: {
    alias: [{ find: /^@bestiaire\/([^/]+)$/, replacement: `${kit}/$1/src/index.ts` }],
    // A single copy of React, the application's.
    dedupe: ['react', 'react-dom'],
  },
  // …
});
```

```jsonc
// The application's tsconfig.app.json
{
  "compilerOptions": {
    "paths": { "@bestiaire/*": ["./vendor/bestiaire/packages/*/src/index.ts"] },
  },
}
```

The application's ESLint, Prettier and tests ignore `vendor/` (the submodule also contains the
website): add `vendor` to ESLint's `ignores` and to `.prettierignore`.

### AI layer (`bestiaire-ai`, `@bestiaire/ai`)

Each application keeps its instructions (`*_prompt`), its Tauri commands, its texts and its settings;
the rest comes from the kit. Application state:

```rust
// src-tauri: in place of AiState { jobs, http, local_http } (and keystore.rs)
let client = bestiaire_ai::AiClient::new(AppIdentity::new("Loginu", env!("CARGO_PKG_VERSION")))?;
let ai = bestiaire_ai::Ai::new(client, Arc::new(KeyringStore::new("loginu")))
    .with_policy(bestiaire_ai::Policy::from_env("LOGINU_AI"));
```

| Current call (Gitsune, Loginu, Makeneko, Inkoi)                           | Kit                                                                       |
| ------------------------------------------------------------------------- | ------------------------------------------------------------------------- |
| `ai::Prompt { system, user, max_tokens, effort: "low" }`                  | `Prompt { …, effort: Effort::Low }` or `Prompt::new(s, u).effort(…)`      |
| `AiOptions { provider, model, endpoint, language }` (Loginu, Makeneko)    | `bestiaire_ai::AiOptions` (`options.target`, `options.language()`)        |
| `ai_stream(app, state, options, &prompt, op_id)`                          | `ai.complete(&op_id, &options.target, &prompt, emit)`                     |
| `ai::complete` / `complete_local` / `copilot::complete` (dispatching)     | `AiClient::stream` / `complete` (a single call)                           |
| `AiJobs::run`, `ai_cancel` → `jobs.cancel(op_id)`                         | `ai.cancel(op_id)` (or `AiJobs`, `Cancel` instead of `AtomicBool`)        |
| `ai_status` (keys present)                                                | `ai.key_status()` → `KeyStatus` (same fields as `AiStatus`)               |
| `set_ai_key(provider, key)`                                               | `ai.set_key(provider, key.as_deref())`                                    |
| `ai_check(provider, key)` → `check_key`                                   | `ai.check(provider, key).await`                                           |
| `ai_local_models(endpoint, provider, key)` → `local_models`               | `ai.models(&Target { provider, endpoint, .. }, key).await`                |
| `policy()`, `permitted` / `allowed` (Loginu, Makeneko)                    | `Policy::from_env`, `policy.check(provider)` (done by `Ai`)               |
| `copilot_status`, `copilot_login(on_code)`, `copilot_login_cancel`        | `copilot::status()`, `copilot::login(on_code)`, `copilot::cancel_login()` |
| `Provider::patch_budget()` / `budget()` / `input_budget()`                | `Provider::input_budget()`                                                |
| `ai::install_tls()`, `local_client()`                                     | nothing any more (`bestiaire-net` clients)                                |
| `bounded`, `tail`, `bounded_lines`, `os_name`, `LOG_RULES` (masking)      | `prompt::bounded`, `tail`, `bounded_lines`, `os_name`, `MASK_RULE`        |
| `redact` from `src/lib/redact.ts` (Loginu), `Macros::mask` (Makeneko)     | `redact`, `createRedactor` (TS); `redact`, `Redactor` (Rust)              |
| `KEYED_SERVICES[p].models` / `.keysUrl` / `.keyPlaceholder` (`assist.ts`) | `knownModels(p)`, `providerInfo(p).keysUrl` / `.keyPlaceholder`           |
| `LOCAL_SERVERS`, `DEFAULT_MODELS`, `localServerOf`, `price` of a model    | same names in `@bestiaire/ai`; price: `formatPrice(model, language)`      |
| `withoutThinking`, `withoutFence`, `promptLanguage`                       | `@bestiaire/ai`                                                           |

Transcription of a sound by the provider (Inkoi, voice notes): `ai.transcribe(op_id, &target,
&Audio { bytes, file_name, mime }, model, language)` → `Option<Transcription>` (`None`: cancelled by
`ai.cancel(op_id)`), sentences timestamped in milliseconds (`verbose_json` of the
`audio/transcriptions` API, language returned as an ISO code). OpenAI, local model and compatible
endpoint only (`Provider::transcribes`, `transcribes()` in TS); elsewhere, `invalidInput` with subject
`audio`. An empty sound or one over 25 MB (`MAX_AUDIO`): `invalidInput` with subject `audioSize`,
before anything is sent. The form is sent once, without retry. No new error code.

Errors: the application converts `bestiaire_ai::Error` into its own (`code.as_str()` for the
translation key) or returns it as is; add the codes missing from its translations (`AI_ERROR_CODES`
makes it possible to check them). Renamed codes: `providerApi` → `aiProvider`, `commandFailed` →
`processFailed`, `task` → `internal`, `aiTimeout` / `aiNetwork` (Loginu) → `timeout` / `network`.

By application:

- **Gitsune**: `src-tauri/src/ai.rs` only keeps its instructions (commit, explanations, PR review,
  conflicts, assistant files, hooks); `copilot.rs` removed; in `commands.rs`, `ai_stream`, `ai_key`,
  `ai_status`, `set_ai_key`, `ai_check`, `ai_local_models`, `copilot_*` go through `Ai` (secrets: its
  current `SecretStore`). Visible differences: retries on 429 / 529 before showing `aiBusy`,
  `aiContextExceeded` and `aiModelMissing` also for Claude, OpenAI and Gemini, subject of local errors =
  host of the address (instead of "modèle local", local model), cut stream reported.
  `src/lib/assist.ts` reads the kit's catalogue (prices formatted by `formatPrice`).
- **Loginu**: `ai.rs` (keeps `explain_prompt`, `filter_prompt`, `summary_prompt`), `copilot.rs`,
  `keystore.rs` (the `loginu` service becomes a `KeyringStore`), `assist.rs` reduced to the commands;
  `src/lib/redact.ts` replaced by `@bestiaire/ai` (same result, tested by the same cases). Differences:
  codes `aiTimeout` / `aiNetwork` → `timeout` / `network`, `promptLanguage` knows Serbian, Gitsune's
  provider order (Copilot after Gemini), no more `install_tls` (`ring`): `bestiaire-net`'s rustls.
- **Makeneko**: like Loginu (`ai.rs` keeps script, condition, failure, steps;
  `makeneko_core::keystore` → `KeyringStore`); `Secrets::mask` can go through `Redactor` (same length
  rule); subject of `aiDisabled`: `MAKENEKO_AI` without parentheses (translation text to adjust).
  Difference: the `local` rule also refuses the model list of a compatible endpoint. Copilot sign-in
  code: its `Channel` receives the `DeviceCode` from `copilot::login`.
- **Inkoi**: `crates/bestiaire-ai` removed, dependency on the submodule; `src-tauri/src/ai.rs` and
  `secrets.rs` go through `Ai` (workstation rule to be decided); in `error.rs`, the `match` on
  `bestiaire_ai::ErrorCode` follows the new codes (`AiProvider`, `ProcessFailed`, `Internal`,
  `AiDisabled`, `AiKeystore`, `InvalidInput`, `InvalidUrl`, `Blocked`). `src/lib/ai/providers.ts`
  replaced by the catalogue (names of the providers and ranges to translate in its language files).
- **Baku** (conversation panel, MrBiggleux/baku#58): `Ai::stream` with `Request` (`messages`, `tools`),
  `AiStreamChunk` event to the interface, `applyEvent` and `replyMessage` / `toolResultsMessage` for
  the conversation, `redact` / `createRedactor` before sending files.

### CI

The `bestiaire` repository is public: the application's CI reads the submodule without a token, whether
the application is public or private (the workflow's token is only used for the repository itself). The
`BESTIAIRE_TOKEN` secret can be removed from this step; it only remains useful if it is also used to
republish the website (write access, README.md, "Republishing when an application makes a release").

```yaml
- uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
  with:
    submodules: true
```

Add `vendor/**` (or `.gitmodules` and `vendor/bestiaire`) to the path filters of the Rust and interface
jobs: bumping the submodule must run the checks again.

## Versions

- Kit tags: `kit-vX.Y.Z` (`git tag kit-v0.2.0 && git push origin kit-v0.2.0`). **Never `v*`**: this
  prefix publishes the website (`publication.yml`).
- The `[workspace.package]` version (`Cargo.toml`) follows the tag.
- Incompatible change: a minor version while in 0.x, noted in the tag's message.

## Rule: fix here, then bump the submodule

A defect in the shared code is fixed **in this repository** (a PR, `kit` CI), never in an application's
`vendor/bestiaire`. Then, in each application that uses it:

```sh
git -C vendor/bestiaire fetch --tags
git -C vendor/bestiaire checkout kit-v0.2.0
git add vendor/bestiaire
git commit -m "build(kit): kit-v0.2.0"
```

To try a fix before it is published, work on a branch of the kit in the submodule, then open the PR
here; the application only points to commits on `main`.

## The kit's CI

`.github/workflows/kit.yml`, Linux only. For now, it only starts for a release of the kit (`kit-v*` tag)
or on demand from the Actions tab, and then checks everything. On PRs (`pull_request` block commented
out in the workflow), it only started for a PR ready for review (drafts are ignored), and only if the
files concerned had changed:

- **Rust crates** (`crates/**`, `Cargo.*`, `rust-toolchain.toml`, `rustfmt.toml`): fmt, clippy
  `-D warnings`, tests;
- **TypeScript packages** (`packages/**`, `package*.json`, ESLint, Prettier): format, lint, types,
  tests;
- **.NET library** (`dotnet/**`): `dotnet test dotnet/Bestiaire.Diagnostics.sln` (SDK 8 installed by
  `setup-dotnet`, but the runner's most recent SDK compiles).

Windows and macOS are checked by the applications' CI, which compile the kit with the submodule.
