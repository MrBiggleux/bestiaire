<p align="center">
  <img src="public/bestiaire.svg" width="96" alt="Bestiaire" />
</p>

<h1 align="center">Bestiaire</h1>

<p align="center">
  The showcase website of the Bestiaire suite and the download page of its applications.<br />
  Gitsune · Datanuki · Loginu · Makeneko · Snapitachi · Galerisu · Kodama · Kagiryu · Inkoi · Baku
</p>

---

A static website in React 19 + TypeScript (Vite), with no server and no external dependency at
runtime: no font, no script, no analytics loaded from another domain. It can be dropped as is on any
static hosting (GitHub Pages, Netlify, a NAS, an IIS share…), at the root of a domain or in a
sub-folder.

## Pages

- **Home** (`#/`): the round of icons, the application cards, the origin of the names (a technical
  word + an animal from Japanese folklore) and the spirit of the suite.
- **An application** (`#/gitsune`…): presentation, screenshots (full-screen enlargement), highlights,
  download matched to the visitor's system.
- **Release notes** (`#/gitsune/notes`…): the timeline of all the published versions of an
  application, taken automatically from the text of its GitHub releases; what's new in the latest
  version is also on the application's page. The notes are shown in the visitor's language when the
  application translates them ("Translated release notes"), otherwise in their original language,
  indicated by a banner.
- **Downloads** (`#/telechargements`, `#/telechargements/loginu`): the files of each application's
  latest version, their SHA-256 checksums, the notes and the previous versions.

In French, English and Serbian (Latin alphabet), like the applications: the browser's language, or
the one chosen in the header (remembered). Light or dark theme (follows the system, or your choice),
animations (disabled if the system asks for reduced motion), page transitions with the View
Transitions API: an application's icon glides from its card to the header of its page.

## Development

Prerequisite: Node.js 22 or later.

```sh
npm install
npm run dev        # http://localhost:5173
npm run build      # site ready to deploy in dist/
npm run preview    # serves dist/ to check the built version
```

To also see the hidden applications (`false` in `publication.json`) during development, without
changing that file: create `.env.development.local` (not tracked by Git) with the line
`VITE_APPS_MASQUEES=1`, then restart `npm run dev`. The built site never shows them.

Checks:

```sh
npm run format:check && npm run lint && npm run typecheck && npm test
```

## Translated release notes

The notes of a release are in the application's language (French, unless stated otherwise). Its
translations are read from its repository, on its default branch, by `npm run releases`: one Markdown
file per language of the site, one `## <version>` section per version, in the format of Baku's
translated changelogs (`src/help/changelog/<language>.md`); comments and versions still to be translated
(nothing but headings) are ignored. They go into `historique.json` (`traductions` of each version) and
then into the manifest, with the original language (`langueNotes`).

Setting: `scripts/notes-traduites.json` (logic tested in `scripts/lib/notes-traduites.mjs`).

```json
{
  "langueParDefaut": "fr",
  "fichiers": "src/help/changelog/{langue}.md",
  "applications": { "baku": { "langue": "en" }, "inkoi": { "fichiers": false } }
}
```

An application without a translation file keeps its original notes; a translation added after the
release appears the next time the site is published.

## Publishing or hiding an application

`publication.json`, at the root of the repository, says for each application whether it is published:

```json
{
  "applications": {
    "gitsune": true,
    "galerisu": false
  }
}
```

- `true`: the application is presented on the site, and its installers are fetched
  (`npm run releases`), listed and deployed.
- `false`: it disappears from the home page, its own page (its address leads to the not-found page),
  the downloads, the footer and the logo; its installers are neither fetched, nor listed, nor copied
  into the built site, even if they are already in `public/telechargements/`. Those that a previous
  deployment put on the host stay there until a deployment with `--elaguer`.

Every application of the catalogue must be in it: an omission doesn't compile (`npm run typecheck`),
and the tests check it too. After a change, publish the site again (tag, manual run of the workflow,
or `npm run deployer`).

The `public/skipped/` folder is for keeping installers or packages locally that you don't want to
publish: it is neither tracked by Git nor copied into the built site.

## Downloads

The installers go into `public/telechargements/<application>/<version>/`, not tracked by Git;
`npm run manifeste` produces the manifest read by the site. Full convention:
[public/telechargements/README.md](public/telechargements/README.md).

### Automatic updates

Kagiryu (and any application listed in `scripts/mises-a-jour.json`) updates itself from this site,
with `tauri-plugin-updater`: `npm run manifeste` writes
`telechargements/<application>/updates/stable.json` and `beta.json` from the signed artifacts (`.sig`)
of the version folders, `npm run releases` also copies the `.sig` files, the macOS `.app.tar.gz`
archives and the freshness files signed by the application (`freshness.json`, `freshness.json.sig`,
never modified by the site), and the deployment keeps them online like the installers. The manifests'
addresses are absolute: `https://bestiaire-apps.runasp.net` by default (`scripts/mises-a-jour.json`),
or the `BESTIAIRE_URL` variable. A hidden application has neither manifests nor deployed files:
Kagiryu's will only be online once Kagiryu is published in `publication.json`. Details:
[public/telechargements/README.md](public/telechargements/README.md), "Automatic updates".

## Publishing (GitHub Pages)

`.github/workflows/publication.yml` publishes the site, installers included, at every version tag
(`git tag v0.2.0 && git push origin v0.2.0`), by hand from the Actions tab, or when an application
announces a new release. It copies the installers from the applications' releases
(`npm run releases`, repositories in `scripts/depots.json`), builds the site and deploys it to GitHub
Pages: `https://mrbiggleux.github.io/bestiaire/`.

The update manifests written by `npm run manifeste` (`updates/stable.json` and `beta.json`, see
"Automatic updates" above) carry absolute addresses under `https://bestiaire-apps.runasp.net`
(address chosen on 2 November 2026, `site` in `scripts/mises-a-jour.json`): only the applications
listed in that file read them, Kagiryu alone today. Gitsune is not one of them: it updates itself
from the GitHub releases of its own repository (the `latest.json` attached to each release), and
reads nothing from this site. This workflow does not publish to that address.

The repository is public: GitHub Pages and the Actions minutes of standard runners are free.

`npm run releases` checks every file it downloads against the SHA-256 digest announced by the GitHub
release (when the release has one) and refuses a file that doesn't match; a file already on disk is
only kept if it has that digest. A request refused for a passing reason (rate limit, GitHub outage,
network) is tried again a few times. If the repository of a published application still can't be read
(expired token, repository missing from the token's list…), the workflow stops there instead of
publishing the site without that application; run locally, the script only warns and carries on.

To be set once in the repository:

1. **Settings → Pages → Build and deployment → Source**: "GitHub Actions".
2. **Settings → Environments → github-pages → Deployment branches and tags**: add a `v*` tag rule (by
   default, only the main branch can deploy, and a tag would be refused).
3. **Token for reading the releases**: the applications' repositories are private, the workflow's token
   can't see them. Create a fine-grained token (GitHub → Settings → Developer settings → Fine-grained
   tokens) limited to the repositories of `scripts/depots.json`, permission **Contents: Read-only**,
   then save it in **Settings → Secrets and variables → Actions** under the name `RELEASES_TOKEN`.
4. Optional: `MAX_VERSIONS` variable (same screen, Variables tab), the number of versions kept per
   application (1 by default). GitHub Pages refuses a site of more than **1 GB**: the latest version of
   each application, with AppImage, is already close to 900 MB. The workflow shows the size of the site
   in its summary and fails before deploying if it exceeds the limit.

### Republishing when an application makes a release

Add this at the end of an application's release workflow, with a `BESTIAIRE_TOKEN` secret in that
repository. The token is only used to send the `release-publiee` event (`repository_dispatch`) to this
repository; it reads no release (that is `RELEASES_TOKEN`, read-only, above). Create a fine-grained
token limited to the `bestiaire` repository alone, with the single permission
**Contents: Read and write**: GitHub asks for write access to "Contents" to create a repository
dispatch event, and refuses the call with **Contents: Read-only**. No other permission is needed.
Since that permission also allows pushing to this repository, give the token a short expiry and keep
`main` protected:

```yaml
- name: Republish the Bestiaire website
  env:
    GH_TOKEN: ${{ secrets.BESTIAIRE_TOKEN }}
  run: gh api repos/MrBiggleux/bestiaire/dispatches -f event_type=release-publiee
```

### Publishing from an application, without building on Actions

Every application of the suite has `npm run publication -- --release`: it builds its installers on the
workstation, publishes its GitHub release with them (the application's release workflow doesn't rebuild a
release that already has them) and sends `release-publiee` to this repository, which publishes itself
again; only building the site uses minutes. Details: `public/telechargements/README.md` and each
application's README.

### Locally

```sh
GH_TOKEN=… npm run releases -- --apps loginu --versions 2
npm run dev
```

On Windows (PowerShell), the token is given separately: `$env:GH_TOKEN = '…'`, then
`npm run releases`. Without a token, the applications' private repositories can't be found.

## Publishing to a web host

The site is static: just put the contents of `dist/` at the root of the site on the host (`www`,
`public_html`…), at the root of a domain or in a sub-folder.

The built `index.html` carries its Content-Security-Policy in a `<meta>` tag (written by
`npm run build`, `scripts/lib/csp.mjs`): the browser only accepts the site's own scripts, styles and
images, and the site's own address for the download manifest, so nothing needs to be set on the host
for it. One directive can't be given that way: to forbid other sites from showing this one in a frame,
have the host send the HTTP header `Content-Security-Policy: frame-ancestors 'none'`, where the host
lets you set headers (GitHub Pages doesn't).

### Automatically, at every publication

The publishing workflow also deploys to the web host, over SFTP (SSH, preferred) or encrypted FTP
(FTPS), as soon as the `FTP_SERVEUR` variable exists (`scripts/deployer.mjs`). In
**Settings → Secrets and variables → Actions**:

| Name               | Where    | Value                                                                                        |
| ------------------ | -------- | -------------------------------------------------------------------------------------------- |
| `FTP_SERVEUR`      | Variable | `sftp://ssh.exemple.fr` (SFTP, `:port` if needed) or `ftp.exemple.fr` (FTP)                  |
| `FTP_DOSSIER`      | Variable | folder of the site, relative to the login folder: `www`, `public_html`…                      |
| `FTP_UTILISATEUR`  | Secret   | user name                                                                                    |
| `FTP_MOT_DE_PASSE` | Secret   | password (SFTP: or a key, below)                                                             |
| `FTP_EMPREINTE`    | Variable | SFTP: fingerprint of the server's key, `SHA256:…` (see below), required                      |
| `FTP_CLE`          | Secret   | SFTP, optional: private key (full contents) instead of the password                          |
| `FTP_CLE_PHRASE`   | Secret   | SFTP, optional: passphrase of that key                                                       |
| `FTP_TLS`          | Variable | FTP, optional: `explicite` (default, port 21), `implicite` (port 990), `aucun` (unencrypted) |
| `GITHUB_PAGES`     | Variable | `non` to stop publishing to GitHub Pages (the 1 GB limit then no longer applies)             |

**Fingerprint of the SFTP server**: it guarantees that the password or key only goes to the real
server. The host often gives it in its customer area; otherwise,
`ssh-keyscan ssh.exemple.fr | ssh-keygen -lf -` shows it (compare it with the host's), and
`npm run deployer` shows it locally on the first connection. Several fingerprints can be separated by
commas.

**Dedicated SSH key** (rather than a password): `ssh-keygen -t ed25519 -f bestiaire-deploi`, declare
`bestiaire-deploi.pub` with the host (authorised SSH keys), copy the contents of `bestiaire-deploi`
into the `FTP_CLE` secret, then delete that file from the workstation.

Uploads are incremental: the checksum of each uploaded file is kept on the host
(`.deploiement-bestiaire.json`), and only new or changed files are sent again (installers already
online are not), with the pages last. Only files of a previous deployment that no longer exist are
deleted: a `.htaccess` or any other file put there by hand is never touched, and an entry of that
file whose name could lead outside the site's folder (`..`, absolute path…) is ignored with a
warning. **Installers** missing
from the built site are never deleted without an explicit request: they stay online (without being
offered by the site), so that a deployment from a workstation doesn't erase the CI's, and vice versa.
To clean up, tick "elaguer" when running the workflow by hand, or `npm run deployer -- --elaguer`
locally. Over FTPS, the server's certificate is checked: use the name the host gives for FTP (the one
on its certificate).

### By hand

```sh
GH_TOKEN=… npm run releases             # installers (optional)
npm run paquet                          # paquets/bestiaire-site-YYYY-MM-DD.zip
```

Unzip the archive at the root of the site (the host's file manager). Or, directly over FTP from your
workstation (the password is asked for at the keyboard if it isn't in `FTP_MOT_DE_PASSE`):

```sh
GH_TOKEN=… npm run releases             # installers, before the build
FTP_SERVEUR=sftp://ssh.exemple.fr FTP_UTILISATEUR=… FTP_DOSSIER=www npm run deployer -- --essai
FTP_SERVEUR=sftp://ssh.exemple.fr FTP_UTILISATEUR=… FTP_DOSSIER=www npm run deployer
```

`npm run deployer` builds the site, then uploads it: the installers fetched just before are part of it.
On Windows (PowerShell): `$env:GH_TOKEN = '…'`, `$env:FTP_SERVEUR = 'sftp://ssh.exemple.fr'`, etc.,
then `npm run releases` and `npm run deployer`. `--essai` shows what would be uploaded, deleted and
kept without changing anything; `--elaguer` also deletes the installers that are no longer in the site;
`--tout` uploads all the files again; `--cle <file>` connects over SFTP with a private key. Without
`FTP_EMPREINTE`, the SFTP server's fingerprint is shown and the connection asks for confirmation.

## The applications' shared code (kit)

The repository also holds the code common to the suite's applications: Rust crates
`crates/bestiaire-*` (keyring, HTTP client) and TypeScript packages `packages/*` (`@bestiaire/*`), used
by the applications as a `vendor/bestiaire` submodule. The website doesn't depend on it. Organisation,
usage and versions (`kit-vX.Y.Z` tags): [docs/KIT.md](docs/KIT.md).

## Adding an application to the suite

1. Its entry in `src/data/applications.ts` (icons of the highlights, systems, screenshots), its texts in
   the three languages (`src/i18n/applications/fr.ts`, `en.ts`, `sr.ts`), its repository in
   `scripts/depots.json` and its line in `publication.json` (`false` as long as it must not appear).
2. Its icon: `public/apps/<id>.svg` (copy of `public/<id>.svg` from its repository).
3. Its colours: its icon's gradient in `src/styles/themes.css` (`[data-app='<id>']`).
4. Its screenshots (WebP, 1440 × 900) in `public/captures/`.

## Licence

[Mozilla Public License 2.0](LICENSE) (`MPL-2.0`), © 2026 MrBiggleux: website and kit (crates,
`@bestiaire/*` packages, .NET library). An application can use the kit whatever its licence, public or
not; a kit file that is modified and distributed must be under MPL-2.0, with its source code. Code
published before this change remains available under the MIT licence. Code taken from other projects
keeps its original licence, stated next to it (EF 6 T4 templates and `dotnet-gcdump` /
`dotnet-counters` code: MIT).
