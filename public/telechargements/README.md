# Téléchargements

Les installateurs proposés par le site. **Rien ici n'est suivi par Git** (sauf ce fichier) :
les installateurs sont trop lourds pour un dépôt, et les dépôts des applications sont privés,
donc leurs releases GitHub ne sont pas téléchargeables par les visiteurs.

## Arborescence

```
telechargements/
├── manifeste.json                     produit par `npm run manifeste` (ne pas modifier)
├── gitsune/
│   ├── historique.json                notes de toutes les releases (`npm run releases`)
│   ├── 0.3.0/
│   │   ├── notes.md                   notes de version (facultatif, Markdown simple)
│   │   ├── Gitsune_0.3.0_x64-setup.exe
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
└── kagiryu/
    ├── updates/stable.json            manifestes de mise à jour (`npm run manifeste`),
    ├── updates/beta.json              voir « Mises à jour automatiques »
    ├── freshness.json                 fichier de fraîcheur signé par l'application,
    ├── freshness.json.sig             recopié tel quel (`npm run releases`)
    └── <version>/…                    installateurs, `*.sig`, `*.app.tar.gz`
```

- **Dossier d'application** : l'identifiant de `src/data/applications.ts` (`gitsune`,
  `datanuki`, `loginu`, `makeneko`, `snapitachi`, `galerisu`, `kodama`, `kagiryu`).
- **Dossier de version** : `1.2.3` ou `1.2.3-beta.1` (sans `v`). Le site propose la plus
  récente version finale, et à défaut la plus récente préversion ; les autres sont listées dans
  « Versions précédentes ».
- **Fichiers** : tels que Tauri les produit (`src-tauri/target/release/bundle/…` ou les
  releases GitHub). Système, architecture et format sont lus dans le nom :

  | Fichier                        | Reconnu comme                     |
  | ------------------------------ | --------------------------------- |
  | `*-setup.exe`, `*.msi`         | Windows, installateur             |
  | `*.exe` (sans `setup`)         | Windows, exécutable portable      |
  | `*.dmg`, `*.pkg`               | macOS                             |
  | `*.AppImage`, `*.deb`, `*.rpm` | Linux                             |
  | `*.zip`, `*.tar.gz`, `*.7z`    | archive ; `portable` ou `server` dans le nom en font une version portable ou un serveur |

  Une version portable sans système dans son nom (`PixManager-0.3.0-portable.zip`) est
  rangée sous Windows. Toute autre archive doit nommer son système (`Galerisu_0.3.0_windows_x64-portable.zip`,
  `…-linux-x64.tar.gz`) ou être rangée dans un sous-dossier `windows/`, `macos/` ou `linux/`.
  Architectures : `x64` / `amd64` / `x86_64`, `aarch64` / `arm64`, `universal`.
- **Ignorés** : signatures du programme de mise à jour (`*.sig`), `*.app.tar.gz`, `*.md`,
  `*.txt`, `*.json`, fichiers cachés. Les signatures et archives `.app.tar.gz` servent aux
  mises à jour automatiques (plus bas), jamais au téléchargement.

## Publier une version

Automatiquement : le workflow de publication (README.md à la racine, « Publication »)
recopie les installateurs des releases GitHub de chaque application
(`scripts/recuperer-releases.mjs`, le texte nettoyé de la release devient `notes.md`) et
écrit `historique.json`, les notes de **toutes** ses releases (même celles dont les
installateurs ne sont plus gardés), puis construit et déploie le site. Ces notes s'affichent
sur la page de l'application (« Nouveautés ») et sur sa page « Notes de version »
(`#/<application>/notes`).

À la main :

1. Copier les installateurs dans `telechargements/<application>/<version>/` (et, si l'on veut,
   un `notes.md`).
2. Mettre à jour le manifeste : `npm run manifeste` (empreintes SHA-256 calculées pour les
   nouveaux fichiers seulement). `npm run dev` et `npm run build` le font aussi.

Sur un site déjà déployé, inutile de reconstruire : copier les fichiers dans le dossier
`telechargements/` du serveur, puis `node scripts/manifeste.mjs /chemin/vers/telechargements`.
Le site lit le manifeste à chaque visite.

## Mises à jour automatiques

Les applications listées dans `scripts/mises-a-jour.json` (pour l'instant Kagiryu) se mettent à
jour depuis ce site avec `tauri-plugin-updater`. Le site sert pour elles, dans
`telechargements/<application>/` :

- **`updates/stable.json`** et **`updates/beta.json`** : manifestes statiques du programme de
  mise à jour, écrits par `npm run manifeste` (donc aussi par `npm run dev` et
  `npm run build`) d'après les dossiers de version, logique dans
  `scripts/lib/mises-a-jour.mjs` :

  ```json
  {
    "version": "0.2.0",
    "notes": "contenu de notes.md",
    "pub_date": "2026-10-28T00:00:00Z",
    "platforms": {
      "windows-x86_64": { "signature": "contenu du .sig", "url": "https://…/Kagiryu_0.2.0_x64-setup.exe" }
    }
  }
  ```

  `beta.json` décrit la version la plus récente, finale ou préversion, qui a au moins un
  artefact signé ; `stable.json`, la version **finale** la plus récente qui en a un (une release
  marquée préversion sur GitHub compte comme préversion). Sans version qui convienne, le fichier
  est retiré. `pub_date` : la date de la release (`historique.json`), sinon celle du dossier de
  la version.
- **Artefacts signés** : un artefact est signé quand `<artefact>.sig` est à côté de lui, dans
  le dossier de la version. Plateformes servies :

  | Artefact                 | Plateformes                                             |
  | ------------------------ | ------------------------------------------------------- |
  | `*_x64-setup.exe`        | `windows-x86_64-nsis`, `windows-x86_64`                 |
  | `*_x64_*.msi`            | `windows-x86_64-msi`                                    |
  | `*_aarch64.app.tar.gz`   | `darwin-aarch64-app`, `darwin-aarch64`                  |
  | `*_x64.app.tar.gz`       | `darwin-x86_64-app`, `darwin-x86_64`                    |
  | `*_universal.app.tar.gz` | les quatre plateformes macOS, à défaut d'archive propre |
  | `*_amd64.AppImage`       | `linux-x86_64-appimage`, `linux-x86_64`                 |
  | `*_amd64.deb`            | `linux-x86_64-deb`                                      |
  | `*.x86_64.rpm`           | `linux-x86_64-rpm`                                      |

  La plateforme simple `<os>-<arch>` désigne l'installateur NSIS, l'archive `.app` ou
  l'AppImage : le programme de mise à jour s'y rabat quand la variante propre à son
  installation manque.
- **Adresses** : absolues, `<site>/telechargements/<application>/<version>/<fichier>`, chaque
  segment encodé. `<site>` vient de `scripts/mises-a-jour.json`
  (`https://bestiaire-apps.runasp.net`) ; la variable d'environnement `BESTIAIRE_URL` le
  remplace pour un autre hébergement (sous-dossier compris, sans barre oblique finale).
- **`freshness.json`** et **`freshness.json.sig`** : produits et signés par l'application, joints
  à ses releases ; `npm run releases` recopie ceux de la release la plus récente qui en a. Le site
  ne les modifie ni ne les régénère jamais : il les déploie tels quels.

`npm run releases` recopie aussi, pour ces applications seulement, les archives
`*.app.tar.gz` et les signatures `*.sig`. Ces fichiers ne sont jamais proposés au
téléchargement par le site. Le déploiement (`npm run deployer`, `npm run paquet`) les envoie
avec le reste, et les garde en ligne comme les installateurs (supprimés seulement avec
`--elaguer`).

Une application masquée (`false` dans `publication.json`) n'a rien de tout cela : ni
récupération, ni manifestes, ni déploiement. Les fichiers de mise à jour de Kagiryu ne seront
donc en ligne qu'une fois Kagiryu publiée.

Par la suite, à la main : déposer les artefacts et leurs `.sig` dans le dossier de la version,
`freshness.json` et sa signature dans le dossier de l'application, puis `npm run manifeste`.

