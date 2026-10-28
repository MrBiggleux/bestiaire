import type { TextesApplications } from '../../data/applications';

/** App texts in English. */
export const applicationsEn: TextesApplications = {
  gitsune: {
    traduction: 'the fox',
    embleme: 'The kitsune-men, the fox mask worn at Japanese festivals.',
    categorie: 'Git client',
    accroche:
      'The elegant, fast Git client: the visual clarity of GitKraken, the efficiency of Fork.',
    description:
      'Gitsune brings history, staging, conflicts, pull requests and issues together in a fast interface, even on a repository with 50,000 commits. Git is built in: nothing else to install.',
    points: [
      {
        titre: 'Commit graph',
        texte:
          'Coloured by branch, with avatars, tags and stashes; virtualised to stay smooth across tens of thousands of commits.',
      },
      {
        titre: 'Hunk-by-hunk staging',
        texte:
          'File by file or hunk by hunk, inline or side-by-side diffs, a three-pane conflict resolution assistant.',
      },
      {
        titre: 'Pull requests and issues',
        texte:
          'Pull requests on GitHub, Azure DevOps and GitLab (reviews, CI checks); issues on Bitbucket too; drag-and-drop boards.',
      },
      {
        titre: 'Multiple accounts and SSH',
        texte:
          'One account per repository, tokens kept in the system keychain, ed25519 key generation.',
      },
      {
        titre: 'Signed, conventional commits',
        texte:
          'OpenPGP, SSH or X.509 signing; help writing Conventional Commits, protected branches.',
      },
      {
        titre: 'AI assistants',
        texte:
          'Instructions, skills and agents for Claude, Copilot, Codex or Cursor, edited and shared with the team.',
      },
    ],
    legendes: ['The commit graph and a commit’s details', 'Pull requests, including PR stacks'],
    presentation: [
      'Gitsune is for people who spend their days in Git: developers, release managers, teams juggling GitHub, Azure DevOps and GitLab. Each repository opens in its own tab, with its graph, branches and changes in view, and the home screen reminds you where you left off: what is still to commit, pull or push.',
      'Day to day, it saves you the back-and-forth: stage a single hunk rather than a whole file, resolve a conflict without an external editor, follow reviews and CI checks without opening the browser. Risky moves, such as deleting a protected branch or force-pushing to it, always ask for confirmation first.',
      'Fast and local: the Rust engine has Git built in, so there is nothing else to install, and the interface stays smooth on a repository with 50,000 commits. Tokens sleep in the system keychain. Polished themes, a command palette, built-in help in French, English and Serbian: a Git client you enjoy keeping open.',
    ],
    fonctions: [
      {
        titre: 'Your day at a glance',
        texte:
          'The home screen gathers pinned and recent repositories, with their branch, changed files and commits ahead or behind, next to your commit counts for the past week and month.',
        puces: [
          'Workspaces shown as their folder tree',
          'Chromium-style tabs with groups, colours and labels',
          'Day streak and a twelve-week activity map',
        ],
        legende:
          'The Gitsune home screen: commit statistics, pinned and recent repositories, a workspace.',
      },
      {
        titre: 'Precise history and diffs',
        texte:
          'Search for a commit by message, author or SHA, narrow the graph down to one branch, then open each changed file as a unified or side-by-side diff, with syntax highlighting and adjustable context.',
        puces: [
          'Linked issues and pull requests in the details',
          'Keyboard navigation between changes and files',
          'Repository statistics: authors, activity, working hours',
        ],
        legende:
          'A side-by-side file diff, next to the details of a signed commit and its linked issues.',
      },
      {
        titre: 'Carefully crafted commits',
        texte:
          'Stage a whole file or just some of its hunks, discard the ones that do not belong, then write a message checked against the repository’s convention before committing, or committing and pushing in one go.',
        puces: [
          'Conventional Commits type completed from the keyboard',
          'Spell checker in commit messages',
          'Amend, and OpenPGP, SSH or X.509 signing',
        ],
        legende: 'A changed file staged hunk by hunk, with a commit message flagged as compliant.',
      },
      {
        titre: 'Conflicts resolved in place',
        texte:
          'When a merge, rebase or cherry-pick stops, a banner says so and the assistant walks through the conflicts one by one: ours, theirs, both or the base, with a result you can still edit by hand.',
        puces: [
          'Continue, skip or abort the operation in progress',
          'Both versions, in either order',
          'File staged as soon as it is marked resolved',
        ],
        legende:
          'The resolution assistant for a conflicting merge, with both versions kept in the result.',
      },
      {
        titre: 'Your team’s issues and boards',
        texte:
          'Issues from GitHub, GitLab, Azure Boards and Bitbucket can be filtered, commented on and created without leaving Gitsune; cards on GitHub Projects, GitLab boards and Azure Boards move by drag and drop.',
        puces: [
          'Filters by state, labels and “assigned to me”',
          'Close as completed or not planned',
          'A branch created straight from an issue',
        ],
        legende:
          'The GitHub Projects board of a demo repository, with its Todo, In progress and Done columns.',
      },
    ],
  },
  datanuki: {
    traduction: 'the raccoon dog',
    embleme: 'A tanuki wearing the leaf it uses, in folk tales, to shapeshift.',
    categorie: 'Database client',
    accroche: 'The fast, elegant database client, the heir to SQL Developer.',
    description:
      'Seven engines behind one interface: SQL worksheets, execution plans, table design, diagrams and Entity Framework models. Passwords stay in the system keychain.',
    points: [
      {
        titre: 'Seven engines, one interface',
        texte:
          'SQL Server, PostgreSQL, Oracle, MySQL, MariaDB, SQLite and DuckDB, served by a Rust engine.',
      },
      {
        titre: 'SQL worksheets',
        texte:
          'Clause-aware completion, run the statement under the cursor, SQL*Plus commands, .sql files kept in their encoding.',
      },
      {
        titre: 'Execution plans',
        texte:
          'Normalised and analysed whatever the engine: costly operations stand out at a glance.',
      },
      {
        titre: 'Visual design',
        texte:
          'Tables, indexes, foreign keys, constraints and views; the script is generated in the database’s dialect.',
      },
      {
        titre: 'Diagrams',
        texte:
          'Relationships drawn with the mouse, alignment, export to PNG, SVG or a creation script.',
      },
      {
        titre: 'Entity Framework',
        texte: 'EDMX models (EF 6) updated without losing your renames, and EF Core code.',
      },
    ],
    legendes: [
      'The home page and connections',
      'A diagram of tables and their relationships',
      'The execution plan of a SQL Server query',
    ],
    presentation: [
      'Datanuki is for people who spend their days inside databases: developers, administrators, analysts. SQL Server at the office, PostgreSQL on a project, an old Oracle database to maintain, a DuckDB file for a quick analysis: everything opens in the same window, with the same gestures, without switching tools or habits.',
      'Day to day, it stays out of the way. Tabs and SQL worksheets come back at the next launch, right where you left them; connections are sorted into folders and colored, production in red; the results grid stays smooth on long lists. And passwords never leave the system keychain.',
      'Its spirit is that of SQL Developer, only lighter and more elegant. A Rust engine runs the queries, the polished interface wears Darcula, Nord, Solarized or its own colors, and its panels dock wherever you like, as in Visual Studio. It speaks French, English and Serbian.',
    ],
    fonctions: [
      {
        titre: 'An editor that reads queries',
        texte:
          'Autocompletion offers what makes sense where the cursor is: columns of the joined tables after WHERE or ON, those of the target table after UPDATE … SET, and tables after FROM or JOIN.',
        puces: [
          'Highlighting in the database’s own dialect',
          'Statement about to run highlighted beforehand',
          'Worksheets and tabs back at the next launch',
        ],
        legende:
          'A PostgreSQL worksheet: after WHERE, completion offers the columns of customers and orders, above the results of the previous query.',
      },
      {
        titre: 'Oracle scripts, SQL*Plus style',
        texte:
          'SQL*Plus scripts run as they are: PROMPT shows up in the console, substitution variables are asked for when they are missing, and scripts called with @file run one after another with their arguments.',
        puces: [
          'DEFINE, ACCEPT, VARIABLE and PRINT supported',
          'SPOOL output formatted by COLUMN and SET',
          'PL/SQL compilation errors with line and column',
        ],
        legende:
          'A SQL*Plus script on a demo Oracle database: the console shows the PROMPT lines, the rows read and the duration of each statement.',
      },
      {
        titre: 'Results and transactions under control',
        texte:
          'Each query keeps its own result tab, up to twenty, so you can return to a SELECT without running it again. In manual commit mode, a badge flags pending changes until Commit or Rollback.',
        puces: [
          'Excel (.xlsx) and CSV export, every row included',
          'Copy a value, a row, or as INSERT',
          'Asked what to do before closing or quitting',
        ],
        legende:
          'A demo PostgreSQL database in manual commit mode: two result tabs, the pending transaction badge and the export menu.',
      },
      {
        titre: 'Design without writing DDL',
        texte:
          'The design windows create or change tables and views: columns, indexes, foreign keys, CHECK constraints. The script is written in the database’s dialect, ready to run or to copy into the worksheet.',
        puces: [
          'Auto-increment translated for each database',
          'SQLite and DuckDB limits flagged in advance',
          'Functions and procedures run with their parameters',
        ],
        legende:
          'Editing the orders table: a column and an index added, with the generated PostgreSQL script right below.',
      },
      {
        titre: 'From schema to Entity Framework',
        texte:
          'Datanuki generates the Entity Framework 6 EDMX model with its T4 templates, or EF Core code just like dotnet ef dbcontext scaffold. Updating from the database keeps the renames made in Visual Studio.',
        puces: [
          'Functions and procedures as context methods',
          'Diagram created from an existing EDMX',
          'EDMX files validated by Entity Framework 6 itself',
        ],
        legende:
          'The Entity Framework window: generating an EDMX with three functions and procedures checked, plus the Visual Studio T4 templates.',
      },
    ],
  },
  loginu: {
    traduction: 'the dog',
    embleme: 'A detective shiba following the trail under its checked hat.',
    categorie: 'Log viewer',
    accroche: 'The log viewer that follows the trail: fast, live and multi-source.',
    description:
      'Loginu reads your files in place, even several gigabytes, recognises their format and shows new lines live. Several sources merge onto a single timeline.',
    points: [
      {
        titre: 'Really fast',
        texte: 'About 150 MB/s when loading, a search across 3 million lines in 0.2 s.',
      },
      {
        titre: 'Live',
        texte:
          'Only appended bytes are re-read; rotation and truncation detected, folders watched.',
      },
      {
        titre: 'Multi-source views',
        texte:
          'Files merged and sorted by time, a ±5 s filter around an event, correlation by identifier.',
      },
      {
        titre: 'Formats recognised',
        texte:
          'log4j, Serilog, NLog, JSON, journald, IIS, Kubernetes, syslog, SQL Server ERRORLOG…',
      },
      {
        titre: 'Filters and formatting',
        texte: 'Per-column filters, columns extracted by regex, conditional formatting, bookmarks.',
      },
      {
        titre: 'Profiles and traces',
        texte: 'Flame graphs of CPU profiles, HAR network traces and SQL plans in the same window.',
      },
    ],
    legendes: ['Two sources merged onto one timeline', 'An event’s details and its correlation'],
    presentation: [
      'Loginu is for people who spend their days in logs: developers, operations teams, support. Open a file, a folder or a stream received over the network, and everything shows up at once, even files of several gigabytes. The format is detected on its own, levels are harmonized, and new lines arrive while you read.',
      'Day to day, it spares you the juggling between terminals: files from several services merge onto one timeline, a request is followed from one service to the next by its identifier, and the same window shows OpenTelemetry traces, CPU profiles and SQL queries. Workspaces keep tabs and filters, ready to share with the team.',
      'Everything happens on your machine: a Rust engine, a polished interface, light, dark and high-contrast themes, shortcuts that follow each system. The AI assistants stay optional and are off by default. And when the team prefers a browser, the Loginu server publishes the same interface on a shared machine.',
    ],
    fonctions: [
      {
        titre: 'Filter, group, bookmark',
        texte:
          'Column filters, full-text or regex search with highlighting, grouping by logger, source or level: millions of lines shrink to what matters, and bookmarks, set like breakpoints, bring you straight back to them.',
        puces: [
          'Harmonized levels: INFO, Information and info together',
          'Columns extracted by regex, conditional formatting',
          'Colored, annotated bookmarks, saved in the workspace',
        ],
        legende:
          'Logs grouped by logger, the “user=” search highlighted and three bookmarks listed in the Bookmarks panel.',
      },
      {
        titre: 'Follow a request',
        texte:
          'Loginu links events from several files and services by their correlation identifier. With OpenTelemetry, the Trace panel unfolds the waterfall of a request: nested spans on a timeline, logs placed at their moment, the critical path highlighted.',
        puces: [
          '“Follow this identifier” filters every source',
          'Traces and logs received over OTLP/HTTP, one stream per service',
          'Zoom, hover for details, click to find the line',
        ],
        legende:
          'The Trace panel shows the waterfall of a GET api/cart request: three SQL queries on a timeline, critical path outlined.',
      },
      {
        titre: 'See where the time goes',
        texte:
          'The Profile panel adds up the spans of the chosen period, or the stacks of a CPU profile, into a flame graph and a call tree. The live .NET profiler attaches to an application without restarting it or needing administrator rights.',
        puces: [
          'speedscope, Chrome trace and .cpuprofile profiles recognized',
          'Total time, self time and call count',
          'Endpoints: mean, p50, p95 and error rate',
        ],
        legende:
          'The flame graph of a demo CPU profile: an API’s controllers, services and SQL calls, width proportional to time.',
      },
      {
        titre: 'From log to database',
        texte:
          'A SQL query found in a log, or sent by Entity Framework without changing the application, is shown formatted and highlighted. Loginu runs it on SQL Server, PostgreSQL or Oracle, parameters prefilled, and shows its execution plan.',
        puces: [
          'Changes rolled back by default (ROLLBACK)',
          'Estimated or actual plan, costliest operation flagged',
          'Datanuki connections offered, nothing to retype',
        ],
        legende:
          'The run dialog: query and parameter taken from the log, an actual PostgreSQL plan, the costliest operation marked with a flame.',
      },
      {
        titre: 'Optional AI assistants',
        texte:
          'Off by default, the AI assistants explain an event, turn a plain-language request into verified filters and analyze the errors of a view: summary, timeline, probable cause, leads, then your own questions.',
        puces: [
          'Claude, ChatGPT, Gemini, Copilot or a local model',
          'Secrets masked before sending, by default',
          'API keys kept in the system keychain',
        ],
        legende:
          'The AI analyses panel sums up the errors and warnings of a filtered view (a demo answer, no provider involved).',
      },
    ],
  },
  makeneko: {
    traduction: 'the cat',
    embleme: 'A maneki-neko, the lucky cat, with its golden bell.',
    categorie: 'Build automation',
    accroche: 'Build automation in the spirit of Visual Build Pro, with a command line for CI.',
    description:
      'Makeneko describes a build as a tree of steps, or a diagram, with macros, conditions and branches. The same project runs in the app and in Jenkins, Bamboo or Azure DevOps.',
    points: [
      {
        titre: 'Tree or diagram',
        texte:
          'Conditions, “Then” and “Else” branches, subroutines, loops and cleanup steps that always run.',
      },
      {
        titre: 'In parallel',
        texte:
          'Tests, CodeQL and SonarQube side by side, or in the background until a “Wait” step.',
      },
      {
        titre: 'Actions for the whole cycle',
        texte:
          'MSBuild, Visual Studio, .NET tests, Git, SVN, NuGet, npm, Docker, SQL Server, code signing…',
      },
      {
        titre: 'Deployment',
        texte: 'PsExec, WinRM, SSH, Web Deploy, Windows services, Robocopy, FTP and SFTP.',
      },
      {
        titre: 'Protected secrets',
        texte:
          'Encrypted vault, Keeper, 1Password, Azure Key Vault or AWS; never a secret value in a log.',
      },
      {
        titre: 'Continuous integration',
        texte:
          'Command line, import of Visual Build Pro projects and migration to native pipelines.',
      },
    ],
    legendes: [
      'The step tree and a running build',
      'The same build as a diagram',
      'Steps running in parallel',
    ],
    presentation: [
      'Makeneko is for people who ship desktop software and want a build they can read: compile, test, analyse, package, then deploy, one step at a time. Every step has a name, a condition and a failure behaviour, so you can see at a glance what is about to happen, and what just did.',
      'Day to day, you build the whole project or part of it, validate it before running, follow the output live and, when a step misbehaves, set a breakpoint to look closer. Cleanup steps always run, and every build leaves its own log.',
      'The spirit is still that of Visual Build Pro, whose .bld projects open directly, but on Windows, macOS and Linux, with a Rust engine shared by the app and the command line: the build you run on your machine is the same one Jenkins, Bamboo or Azure DevOps runs.',
    ],
    fonctions: [
      {
        titre: 'A debugger for builds',
        texte:
          'As in Visual Studio, a breakpoint pauses the build before a step, even before its condition is checked. You then move on step by step, stepping into a group, a subroutine or a nested project when needed.',
        puces: [
          'Call stack down to the current step',
          'Watches: visible macros, changed values in red',
          'Secrets stay masked, even when paused',
        ],
        legende:
          'A build paused on a breakpoint inside a loop: an arrow on the “Comparer” step, and the Watches tab where macros changed since the previous pause show in red.',
      },
      {
        titre: 'Macros everywhere',
        texte:
          'A value that changes is written once, as %NAME%, in any field, with its expanded value right in front of you. The % button opens a picker that searches by name or value, scope by scope.',
        puces: [
          'Five scopes, from temporary to system macros',
          'Categories carried over from Visual Build Pro',
          '$[ … ] expressions: dates, maths, JSONPath',
        ],
        legende:
          'The Macros tab of a project imported from Visual Build Pro: macros grouped by category, an empty secret to fill in, a $[ split(…) ] expression and effective values.',
      },
      {
        titre: 'Validate before you build',
        texte:
          'Without running anything, validation spots invalid identifiers, macro names and conditions, missing subroutines, then macros nobody provides and empty secrets. Everything shows up in the Problems panel.',
        puces: [
          'Compiler errors listed once, with their step',
          'Import notes to tick off as you fix them',
          'Prerequisites: programs, Windows, reachable machines',
        ],
        legende:
          'The Problems panel after a validation: an empty secret to fill in, and the notes from a Visual Build Pro import, ready to tick off.',
      },
      {
        titre: 'OpenAPI calls',
        texte:
          'The “API call” step reads the OpenAPI description of a REST API, GitHub’s included, and offers its operations in a list, with their parameters. JSON responses then feed macros, conditions and loops.',
        puces: [
          'Token, Basic or API key, from a secret macro',
          'Next pages merged, waits on rate limits',
          'Values extracted by JSONPath, JSON comparison',
        ],
        legende:
          'An “API call” step from the GitHub sample project: searching “repos/” among the documented operations, each with its method and summary.',
      },
      {
        titre: 'Towards native pipelines',
        texte:
          'A project becomes an Azure DevOps pipeline or a GitHub Actions workflow: each step turns into a native task when possible, otherwise a PowerShell script, and as a last resort a Makeneko call on the agent.',
        puces: [
          'Report: native, scripts, to redo, dedicated server',
          'VBScript translated into readable PowerShell',
          'A whole folder of .bld files at once',
        ],
        legende:
          'The migration assistant for Azure DevOps: agents chosen from the analysis, and a report that classifies each step and recommends a dedicated server.',
      },
    ],
  },
  snapitachi: {
    traduction: 'the weasel',
    embleme: 'An itachi bursting out of a selection in progress, paws on the frame.',
    categorie: 'Screen capture',
    accroche: 'Advanced screen capture, fast and elegant: the lightweight alternative to SnagIt.',
    description:
      'Snapitachi aims for instant capture, a complete annotation editor and a searchable library, without ever sending anything to the cloud. Work on the first version is under way.',
    points: [
      {
        titre: 'In a flash',
        texte: 'Under 150 ms from shortcut to selection, the capture straight in the clipboard.',
      },
      {
        titre: 'Every mode',
        texte:
          'Full screen, region, window, delayed or repeated capture, several screens with different DPI.',
      },
      {
        titre: 'Pixel-perfect',
        texte: 'Magnifier, live dimensions, colour picker and snapping to windows.',
      },
      {
        titre: 'Annotation editor',
        texte: 'Arrows, shapes, text, numbered steps, highlighter, cropping and blurring.',
      },
      {
        titre: 'Library',
        texte: 'All your captures indexed, with thumbnails and search by app, title and date.',
      },
      {
        titre: 'Nothing leaves',
        texte: 'The app makes no network requests: your captures stay with you.',
      },
    ],
    legendes: [],
    presentation: [
      'Snapitachi is for people who capture their screen all day long: for a ticket, some documentation, a tutorial or a mock-up review. The ambition of its first version fits in one sentence: one shortcut, a precise selection, and the image is already in the clipboard, ready to paste.',
      'Then everything is meant to stay within reach: an editor to add arrows, number or blur whatever needs it, and a library that keeps each capture with the app and the window it came from. Captures will be ordinary files, stored in the folder of your choice, never in a closed format.',
      'Snapitachi is in development, in the spirit of the suite: fast first, local always. It is designed to wait quietly in the notification area, using no CPU at rest and making no network requests at all. Windows, macOS and Linux X11 are fully targeted; on Wayland, a simpler mode is planned.',
    ],
    fonctions: [
      {
        titre: 'From shortcut to clipboard',
        texte:
          'The selection windows will be prepared in advance: the first version aims for under 150 ms between the shortcut and the selection, then under 50 ms for the captured region to reach the clipboard.',
        puces: [
          'Selection preloaded on every screen',
          'Per mode: copy, save or open the editor',
          'Time of each step in the advanced settings',
        ],
        legende: '',
      },
      {
        titre: 'Selection down to the pixel',
        texte:
          'Planned for the first version: on the frozen screen, you draw, move and adjust the region pixel by pixel with the arrow keys, helped by a magnifier, live dimensions and snapping to windows.',
        puces: [
          'Colour picker: HEX, RGB or HSL',
          'Window mode: hover, then one click',
          'Selections spanning several screens',
        ],
        legende: '',
      },
      {
        titre: 'Non-destructive annotations',
        texte:
          'The planned editor keeps the original image intact and saves annotations separately: you will be able to reopen a capture days later to move an arrow or fix some text, before exporting the final image.',
        puces: [
          'Numbered steps, renumbered automatically',
          'Blur and pixelation made permanent on export',
          'Export to a file or to the clipboard',
        ],
        legende: '',
      },
      {
        titre: 'Captures neatly filed',
        texte:
          'In the first version, each capture will be an ordinary file, named after your template and tagged with the app, the window title and the date. A local index, which can be rebuilt at any time, will find it in a few keystrokes.',
        puces: [
          'Name template: date, app, title, counter',
          'Metadata also written into the PNG file',
          'Full-text search, sorting and filters',
        ],
        legende: '',
      },
      {
        titre: 'Always within reach',
        texte:
          'Snapitachi is designed to wait in the notification area, with no window open: one global shortcut per mode, a delayed capture with a countdown, and a command line for scripts.',
        puces: [
          'Closing the window hides it, never quits',
          'Starts with the system, already hidden',
          'Wayland: basic mode through the portal',
        ],
        legende: '',
      },
    ],
  },
  galerisu: {
    traduction: 'the squirrel',
    embleme: 'A squirrel that gathers and stores its treasures, a photo print in its paws.',
    categorie: 'Photo management',
    accroche: 'The local-first photo manager: your photo library organised, found, protected.',
    description:
      'Galerisu imports, sorts and finds your photos, spots duplicates and encrypts sensitive images. Its PostgreSQL database is built in: nothing to install, and a portable version fits on a USB stick.',
    points: [
      {
        titre: 'Import and scan',
        texte:
          'Drag and drop or a recursive folder scan, processed in the background, WebP thumbnails.',
      },
      {
        titre: 'Duplicates and similar images',
        texte: 'Exact duplicates and visually close images, found and grouped.',
      },
      {
        titre: 'Automatic rules',
        texte:
          'Albums, people, tags or ratings assigned from the file name, with a preview before applying.',
      },
      {
        titre: 'People, albums, places',
        texte:
          'Aliases and portraits, albums, coloured tags, sites and geographic positions, ratings and favourites.',
      },
      {
        titre: 'Encryption and privacy',
        texte: 'Sensitive images encrypted, private gallery and privacy mode in one click.',
      },
      {
        titre: 'Nothing to install',
        texte:
          'Built-in PostgreSQL, portable version: settings, images and database in a single folder.',
      },
    ],
    legendes: [],
    presentation: [
      'Galerisu is for people whose photos pile up in endless folders: family memories, archives, images gathered over the years. It brings them together in a single library, sorts them by people, albums and tags, and helps you find the one you are looking for without digging through your disk.',
      'Sorting almost takes care of itself: rules read file names as soon as photos are imported, duplicates are spotted and copies merged without losing their details. Sensitive images can be made private and vanish from the screen in one click, so you can browse your photos without fearing a glance over your shoulder.',
      'Everything stays with you: the PostgreSQL database ships with the app and starts with it, with no server to install. The portable version carries images, database and settings in a single folder. As for the AI features, they exist but stay off until you turn them on, and a local model can power them.',
    ],
    fonctions: [
      {
        titre: 'Import without waiting',
        texte:
          'Drop images or point to a folder: Galerisu goes through all of it, subfolders included, in the background, and lets you keep working meanwhile. Each photo gets its WebP thumbnail and goes straight through your automatic rules.',
        puces: [
          'Progress shown, import can be cancelled anytime',
          'Files already in the library skipped on import',
          'JPEG, PNG, GIF, WebP, BMP and TIFF',
        ],
        legende: '',
      },
      {
        titre: 'Duplicates unmasked',
        texte:
          'Galerisu spots exact copies, then groups visually close images using a perceptual fingerprint. To merge, you pick the version to keep: it takes over the people, albums and tags of the copies being deleted.',
        puces: [
          'Similarity threshold set with a slider',
          'False positives stay ignored in later scans',
          'Duplicate people flagged as well',
        ],
        legende: '',
      },
      {
        titre: 'Rules that do the sorting',
        texte:
          'A rule links a file name pattern to actions: album, person, tag, site, rating, favourite or private image. It applies on every import, or in one click to existing photos, after a preview of what will change.',
        puces: [
          'Contains, starts with, ends with or regular expression',
          'Files view: the rules targeting each file',
          'Optional AI: one sentence, a draft rule',
        ],
        legende: '',
      },
      {
        titre: 'Find every photo',
        texte:
          'The gallery filters by person, album, tag, site, position or rating, and scrolls smoothly thanks to virtualised grids, even on a very large library. The full-screen viewer zooms and moves from one photo to the next with the keyboard.',
        puces: [
          'People with aliases, portrait and linked albums',
          'Multiple selection: tags, albums, people in bulk',
          'Random gallery to rediscover your photos',
        ],
        legende: '',
      },
      {
        titre: 'Private images, out of sight',
        texte:
          'An image made private is encrypted on disk, original and thumbnail alike, with your encryption key. Private images stay hidden until you unlock them: everyday discretion, not a vault.',
        puces: [
          'A private gallery, apart from the rest',
          'One click hides everything again',
          'Never sent to the AI features',
        ],
        legende: '',
      },
    ],
  },
  kodama: {
    traduction: 'the tree spirit',
    embleme: 'A two-leaf sprout sending out the ripples of an echo.',
    categorie: 'API client',
    accroche:
      'Call out. Hear back. The local-first API client: the alternative to Postman, Insomnia and Bruno.',
    description:
      'Kodama sends your REST and GraphQL requests and checks their responses, with no account, no cloud sync and no telemetry. Work on the first version is under way.',
    points: [
      {
        titre: 'No account, no cloud',
        texte: 'Everything stays on your machine: no sign-up, no sync, no telemetry.',
      },
      {
        titre: 'Collections as files',
        texte:
          'One readable YAML file per request, ready for Git; secrets stay in the system keychain.',
      },
      {
        titre: 'REST and GraphQL',
        texte:
          'Scoped variables, environments and no-code assertions; JavaScript scripts planned for 0.3.',
      },
      {
        titre: 'Test campaigns',
        texte:
          'A collection or a folder replayed once or many times, with a CSV or JSON data set, followed live.',
      },
      {
        titre: 'Trails',
        texte: 'Chains of requests drawn as a diagram and run step by step.',
      },
      {
        titre: 'On the command line',
        texte: 'The kodama command for continuous integration: exit codes and a JUnit report.',
      },
    ],
    legendes: [],
    presentation: [
      'Kodama is for developers and testers who call APIs all day and want to keep their requests at home. No account to create, no team space in the cloud: a collection is just a folder, each request a small YAML file that Git versions and a code review reads without effort.',
      'Day to day, you compose a request, send it, and the echo comes straight back: a leaf colored by the status, the duration and a body that stays readable even when it is huge. Then you go further: assertions without code, campaigns replayed over a dataset, Trails drawn as a diagram, and the same collection in continuous integration.',
      'Kodama is still in development: the groundwork of version 0.1 is complete and v1.0 is under way. AI helpers, off by default, explain an error or suggest assertions, and the values of secret variables stay masked from them. Running JavaScript scripts and GraphQL introspection are planned for 0.3.',
    ],
    fonctions: [
      {
        titre: 'Trails, drawn and debugged',
        texte:
          'A Trail chains requests: a step reuses the token received by the previous one, picks a branch or loops over a list. You build it as a diagram, then inspect it step by step, breakpoints included.',
        puces: [
          'Conditions, loops, pauses, logs and sub-Trails',
          'Live stack and variables while paused',
          'Readable .trail.yml file, also run from the CLI',
        ],
        legende:
          'The “Inscription d’un administrateur” Trail after a run: nine steps passed, with the detail step inspected.',
      },
      {
        titre: 'Saved and compared campaigns',
        texte:
          'Replay folders or requests, once per row of a CSV or JSON file. The campaign is saved with the collection, and each run is compared with the previous one: new failures, requests that slow down.',
        puces: [
          'A .campaign.yml file versioned with the collection',
          'Standalone HTML and JUnit reports',
          'Same campaign on the command line',
        ],
        legende:
          'Two runs of the “Recette des utilisateurs” campaign compared: passes, failures, duration and sends that disappeared.',
      },
      {
        titre: 'Tests without writing code',
        texte:
          'Each request carries its assertions: status, duration, header, JSONPath field or JSON schema. They are checked on every send, and values taken from the response feed the following requests, such as a login token.',
        puces: [
          'Equals, contains, regular expression, length, type…',
          'JSON schema: each mismatch with its path',
          'Token taken from the response, kept masked',
        ],
        legende:
          '“Créer un utilisateur”: three passing assertions, including the JSON schema, and the ID taken from the response.',
      },
      {
        titre: 'Built for huge responses',
        texte:
          'Even a multi-megabyte response stays smooth: only the visible lines are drawn. A JSONPath filter keeps just the values you need, and the timeline breaks down DNS, connection, TLS and server wait.',
        puces: [
          'Search, folding blocks, copy a value’s path',
          'Preview of HTML pages and images',
          'Received cookies and the request actually sent',
        ],
        legende:
          'A response of 20,000 items filtered with $.items[*].name: 20,000 values found, shown in the same viewer.',
      },
      {
        titre: 'Imports, exports and documentation',
        texte:
          'A Postman, Insomnia or Bruno collection, an OpenAPI definition or a HAR recording becomes Kodama files, with a report of what is left to do. No secret is ever written in plain text.',
        puces: [
          'OpenAPI export and standalone HTML documentation',
          'Code samples: cURL, C#, Python, Go…',
          'Collection updated from its OpenAPI definition',
        ],
        legende:
          'The import report of a Postman collection: secrets to fill in, OAuth2 not yet supported, scripts kept.',
      },
    ],
  },
  kagiryu: {
    traduction: 'the dragon',
    embleme:
      'A key (kagi) whose bow is a dragon’s eye, with swept-back horns and scales on the shaft.',
    categorie: 'Password manager',
    accroche:
      'Your secrets, guarded by the dragon. The local-first password manager, with no account and no cloud.',
    description:
      'Kagiryu keeps passwords, secrets and secure notes in an encrypted vault that stays on your machine: no account, no cloud sync, no telemetry. Work on the first version is under way.',
    points: [
      {
        titre: 'No account, no cloud',
        texte: 'One vault file on your machine: no sign-up, no sync, no telemetry.',
      },
      {
        titre: 'Authenticated encryption',
        texte:
          'Key derived from the master password with Argon2id; vault encrypted and authenticated with XChaCha20-Poly1305.',
      },
      {
        titre: 'Auto-lock',
        texte:
          'The vault locks itself after a period of inactivity, when the screen locks and on sleep.',
      },
      {
        titre: 'Seven item types',
        texte:
          'Logins, secure notes, cards, identities, SSH keys, API credentials and software licences; custom fields, folders, tags, favourites and trash.',
      },
      {
        titre: 'Generator',
        texte:
          'Passwords and passphrases generated on demand; copies clear themselves from the clipboard.',
      },
      {
        titre: 'Accessible',
        texte:
          'High-contrast themes, a clearly visible focus, reduced motion and adjustable text size; in French, English and Serbian.',
      },
    ],
    legendes: [],
    presentation: [
      'Kagiryu is for people who want to keep their passwords at home, with no subscription and no server to trust. The vault is a single file, encrypted and authenticated: the master password never leaves your machine, and without it the file cannot be read.',
      'Day to day, everything goes through the keyboard: instant search, a command palette, three panes you can resize or collapse. You copy a password or a one-time code in one move, and the clipboard clears itself shortly after.',
      'Kagiryu is still in development: version 0.2 will bring together everything needed for daily use. Secrets stay in the Rust core, and the interface only receives a value when you reveal it. Biometrics, password health checks, attachments, passkeys, a browser extension and sync will come later.',
    ],
    fonctions: [
      {
        titre: 'Everything from the keyboard',
        texte:
          'Search reacts from the first letter, and the command palette runs any action without leaving the keyboard. Folders and tags in one pane, the list in the second, the item in the third: each one resizes or collapses.',
        puces: ['Instant search', 'Command palette', 'Full keyboard navigation'],
        legende: '',
      },
      {
        titre: 'Built-in one-time codes',
        texte:
          'Add a TOTP code to an item from its otpauth:// URI or from the image of its QR code: Kagiryu shows the code and the time it has left, and copies it in one move.',
        puces: [
          'otpauth:// URI or QR code image',
          'Countdown to the next code',
          'Copy cleared from the clipboard automatically',
        ],
        legende: '',
      },
      {
        titre: 'The clipboard under control',
        texte:
          'Copying happens in the Rust core: the secret does not go through the interface, and the clipboard is cleared after a delay. A password is only shown when you ask for it.',
        puces: [
          'Automatic clipboard clearing',
          'Secrets shown only on demand',
          'Password and passphrase generator',
        ],
        legende: '',
      },
      {
        titre: 'Leave your old password manager',
        texte:
          'Import a Bitwarden JSON export or a browser’s CSV file and find your items again. To back up or move to another machine, the encrypted export takes the whole vault along.',
        puces: [
          'Bitwarden (JSON), browsers and generic CSV',
          'Encrypted export, ready to import again',
          'Plain export, after a warning',
        ],
        legende: '',
      },
      {
        titre: 'Backups and key rotation',
        texte:
          'Kagiryu keeps encrypted backups of your vault and can renew its encryption keys. The vault manifest is authenticated: tampering with the file is detected.',
        puces: [
          'Encrypted backups managed by the app',
          'Vault key rotation',
          'Authenticated manifest',
        ],
        legende: '',
      },
    ],
  },
};
