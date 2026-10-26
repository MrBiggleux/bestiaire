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
          'GitHub, Azure DevOps, GitLab and Bitbucket: reviews, CI checks, drag-and-drop boards.',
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
  },
};
