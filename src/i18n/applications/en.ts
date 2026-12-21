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
      'Gitsune brings history, staging, conflicts, pull requests and issues together in a fast interface, even across tens of thousands of commits. Git is built in: nothing else to install.',
    points: [
      {
        titre: 'Commit graph',
        texte:
          'Coloured by branch, with avatars, tags and stashes; loaded page by page to stay smooth across tens of thousands of commits.',
      },
      {
        titre: 'Hunk-by-hunk staging',
        texte:
          'File by file or hunk by hunk, unified or side-by-side diffs with syntax highlighting; individually picked lines (coming soon).',
      },
      {
        titre: 'Pull requests and issues',
        texte:
          'GitHub, Azure DevOps and GitLab PRs with reviews and CI; issues and boards, Bitbucket included; full in-app reviewing (coming soon).',
      },
      {
        titre: 'Multiple accounts and SSH',
        texte:
          'One account per repository, tokens kept in the system keychain, ed25519 keys; Microsoft sign-in for Azure DevOps (coming soon).',
      },
      {
        titre: 'Signed, well-kept commits',
        texte:
          'OpenPGP, SSH or X.509 signing, guided Conventional Commits, protected branches and rules shared by all your repositories.',
      },
      {
        titre: 'Team hooks and skills',
        texte:
          'Ready-made hook templates, sources shared across the team, and coding assistants’ instructions and skills edited in place.',
      },
    ],
    legendes: ['The commit graph and a commit’s details', 'Pull requests, including PR stacks'],
    presentation: [
      'Gitsune is for people who spend their days in Git: developers, release managers, teams juggling GitHub, Azure DevOps and GitLab. Each repository opens in its own tab, with its graph, branches and changes in view, and the “My work” view gathers the branches to push and the pull requests from all your accounts (coming soon).',
      'Day to day, it saves you the back-and-forth: stage a single hunk rather than a whole file, resolve a conflict without an external editor, follow reviews and CI checks without opening the browser. Risky moves, such as deleting a protected branch or force-pushing to it, always ask for confirmation first.',
      'Fast and local: the Rust engine has Git built in, so there is nothing else to install, and tokens sleep in the system keychain. Optional AI helpers, off by default, suggest a commit message or review a diff, with Claude, ChatGPT, Gemini, Copilot or a local model. Polished themes, high contrast, built-in help in three languages.',
    ],
    fonctions: [
      {
        titre: 'My work, across every account',
        texte:
          'A single view gathers the branches of your repositories waiting for a push, your open pull requests and the reviews requested from you, on GitHub, GitLab and Azure DevOps. A PR opens straight into review in its local clone.',
        puces: [
          'Push the current branch in one click',
          'New review requests trigger a notification',
          'Pull requests from a whole organisation, filtered',
        ],
        legende:
          'The “My work” view: branches to push on the left, pull requests from two accounts on the right.',
      },
      {
        titre: 'Review a PR in place',
        texte:
          'The conversation, discussion threads and the diff of every file appear in Gitsune. Comment on a line, mark a file as viewed, then finish the review: comment, approve or request changes, all sent in one go.',
        puces: [
          'Unified or side-by-side diff, as a tree',
          'Comments stay pending until you finish',
          'GitLab merge requests and Azure DevOps PRs',
        ],
        legende: 'Reviewing a pull request: a file’s diff and a discussion thread at its line.',
      },
      {
        titre: 'Carefully crafted commits',
        texte:
          'Stage a whole file or only some of its hunks, discard the ones that don’t belong, then write a message checked against the repository’s convention before committing, or committing and pushing in one go.',
        puces: [
          'Lines picked one by one in the diff (coming soon)',
          'Conventional Commits type completed from the keyboard',
          'Spell checker, amend and signing',
        ],
        legende:
          'Three lines picked in a file’s diff, with a commit message recognised as compliant.',
      },
      {
        titre: 'Blame and line history',
        texte:
          'Blame shows the author, commit and age of every block of lines; a click opens the commit’s card with its originating pull request. Step back through time, all the way to the version that created a line.',
        puces: [
          'Blame before a commit, following renames',
          'File history, loaded page by page',
          'Uncommitted lines clearly flagged',
        ],
        legende: 'A file’s blame and a commit’s card, with its originating pull request.',
      },
      {
        titre: 'Conflicts resolved in place',
        texte:
          'When a merge, rebase or cherry-pick stops, a banner says so and the assistant walks through the conflicts one by one: ours, theirs, both or the base, with a result you can still edit by hand.',
        puces: [
          'Continue, skip or abort the current operation',
          'Or an external tool: WinMerge, Meld, KDiff3…',
          'File staged as soon as it is marked resolved',
        ],
        legende:
          'The resolution assistant for a conflicted merge, with both versions kept in the result.',
      },
    ],
  },
  datanuki: {
    traduction: 'the raccoon dog',
    embleme: 'A tanuki wearing the leaf it uses, in folk tales, to shapeshift.',
    categorie: 'Database client',
    accroche: 'The fast, elegant database client, the heir to SQL Developer.',
    description:
      'Seven engines and Salesforce behind one interface: SQL worksheets, execution plans, schema comparison, table design, diagrams and Entity Framework. Passwords stay in the system keychain.',
    points: [
      {
        titre: 'Seven engines, plus Salesforce',
        texte:
          'SQL Server, PostgreSQL, Oracle, MySQL, MariaDB, SQLite and DuckDB behind a Rust engine, plus read-only Salesforce.',
      },
      {
        titre: 'SQL worksheets',
        texte:
          'Clause-aware completion, joins suggested from foreign keys, fill-in snippets, and .sql files kept in their original encoding.',
      },
      {
        titre: 'Execution plans',
        texte:
          'Estimated or actual, normalised for every engine: full scans, hot spots and wrong estimates are explained.',
      },
      {
        titre: 'Design and diagrams',
        texte:
          'Tables and views designed without writing DDL, relationships drawn with the mouse, export to PNG, SVG or a script.',
      },
      {
        titre: 'Tidy connections',
        texte:
          'Folders, tags and colours; imported from SQL Developer, DBeaver, DataGrip, SSMS or pgAdmin, and checked all at once.',
      },
      {
        titre: 'Secrets in the keychain',
        texte:
          'Passwords and AI keys stay in the system keychain; moving your setup to another computer goes through an encrypted file.',
      },
    ],
    legendes: [
      'The home page and connections',
      'A diagram of tables and their relationships',
      'The execution plan of a SQL Server query',
    ],
    presentation: [
      'Datanuki is for people who spend their days inside databases: developers, administrators, analysts. SQL Server at the office, PostgreSQL on a project, an old Oracle database to maintain, a DuckDB file for a quick analysis, a look at Salesforce data: everything opens in the same window, with the same gestures.',
      'Day to day, it stays out of the way. Tabs and worksheets come back at the next launch; connections, brought over in a few clicks from your previous tool, sit in folders and under tags, production in red. And before a release, it compares staging with production, then writes the script that brings them back in line.',
      'Its spirit is that of SQL Developer, only lighter. A Rust engine runs the queries, the interface wears Darcula, Nord or its own colours, and its panels dock as in Visual Studio. Optional AI helpers, off by default, write or explain a query without ever seeing the data. Datanuki speaks French, English and Serbian.',
    ],
    fonctions: [
      {
        titre: 'Compare two schemas',
        texte:
          'Staging versus production: Datanuki reads two schemas in parallel and shows what differs, from columns and indexes to the code of views and routines, side by side. Data can be compared too, row by row, by key.',
        puces: [
          'Synchronisation script reviewed before it runs',
          'Renamed indexes and comments taken into account',
          'Rows streamed from both sides',
        ],
        legende:
          'Comparing the demo PostgreSQL databases, staging and production: the order_total function, different between A and B, shown side by side.',
      },
      {
        titre: 'A spreadsheet-like grid',
        texte:
          'Without touching the query, results group into collapsible sections, take colours from their values and add up in column footers, subtotals included. One click turns them into a chart, or into a map for geodata.',
        puces: [
          'Data edited in place, script shown before applying',
          'Two results compared, changed cells highlighted',
          'Excel and CSV export, every row included',
        ],
        legende:
          'Orders from the demo PostgreSQL database grouped by country: coloured statuses, data bars on the amount and sums in the grid footer.',
      },
      {
        titre: 'Oracle scripts, SQL*Plus style',
        texte:
          'SQL*Plus scripts run as they are: PROMPT prints to the console, substitution variables are asked for when missing, and scripts called with @file run one after another, with their arguments.',
        puces: [
          'DEFINE, ACCEPT, VARIABLE and PRINT supported',
          'SPOOL output formatted by COLUMN and SET',
          'PL/SQL compilation errors with line and column',
        ],
        legende:
          'A SQL*Plus script on the demo Oracle database: the console shows the PROMPT lines, the queries with their variables substituted and the duration of each statement.',
      },
      {
        titre: 'Live server activity',
        texte:
          'A button next to the bell shows the sessions of an open server: user, machine, program, running query and wait. Blocked sessions and the ones blocking them stand out at once; the list refreshes every five seconds.',
        puces: [
          'Cancel a query or end a session, after confirmation',
          'A session’s query reopened in a worksheet',
          'PostgreSQL, SQL Server, Oracle, MySQL and MariaDB',
        ],
        legende:
          'Demo SQL Server database: session 52 blocks two other sessions, flagged in red above the worksheet’s results.',
      },
      {
        titre: 'From schema to Entity Framework',
        texte:
          'Datanuki produces the Entity Framework 6 EDMX model with its T4 templates, or EF Core code like dotnet ef dbcontext scaffold. Updating from the database keeps the renames made in Visual Studio.',
        puces: [
          'Functions and procedures as context methods',
          'Diagram created from an existing EDMX',
          'EDMX files validated by Entity Framework 6 itself',
        ],
        legende:
          'The Entity Framework window: generating an EDMX with three functions and procedures checked and Visual Studio’s T4 templates.',
      },
    ],
  },
  loginu: {
    traduction: 'the dog',
    embleme: 'A detective shiba following the trail under its checked hat.',
    categorie: 'Log viewer',
    accroche: 'The log viewer that follows the trail: fast, live and multi-source.',
    description:
      'Loginu reads your files in place, even several gigabytes, recognises their format and shows new lines live. Files and streams received over the network merge onto a single timeline.',
    points: [
      {
        titre: 'Really fast',
        texte: 'About 150 MB/s when loading, a search across 3 million lines in 0.2 s.',
      },
      {
        titre: 'Live updates',
        texte:
          'Only appended bytes are re-read; rotation and truncation detected, new files in a watched folder added.',
      },
      {
        titre: 'Multi-source views',
        texte:
          'Files merged and sorted by time, a ±5 s filter around an event, correlation by identifier.',
      },
      {
        titre: 'Formats recognised',
        texte:
          'Around forty: log4j, Serilog, NLog, JSON, journald, IIS, Kubernetes, syslog, SQL Server ERRORLOG…',
      },
      {
        titre: 'Logs over the network',
        texte:
          'Seq-compatible HTTP, UDP, syslog and OpenTelemetry: each sender becomes a stream you can merge with your files.',
      },
      {
        titre: 'Filters and formatting',
        texte:
          'Per-column filters, columns extracted by regex, conditional formatting on the row or the cell.',
      },
    ],
    legendes: ['Two sources merged onto one timeline', 'An event’s details and its correlation'],
    presentation: [
      'Loginu is for people who spend their days in logs: developers, operations teams, support. Open a file, a folder or a stream received over the network, and everything shows up at once, even files of several gigabytes. The format is detected on its own, levels are harmonized, and new lines arrive while you read.',
      'Day to day, it spares you the juggling between terminals: files from several services merge onto one timeline, a request is followed from one service to the next by its identifier, and the same window shows OpenTelemetry traces, CPU profiles and SQL queries. Panels dock wherever you like, as in Visual Studio, and workspaces are shared with the team.',
      'Everything happens on your machine: a Rust engine, a polished interface, light, dark and high-contrast themes, shortcuts that follow each system. The AI assistants stay optional and are off by default. And when the team prefers a browser, the Loginu server publishes the same interface on a shared machine.',
    ],
    fonctions: [
      {
        titre: 'Filter, group, bookmark',
        texte:
          'Full-text or regex search with highlighting, grouping by logger, source or level: millions of lines shrink to what matters, and bookmarks, set like breakpoints, bring you straight back to them in a single move.',
        puces: [
          'Harmonized levels: INFO, Information and info together',
          'Colored, annotated bookmarks, saved in the workspace',
          'Errors added to bookmarks, browsed without filtering the grid',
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
          'Browser HAR requests linked to the server logs',
        ],
        legende:
          'The Trace panel unfolds a failed POST api/payments request: three SQL queries on a timeline, failed spans hatched.',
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
          'Claude, ChatGPT, Gemini, Copilot, local models; OpenAI-compatible (coming soon)',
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
      'Makeneko describes a build as a tree of steps, or a diagram, with macros, conditions and branches. The same project runs in the app, in Jenkins, Bamboo or Azure DevOps, or as a standalone program.',
    points: [
      {
        titre: 'Tree or diagram',
        texte:
          'Conditions, “Then” and “Else” branches, child steps, subroutines, loops and cleanup steps that always run.',
      },
      {
        titre: 'In parallel',
        texte:
          'Tests, CodeQL and SonarQube side by side, or in the background until a “Wait” step.',
      },
      {
        titre: 'Actions for the whole cycle',
        texte:
          'MSBuild, Visual Studio, .NET tests, Git, SVN, NuGet, npm, SQL Server, code signing, OpenAPI calls…',
      },
      {
        titre: 'Deployment and servers',
        texte:
          'PsExec, WinRM, SSH, Web Deploy, IIS, Windows services, Robocopy, Docker, FTP and SFTP.',
      },
      {
        titre: 'Protected secrets',
        texte:
          'Encrypted vault, Keeper, 1Password, Azure Key Vault or AWS; never a secret value in a log.',
      },
      {
        titre: 'Continuous integration',
        texte:
          'Command line: live or JSON output, clear exit codes, generated Bamboo specs and Azure pipelines.',
      },
    ],
    legendes: [
      'The step tree and a running build',
      'The same build as a diagram',
      'Steps running in parallel',
    ],
    presentation: [
      'Makeneko is for people who ship desktop software and want a build they can read: compile, test, analyse, package, then deploy, one step at a time. Every step has a name, a condition and a failure behaviour, so you can see at a glance what is about to happen, and what just did.',
      'Day to day, you build the whole project or part of it, follow the output live and, when a step misbehaves, set a breakpoint to look closer. Once it works, the build moves to the server or becomes a program you can hand over. Optional AI helpers, off by default, can also write a script or explain a failure.',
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
        titre: 'A build as a program',
        texte:
          '“Export as a console application” creates a program that runs the build with a double-click or from the command line, on a machine without Makeneko: the project, its sub-projects and the files its steps refer to are inside.',
        puces: [
          'Same options and exit codes as makeneko run',
          'Encrypted vault and global steps bundled',
          'Export refused while a secret is in plain text',
        ],
        legende:
          'The “Console application” window for the Application .NET project: three bundled files (the project, a file used by a step, a sub-project) and the matching makeneko pack command.',
      },
      {
        titre: 'Alerts and security scans',
        texte:
          'The “Notify” step posts to a Microsoft Teams, Slack, Discord, Google Chat or Mattermost channel through a webhook. Veracode and GitHub Advanced Security count flaws or alerts by severity and fail the build at the chosen threshold.',
        puces: [
          'An alert on every failure, from the global steps',
          'Webhook address never written to the output',
          'SARIF report uploaded to GitHub code scanning',
        ],
        legende:
          'The global steps: a Microsoft Teams alert called on every failure, with the webhook address masked, and the Veracode and GitHub Advanced Security scans in the palette.',
      },
      {
        titre: 'Coming from Visual Build Pro',
        texte:
          'A .bld project opens as a Makeneko project, with an import report to tick off as you fix things. Visual Build Pro’s VBScript scripts work as they are, and a .bld can even stay in the hands of VisBuildCmd.',
        puces: [
          'Encrypted values turned into secret macros to fill in',
          'Step indentation kept as child steps',
          'Global macros and subroutines imported too',
        ],
        legende:
          'The import report for “Publication web.bld”: an encrypted value to fill in, a macro to provide, a missing global subroutine and ignored settings.',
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
      'Snapitachi aims for instant capture, a complete annotation editor and a searchable library, without ever sending anything to the cloud. The first version is under development: its foundation, the selection opening in a flash over the frozen screen, is already in place and measured.',
    points: [
      {
        titre: 'Lightning-fast, measured',
        texte:
          'From trigger to a frozen, dimmed screen: 57 ms on Windows, 116 ms on macOS, against a 150 ms target.',
      },
      {
        titre: 'Every mode planned',
        texte:
          'Full screen, active screen, region, window, last area and delayed capture, across screens with different DPI.',
      },
      {
        titre: 'Pixel-perfect precision',
        texte: 'Planned: magnifier, live dimensions, colour picker and snapping to window edges.',
      },
      {
        titre: 'Non-destructive annotations',
        texte:
          'Planned: arrows, shapes, text, numbered steps, highlighter, cropping and blurring, editable later on.',
      },
      {
        titre: 'Real files',
        texte:
          'Planned: PNG files named after your template, and a local index to find them in a few keystrokes.',
      },
      {
        titre: 'Nothing leaves',
        texte:
          'No account, no telemetry, no remote service: your captures never leave your machine.',
      },
    ],
    legendes: [],
    presentation: [
      'Snapitachi is for people who capture their screen all day long: for a ticket, documentation, a tutorial or a mock-up review. Its first version comes down to one promise: a shortcut, a precise selection, and the image is already in the clipboard, ready to paste.',
      'Development started with the hardest part: speed. Everything is prepared at startup, so when a capture is triggered each screen is simply frozen and dimmed, with nothing created on the spot. Measured on real hardware on Windows and macOS, this foundation already meets the 150 ms budget. Selection, magnifier and colour picker are now being built on top.',
      'Next will come an editor to add arrows, numbers or blur, and a library of real files, stored in the folder of your choice. Snapitachi will wait in the notification area, using almost nothing at rest and sending nothing over the network. Windows, macOS and Linux X11 are fully targeted; on Wayland, a simpler mode is planned.',
    ],
    fonctions: [
      {
        titre: 'Frozen screen in a flash',
        texte:
          'Already in place: for each screen, a native backdrop and a transparent overlay are prepared at startup, and rebuilt when a screen changes. When a capture is triggered, nothing is created: the image is frozen and dimmed in 57 ms on Windows, across two 4K screens.',
        puces: [
          'Measurements and method published in the repository',
          'A right-click cancels and frees everything',
          'Planned: in the clipboard in under 50 ms',
        ],
        legende: '',
      },
      {
        titre: 'Pixel-precise selection',
        texte:
          'Planned for the first version: on the frozen screen, the region is drawn, moved and adjusted pixel by pixel from the keyboard, helped by a magnifier, live dimensions and snapping to windows. The multi-screen geometry is already in place.',
        puces: [
          'Colour picker: HEX, RGB or HSL',
          'Window mode: hover, then click',
          'Selection spanning several screens',
        ],
        legende: '',
      },
      {
        titre: 'Annotate without damage',
        texte:
          'The planned editor keeps the original image intact and saves annotations separately: you will be able to reopen a capture days later to move an arrow or fix a piece of text, before exporting the final image.',
        puces: [
          'Numbered steps, renumbered automatically',
          'Blur and pixelation made permanent on export',
          'Export to a file or to the clipboard',
        ],
        legende: '',
      },
      {
        titre: 'Neatly stored captures',
        texte:
          'In the first version, each capture will be a real file, named after your template and tagged with the app, the window title and the date. A local index, rebuildable at any time, will find it in a few keystrokes.',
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
          'Snapitachi is designed to wait in the notification area, with no window open: a global shortcut per mode, a delayed capture with a countdown, and a command line for scripts.',
        puces: [
          'Closing the window hides it, without quitting',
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
      'Galerisu imports, sorts and finds your photos, spots duplicates and encrypts private images. Its PostgreSQL database is built in: nothing to install, and a portable version fits on a USB stick.',
    points: [
      {
        titre: 'Column view',
        texte:
          'One click shows the photo or entry on the right, with its rating and links; a double-click opens it.',
      },
      {
        titre: 'Duplicates and similar images',
        texte:
          'Exact copies and visually close images spotted, then merged without losing people, albums or tags.',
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
        titre: 'Everyday discretion',
        texte:
          'Private images encrypted on disk, a separate gallery and a privacy mode that hides everything in one click.',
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
      'Sorting almost takes care of itself: rules read file names as soon as photos are imported, duplicates are spotted and copies merged without losing their links. For browsing, the column view shows each photo or album next to the list, without leaving the page (coming soon). And private images vanish from the screen in one click.',
      'Everything stays with you: the PostgreSQL database ships with the app and starts with it, and the portable version carries images, database and settings in a single folder. The suite’s themes and a high-contrast mode come included. The optional AI features stay off until you turn them on, and a local model can power them.',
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
        titre: 'Find every photo',
        texte:
          'The gallery filters by person, album, tag, site, position or rating, and scrolls smoothly even on a very large library. In the column view, an album or a person lists its photos, and the one you pick opens in a fourth column (coming soon).',
        puces: [
          'Rating and favourite editable in the pane (coming soon)',
          'Resizable columns, view can be turned off (coming soon)',
          'Multiple selection: tags, albums, people in bulk',
        ],
        legende: '',
      },
      {
        titre: 'Duplicates unmasked',
        texte:
          'Galerisu spots exact copies, then groups visually close images using a perceptual fingerprint. To merge, you pick the version to keep: it takes over the people, albums, tags, sites and positions of the copies being deleted.',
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
          'A rule links a file name pattern to actions: album, person, tag, site, position, rating, favourite or private image. It applies on every import, or in one click to existing photos, after a preview of what will change.',
        puces: [
          'Contains, starts with, ends with or regular expression',
          'Files view: the rules targeting each file',
          'Optional AI: one sentence, a draft rule',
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
          'Scoped variables, environments, authentication up to OAuth2 with PKCE; JavaScript scripts and GraphQL introspection planned for 0.3.',
      },
      {
        titre: 'Smooth with huge responses',
        texte:
          'Only the visible lines are drawn: a multi-megabyte response stays smooth, JSONPath filter and search included.',
      },
      {
        titre: 'Campaigns and Trails',
        texte:
          'Collections replayed over a CSV or JSON data set, and chains of requests drawn as a diagram, debugged step by step.',
      },
      {
        titre: 'On the command line',
        texte:
          'The kodama command for continuous integration: the same collections, campaigns and Trails, exit codes, JUnit and HTML reports.',
      },
    ],
    legendes: [],
    presentation: [
      'Kodama is for developers and testers who call APIs all day and want to keep their requests at home. No account to create, no team space in the cloud: a collection is just a folder, each request a small YAML file that Git versions and a code review reads without effort.',
      'Day to day, you compose a request, send it, and the echo comes straight back: a leaf colored by the status, the duration and a body that stays readable even when it is huge. Then you go further: assertions without code, campaigns replayed over a dataset, Trails drawn as a diagram, and the same collection in continuous integration.',
      'Kodama is still in development: the groundwork of 0.1 is complete, Trails are in, and OAuth2, proxy, certificates and cookies have just arrived. Optional AI helpers, off by default, explain an error or suggest assertions, without ever seeing the value of a secret variable. JavaScript scripts and GraphQL introspection are planned for 0.3.',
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
        titre: 'OAuth2, proxy and cookies',
        texte:
          'Kodama fetches OAuth2 tokens itself, through authorization code with PKCE or client credentials, keeps them in the keychain and refreshes them before they expire. Proxy, corporate certificate authorities and client certificates are set once for the machine.',
        puces: [
          'System, manual or SOCKS5 proxy, with exclusions',
          'PEM or PKCS#12 client certificates (mTLS)',
          'One editable cookie jar per environment',
        ],
        legende:
          '“Lister les utilisateurs” with OAuth2 and PKCE: a valid token, refreshed automatically, and the request as sent, token and cookie masked.',
      },
      {
        titre: 'Imports, exports and documentation',
        texte:
          'A Postman, Insomnia or Bruno collection (OAuth2 included), an OpenAPI definition or a HAR recording becomes Kodama files, with a report of what is left to do. No secret is ever written in plain text.',
        puces: [
          'OpenAPI export and standalone HTML documentation',
          'Code samples: cURL, C#, Python, Go…',
          'Collection updated from its OpenAPI definition',
        ],
        legende:
          'The import report of a Postman collection: secrets to fill in, the OAuth2 client’s among them, and scripts kept for 0.3.',
      },
    ],
  },
  kagiryu: {
    traduction: 'the dragon',
    embleme: 'A small jade dragon (ryū) holding a key (kagi) in its paws.',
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
  inkoi: {
    traduction: 'the carp',
    embleme:
      'A kōhaku carp (koi) curled into an ensō, the circle drawn in a single brushstroke, around a drop of ink.',
    categorie: 'Notes and documents',
    accroche:
      'Notes, documents, notebooks and projects in one place. Local-first, no subscription.',
    description:
      'Inkoi brings together block-based documents, handwritten notebooks for the stylus, databases, a spreadsheet, diagrams and dashboards. Your pages stay on your device, in an SQLite database. Work on the first version is under way.',
    points: [
      {
        titre: 'Block-based documents',
        texte:
          'The “/” menu, collapsible headings and blocks, callouts, columns, tables, equations, code, links between pages and backlinks.',
      },
      {
        titre: 'Stylus notebooks',
        texte:
          'Pressure-sensitive ink, a range of papers, lasso, stroke or area eraser, shape recognition and palm rejection.',
      },
      {
        titre: 'Databases',
        texte:
          'Typed properties, formulas, relations and rollups; table, kanban, calendar, timeline, gallery, list and form views.',
      },
      {
        titre: 'Local-first',
        texte:
          'Your pages stay in an SQLite database on the device, with a backup before every format update and a readable ZIP archive of all your data.',
      },
      {
        titre: 'Encrypted sync',
        texte:
          'End-to-end encrypted, through a folder you already sync (OneDrive, Google Drive, NAS, Syncthing…): no server, no account.',
      },
      {
        titre: 'AI on your terms',
        texte:
          'Off by default, with your own key (Claude, OpenAI, Gemini), your GitHub Copilot subscription or a local model; only the content you choose is sent.',
      },
    ],
    legendes: [
      'Home: greeting, page of the day, today’s tasks and recent pages.',
      'A project as a kanban board: columns, tags and collapsible groups.',
      'A mind map, built from the keyboard.',
    ],
    presentation: [
      'Inkoi brings into a single application what usually takes several: pages and block-based documents, notebooks written with a stylus, databases, a spreadsheet with formulas, tasks with reminders, and diagrams.',
      'Everything stays on your device. Pages live in an SQLite database, and sync goes through a folder you already sync, end-to-end encrypted, with no server to trust. AI is off by default and only receives what you hand it.',
      'Inkoi is still in development, ahead of its first published version. It was called Notylus until November 2026.',
    ],
    fonctions: [
      {
        titre: 'Write a book',
        texte:
          'A book gathers its parts in the page tree: cover, title page, chapters, index. The outline can be reordered, each part counts its words, and writing goals track the book and the day.',
        puces: [
          'Reorderable outline, filter and multiple selection',
          'Word count and writing goals',
          'Reading mode for the whole book',
        ],
        legende: 'A book’s outline, with each part’s word count and the writing goal.',
      },
      {
        titre: 'Dashboards',
        texte:
          'Widgets on a 12-column grid, moved and resized with the mouse, a finger or the keyboard: indicators, charts, lists and notes, computed by the core from the space’s databases.',
        puces: [
          '12-column grid, usable from the keyboard',
          'Indicators, charts, lists and notes',
          'Each database’s rows read only once',
        ],
        legende: 'A sales dashboard: indicators and charts drawn from a database.',
      },
      {
        titre: 'Project timeline',
        texte:
          'A database’s timeline view, Gantt style: bars to drag and stretch, milestones, progress, grouping by phase and arrowed dependencies that shift the following tasks.',
        puces: [
          'Bars to drag and stretch',
          'Milestones and progress',
          'Dependencies that shift the following tasks',
        ],
        legende: 'A launch plan, grouped by phase.',
      },
      {
        titre: 'Diagrams',
        texte:
          'Flowcharts and org charts in the style of Visio or draw.io, with a library of 148 shapes in 10 categories: general, arrows, flowchart, BPMN, UML, entity-relationship, network, mock-ups…',
        puces: ['Library of 148 shapes', 'Mind maps and whiteboards', 'Export as an image'],
        legende: 'An application architecture drawn with the shape library.',
      },
      {
        titre: 'Recipe book',
        texte:
          'A ready-to-use template: each recipe has its ingredients and steps, the gallery can be filtered, the shopping list builds itself, and a “cooking mode” keeps the screen readable while you cook.',
        puces: ['Recipe gallery, filters and views', 'Shopping list', '“Cooking mode”'],
        legende: 'The recipe book as a gallery.',
      },
    ],
  },
  baku: {
    traduction: 'the nightmare eater',
    embleme: 'A round, sleepy baku with a short trunk, under a crescent moon.',
    categorie: 'Development environment',
    accroche:
      'The yōkai that devours nightmares. Here, it devours bugs: the free, local IDE for .NET and the web.',
    description:
      'Baku is a fast development environment for C#, ASP.NET, Angular, React and TypeScript, with no subscription, no account and no telemetry. Work on the first version is under way.',
    points: [
      {
        titre: 'Free and local',
        texte:
          'No subscription, no account, no telemetry: workspaces, settings and panel layout stay on your machine.',
      },
      {
        titre: 'Full C# and TypeScript',
        texte:
          'The Roslyn language server for C#, the TypeScript one for the web and Angular: completion, tooltips, diagnostics, code actions and rename.',
      },
      {
        titre: '.NET and web debugging',
        texte:
          '.NET applications with netcoredbg, Node.js and the browser with vscode-js-debug, two open-source debuggers; compound sessions and attaching to a process.',
      },
      {
        titre: 'Tests and coverage',
        texte:
          'xUnit, NUnit and MSTest, Vitest, Jest, Karma and Playwright in a single panel, run or debugged, with line and branch coverage.',
      },
      {
        titre: 'Git, without the rest',
        texte:
          'File status, blame, file history and the checked-out branch; commits, merges and remotes stay in Gitsune, one click away.',
      },
      {
        titre: 'Optional AI',
        texte:
          'An assistant that talks about your code with the provider of your choice, off by default: nothing is sent until you turn it on.',
      },
    ],
    legendes: [
      'An Angular component open in the editor, next to the Contoso.Shop solution in the explorer.',
      'Roslyn C# completion in an ASP.NET Core controller, with the documentation of the selected method.',
      'The solution’s NuGet manager: a package, its versions and the projects that use it.',
    ],
    presentation: [
      'Baku is for .NET and web developers who want a complete environment without a subscription or an account: a Visual Studio solution, an Angular project or a plain folder opens in its own tab, with the solution explorer, dependencies read by MSBuild, NuGet, the terminal and tasks.',
      'Day to day, you write with the help of the C# and TypeScript language servers, build, run the startup project with its argument sets, debug, and run failed tests again. Heavier tools, the profiler, Entity Framework or coverage, load only on demand, so start-up stays fast.',
      'Baku is still in development: it has no published version yet. It is part of the Bestiaire suite: Git is left to Gitsune, and the Jira, Confluence and GitHub connectors are shared with the other apps.',
    ],
    fonctions: [
      {
        titre: 'Step-by-step debugging',
        texte:
          'Start the startup project under the debugger, or attach to a running process. Breakpoints, variables, call stack and application output stay in view, and launch configurations are shared with the team.',
        puces: [
          'Conditional breakpoints and logpoints',
          'Exception settings and “Just my code”',
          '.baku/launch.json file committed with the code',
        ],
        legende:
          'A session paused in OrdersController: local variables, call stack and the API’s output.',
      },
      {
        titre: 'Every test in one panel',
        texte:
          'The workspace’s tests as a tree, from the project down to the cases of a parameterised test, with their state and duration. Run or debug a test, a group or a whole project; a failure shows its message, the compared values and its stack.',
        puces: [
          'xUnit, NUnit, MSTest, Vitest, Jest, Karma, Playwright',
          'Theories, TestCase and DataRow in detail',
          'Run and debug from the editor',
        ],
        legende:
          'The Tests panel: Total_sums_the_lines failing, with the expected value, the actual value and the stack.',
      },
      {
        titre: 'Code coverage',
        texte:
          'Run tests with coverage: each file shows its covered lines and branches, and the editor colours them. Baku uses the collector the project already has, and never adds a package to it.',
        puces: [
          'Lines and branches, per project and per file',
          'Coverage of the lines changed on the branch',
          'Colours in the editor’s gutter',
        ],
        legende:
          'The Coverage panel after the Contoso.Shop tests: covered lines and branches, file by file.',
      },
      {
        titre: 'Entity Framework',
        texte:
          'The Entity Framework panel lists DbContexts, their entities and their migrations, for EF Core 6 and later as well as EF6. The model is drawn as a diagram, and scaffolding from a database keeps the connection string off the command line.',
        puces: [
          'Entity diagram, positions saved',
          'Migrations added, applied or removed',
          '.edmx files included',
        ],
        legende: 'The ShopDbContext diagram: entities, properties and relations.',
      },
      {
        titre: '.NET profiler',
        texte:
          'Pick a running .NET application: the profiler records where its CPU time goes, tracks its memory and shows each HTTP request with its SQL commands and outgoing calls, without changing the application.',
        puces: [
          'Flame graph, call tree and hot spots',
          'Live ASP.NET Core requests, SQL included',
          'AI analysis of the profile, on request',
        ],
        legende:
          'The CPU profiler on the Contoso.Shop API: the flame graph of a three-second recording.',
      },
    ],
  },
};
