# Downloads

The installers offered by the site. **Nothing here is tracked by Git** (except this file): installers are too
heavy for a repository, and the applications' repositories are private, so visitors can't download from their
GitHub releases.

## Layout

```
telechargements/
├── manifeste.json                     produced by `npm run manifeste` (do not edit)
├── gitsune/
│   ├── historique.json                notes of all the releases (`npm run releases`)
│   ├── 0.3.0/
│   │   ├── notes.md                   release notes (optional, simple Markdown)
│   │   ├── Gitsune_0.3.0_x64-setup.exe
│   │   ├── Gitsune_0.3.0_x64-setup.exe.sig  minisign signature (optional)
│   │   ├── Gitsune_0.3.0_x64_fr-FR.msi
│   │   ├── Gitsune_0.3.0_aarch64.dmg
│   │   ├── Gitsune_0.3.0_amd64.AppImage
│   │   ├── gitsune_0.3.0_amd64.deb
│   │   └── Gitsune-0.3.0-1.x86_64.rpm
│   └── 0.2.0/
│       └── …
├── datanuki/<version>/…
├── loginu/<version>/…
├── makeneko/<version>/…
├── snapitachi/<version>/…
├── galerisu/<version>/…
├── kodama/<version>/…
├── kagiryu/
│   ├── updates/stable.json            update manifests (`npm run manifeste`),
│   ├── updates/beta.json              see "Automatic updates"
│   ├── freshness.json                 freshness file signed by the application,
│   ├── freshness.json.sig             copied as is (`npm run releases`)
│   └── <version>/…                    installers, `*.sig`, `*.app.tar.gz`
└── inkoi/<version>/…
```

- **Application folder**: the identifier from `src/data/applications.ts` (`gitsune`, `datanuki`, `loginu`,
  `makeneko`, `snapitachi`, `galerisu`, `kodama`, `kagiryu`, `inkoi`).
- **Version folder**: `1.2.3` or `1.2.3-beta.1` (without `v`). The site offers the most recent final version
  and, failing that, the most recent pre-release; the others are listed under "Previous versions". A release
  marked as a pre-release on GitHub counts as a pre-release even when its tag looks final (`v1.3.0`): the
  manifest then carries `"prerelease": true` on that version (read from `historique.json`).
- **Files**: as Tauri produces them (`src-tauri/target/release/bundle/…` or the GitHub releases). System,
  architecture and format are read from the name:

  | File                           | Recognised as                     |
  | ------------------------------ | --------------------------------- |
  | `*-setup.exe`, `*.msi`         | Windows, installer                |
  | `*.exe` (without `setup`)      | Windows, portable executable      |
  | `*.dmg`, `*.pkg`               | macOS                             |
  | `*.AppImage`, `*.deb`, `*.rpm` | Linux                             |
  | `*.zip`, `*.tar.gz`, `*.7z`    | archive; `portable`, `server` or `node` in the name makes it a portable version, a server or a synchronisation node |

  A portable version without a system in its name (`PixManager-0.3.0-portable.zip`) is filed under Windows.
  Any other archive must name its system (`Galerisu_0.3.0_windows_x64-portable.zip`, `…-linux-x64.tar.gz`) or
  be placed in a `windows/`, `macos/` or `linux/` sub-folder. Architectures: `x64` / `amd64` / `x86_64`,
  `aarch64` / `arm64`, `universal`.
- **Signatures**: `<file>.sig`, minisign signature of an installer made by `tauri signer sign`, next to it
  (see below). An orphan signature (file missing or ignored, like `*.app.tar.gz.sig`) is ignored.
- **Ignored**: `*.app.tar.gz`, `*.md`, `*.txt`, `*.json`, hidden files. The `.app.tar.gz` archives and their
  signatures are used for automatic updates (below), never for downloading.

## Update signatures

An application of the suite that updates itself from this site reads `manifeste.json`, downloads its system's
installer, checks its size and SHA-256 checksum and, when a minisign public key is compiled in
(`BAKU_UPDATE_PUBKEY`…), its signature: an unsigned file is then refused. Not every application does: Gitsune
updates itself from the GitHub releases of its own repository (`latest.json`) and does not read this manifest, and
the applications of `scripts/mises-a-jour.json` read the `updates/` manifests ("Automatic updates", below).

An installer's signature is a **separate entry** of `fichiers`, served next to it:

```json
{ "nom": "Gitsune_0.3.0_x64-setup.exe", "chemin": "gitsune/0.3.0/Gitsune_0.3.0_x64-setup.exe",
  "os": "windows", "arch": "x64", "format": "exe", "nature": "installateur", "taille": 42553042, … },
{ "nom": "Gitsune_0.3.0_x64-setup.exe.sig", "chemin": "gitsune/0.3.0/Gitsune_0.3.0_x64-setup.exe.sig",
  "os": "windows", "arch": "x64", "format": "sig", "nature": "signature", "taille": 420, … }
```

- **Name** (`nom`): the installer's followed by `.sig`; this is how the applications' updater finds it
  (`pick_file` in `src-tauri/src/updater.rs`), then reads it at its `chemin` (contents as written by
  `tauri signer sign`: base64 text).
- **Kind** (`nature`) `signature`, format `sig`, system and architecture of the installer: never confused with an
  installer, and never offered by the site (`sansSignatures` in `src/lib/telechargements.ts`).
- An installer without a `.sig` has no signature entry: applications without a compiled-in key accept it, those
  that have one refuse it.

This is the format the applications were already reading (rather than the contents of the signature in the
installer's entry, like Tauri's `latest.json`): they have nothing to change to verify the signatures, only their
public key to compile in. A signature weighs a few hundred bytes: nothing next to the installers in the size of
the site (GitHub Pages, `MAX_VERSIONS`).

## Publishing a version

Automatically: the publishing workflow (README.md at the root, "Publishing (GitHub Pages)") copies the installers
from each application's GitHub releases, with their `.sig` signatures (`scripts/recuperer-releases.mjs`, the
cleaned-up text of the release becomes `notes.md`) and writes `historique.json`, the notes of **all** its releases
(even those whose installers are no longer kept), then builds and deploys the site. These notes are shown on the
application's page ("What's new") and on its "Release notes" page (`#/<application>/notes`), translated when the
application's repository provides the translation (`traductions` of each entry: README.md at the root, "Translated
release notes").

From an application, without building on GitHub Actions: every application of the suite has
`npm run publication` (its README, "Publier une version soi-même"), which builds on the workstation and writes
`<version>/notes.md`, the installers and `historique.json`:

- with `--release`, it also publishes the application's GitHub release (installers built on the workstation) and
  notifies this site, which publishes itself again: this is the way for the site deployed on GitHub Pages;
- with `--sortie ../bestiaire/public/telechargements/<application>`, it writes directly here (site served from
  this workstation or copied to a server).

A version put here this way without a release is never removed by `npm run releases`, and its entry in
`historique.json` is kept alongside those of the releases.

By hand:

1. Copy the installers into `telechargements/<application>/<version>/`, with their `<installer>.sig`
   signatures (and, if you like, a `notes.md`).
2. Update the manifest: `npm run manifeste` (SHA-256 checksums computed for new files only). `npm run dev` and
   `npm run build` do it too. The release notes come from `historique.json`, completed by the `notes.md` of the
   versions that are not in it.

On a site that is already deployed, there is no need to rebuild: copy the files into the server's
`telechargements/` folder, then `node scripts/manifeste.mjs /path/to/telechargements`. The site reads the
manifest at every visit.

## Automatic updates

The applications listed in `scripts/mises-a-jour.json` (Kagiryu for now) update themselves from this site with
`tauri-plugin-updater`. For them, the site serves, in `telechargements/<application>/`:

- **`updates/stable.json`** and **`updates/beta.json`**: static manifests for the updater, written by
  `npm run manifeste` (so also by `npm run dev` and `npm run build`) from the version folders, logic in
  `scripts/lib/mises-a-jour.mjs`:

  ```json
  {
    "version": "0.2.0",
    "notes": "contents of notes.md",
    "pub_date": "2026-10-28T00:00:00Z",
    "platforms": {
      "windows-x86_64": { "signature": "contents of the .sig", "url": "https://…/Kagiryu_0.2.0_x64-setup.exe" }
    }
  }
  ```

  `beta.json` describes the most recent version, final or pre-release, that has at least one signed artifact;
  `stable.json`, the most recent **final** version that has one (a release marked as a pre-release on GitHub
  counts as a pre-release). Without a suitable version, the file is removed. `pub_date`: the date of the release
  (`historique.json`), otherwise that of the version's folder.
- **Signed artifacts**: an artifact is signed when `<artifact>.sig` is next to it, in the version's folder.
  Platforms served:

  | Artifact                 | Platforms                                               |
  | ------------------------ | ------------------------------------------------------- |
  | `*_x64-setup.exe`        | `windows-x86_64-nsis`, `windows-x86_64`                 |
  | `*_x64_*.msi`            | `windows-x86_64-msi`                                    |
  | `*_aarch64.app.tar.gz`   | `darwin-aarch64-app`, `darwin-aarch64`                  |
  | `*_x64.app.tar.gz`       | `darwin-x86_64-app`, `darwin-x86_64`                    |
  | `*_universal.app.tar.gz` | all four macOS platforms, for lack of a specific archive |
  | `*_amd64.AppImage`       | `linux-x86_64-appimage`, `linux-x86_64`                 |
  | `*_amd64.deb`            | `linux-x86_64-deb`                                      |
  | `*.x86_64.rpm`           | `linux-x86_64-rpm`                                      |

  The plain platform `<os>-<arch>` refers to the NSIS installer, the `.app` archive or the AppImage: the updater
  falls back to it when the variant matching its installation is missing.
- **Addresses**: absolute, `<site>/telechargements/<application>/<version>/<file>`, each segment encoded.
  `<site>` comes from `scripts/mises-a-jour.json` (`https://bestiaire-apps.runasp.net`); the `BESTIAIRE_URL`
  environment variable replaces it for another hosting (sub-folder included, without a trailing slash).
- **`freshness.json`** and **`freshness.json.sig`**: produced and signed by the application, attached to its
  releases; `npm run releases` copies those of the most recent release that has them. The site never modifies or
  regenerates them: it deploys them as they are.

`npm run releases` also copies, for these applications only, the `*.app.tar.gz` archives and their `*.sig`
signatures (those of the installers are copied for all applications, see "Update signatures"). These files are
never offered for download by the site. The deployment (`npm run deployer`, `npm run paquet`) sends them with the
rest, and keeps them online like the installers (deleted only with `--elaguer`).

A hidden application (`false` in `publication.json`) has none of this: no fetching, no manifests, no deployment.
Kagiryu's update files will therefore only be online once Kagiryu is published.

Afterwards, by hand: put the artifacts and their `.sig` files in the version's folder, `freshness.json` and its
signature in the application's folder, then `npm run manifeste`.
