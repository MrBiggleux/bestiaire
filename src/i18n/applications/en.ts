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
    presentation: [],
    fonctions: [],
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
    presentation: [],
    fonctions: [],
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
          'Scoped variables, environments, no-code assertions and sandboxed JavaScript scripts.',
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
    presentation: [],
    fonctions: [],
  },
};
