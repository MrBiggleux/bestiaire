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
│   │   ├── Gitsune_0.3.0_x64-setup.exe.sig  signature minisign (facultatif)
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
└── kodama/<version>/…
```

- **Dossier d'application** : l'identifiant de `src/data/applications.ts` (`gitsune`,
  `datanuki`, `loginu`, `makeneko`, `snapitachi`, `galerisu`, `kodama`).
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
- **Signatures** : `<fichier>.sig`, signature minisign d'un installateur faite par
  `tauri signer sign`, à côté de lui (voir ci-dessous). Une signature orpheline (fichier absent
  ou ignoré, comme `*.app.tar.gz.sig`) est ignorée.
- **Ignorés** : `*.app.tar.gz`, `*.md`, `*.txt`, `*.json`, fichiers cachés.

## Signatures des mises à jour

Les applications de la suite (Gitsune, Baku…) se mettent à jour depuis ce site : elles lisent
`manifeste.json`, téléchargent l'installateur de leur système, vérifient sa taille et son
empreinte SHA-256 et, quand une clé publique minisign est compilée (`GITSUNE_UPDATE_PUBKEY`,
`BAKU_UPDATE_PUBKEY`…), sa signature : un fichier non signé est alors refusé.

La signature d'un installateur est une **entrée à part** de `fichiers`, servie à côté de lui :

```json
{ "nom": "Gitsune_0.3.0_x64-setup.exe", "chemin": "gitsune/0.3.0/Gitsune_0.3.0_x64-setup.exe",
  "os": "windows", "arch": "x64", "format": "exe", "nature": "installateur", "taille": 42553042, … },
{ "nom": "Gitsune_0.3.0_x64-setup.exe.sig", "chemin": "gitsune/0.3.0/Gitsune_0.3.0_x64-setup.exe.sig",
  "os": "windows", "arch": "x64", "format": "sig", "nature": "signature", "taille": 420, … }
```

- **Nom** : celui de l'installateur suivi de `.sig` ; c'est ainsi que le programme de mise à jour
  des applications la trouve (`pick_file` de `src-tauri/src/updater.rs`), puis la lit à son
  `chemin` (contenu tel que `tauri signer sign` l'écrit : texte en base64).
- **Nature** `signature`, format `sig`, système et architecture de l'installateur : jamais
  confondue avec un installateur, et jamais proposée par le site (`sansSignatures` de
  `src/lib/telechargements.ts`).
- Un installateur sans `.sig` n'a pas d'entrée de signature : les applications sans clé
  compilée le prennent, celles qui en ont une le refusent.

Ce format est celui que les applications lisaient déjà (plutôt que le contenu de la signature
dans l'entrée de l'installateur, comme le `latest.json` de Tauri) : elles n'ont rien à changer
pour vérifier les signatures, seulement leur clé publique à compiler. Une signature pèse
quelques centaines d'octets : rien à côté des installateurs dans la taille du site (GitHub
Pages, `MAX_VERSIONS`).

## Publier une version

Automatiquement : le workflow de publication (README.md à la racine, « Publication »)
recopie les installateurs des releases GitHub de chaque application, avec leurs signatures
`.sig` (`scripts/recuperer-releases.mjs`, le texte nettoyé de la release devient `notes.md`) et
écrit `historique.json`, les notes de **toutes** ses releases (même celles dont les
installateurs ne sont plus gardés), puis construit et déploie le site. Ces notes s'affichent
sur la page de l'application (« Nouveautés ») et sur sa page « Notes de version »
(`#/<application>/notes`).

Depuis une application, sans compilation sur GitHub Actions : chaque application de la suite
a `npm run publication` (son README, « Publier une version soi-même »), qui compile sur le
poste et écrit `<version>/notes.md`, les installateurs et `historique.json` :

- avec `--release`, il publie aussi la release GitHub de l'application (installateurs
  compilés sur le poste) et prévient ce site, qui se republie : c'est la voie pour le site
  déployé sur GitHub Pages ;
- avec `--sortie ../bestiaire/public/telechargements/<application>`, il écrit directement
  ici (site servi depuis ce poste ou copié sur un serveur).

Une version déposée ainsi sans release n'est jamais retirée par `npm run releases`, et son
entrée de `historique.json` est gardée à côté de celles des releases.

À la main :

1. Copier les installateurs dans `telechargements/<application>/<version>/`, avec leurs
   signatures `<installateur>.sig` (et, si l'on veut, un `notes.md`).
2. Mettre à jour le manifeste : `npm run manifeste` (empreintes SHA-256 calculées pour les
   nouveaux fichiers seulement). `npm run dev` et `npm run build` le font aussi. Les notes
   de version viennent de `historique.json`, complété des `notes.md` des versions qui n'y
   sont pas.

Sur un site déjà déployé, inutile de reconstruire : copier les fichiers dans le dossier
`telechargements/` du serveur, puis `node scripts/manifeste.mjs /chemin/vers/telechargements`.
Le site lit le manifeste à chaque visite.
