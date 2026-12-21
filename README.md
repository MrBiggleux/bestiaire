<p align="center">
  <img src="public/bestiaire.svg" width="96" alt="Bestiaire" />
</p>

<h1 align="center">Bestiaire</h1>

<p align="center">
  Le site vitrine de la suite Bestiaire et la page de téléchargement de ses applications.<br />
  Gitsune · Datanuki · Loginu · Makeneko · Snapitachi · Galerisu · Kodama · Kagiryu · Inkoi · Baku
</p>

---

Un site statique en React 19 + TypeScript (Vite), sans serveur ni dépendance extérieure à
l'exécution : aucune police, aucun script, aucune mesure d'audience chargés depuis un autre
domaine. Il se dépose tel quel sur n'importe quel hébergement statique (GitHub Pages,
Netlify, un NAS, un partage IIS…), à la racine d'un domaine ou dans un sous-dossier.

## Pages

- **Accueil** (`#/`) : la ronde des icônes, les cartes des applications, l'origine des
  noms (un mot de la technique + un animal du folklore japonais) et l'esprit de la suite.
- **Une application** (`#/gitsune`…) : présentation, captures d'écran (agrandissement plein
  écran), points forts, téléchargement adapté au système du visiteur.
- **Notes de version** (`#/gitsune/notes`…) : la frise de toutes les versions publiées d'une
  application, tirée automatiquement du texte de ses releases GitHub ; les nouveautés de la
  dernière version figurent aussi sur la page de l'application. Les notes sont affichées
  dans la langue du visiteur quand l'application les traduit (« Notes de version
  traduites »), sinon dans leur langue d'origine, signalée par un bandeau.
- **Téléchargements** (`#/telechargements`, `#/telechargements/loginu`) : les fichiers de
  la dernière version de chaque application, leurs empreintes SHA-256, les notes et les
  versions précédentes.

En français, en anglais et en serbe (alphabet latin), comme les applications : la langue du
navigateur, ou celle choisie dans l'en-tête (mémorisée). Thème clair ou sombre (suit le système, ou au choix), animations (désactivées si le système
demande moins de mouvement), transitions entre pages avec l'API View Transitions : l'icône
d'une application glisse de sa carte jusqu'à l'en-tête de sa page.

## Développer

Prérequis : Node.js 22.

```sh
npm install
npm run dev        # http://localhost:5173
npm run build      # site prêt à déployer dans dist/
npm run preview    # sert dist/ pour vérifier la version construite
```

Pour voir aussi les applications masquées (`false` dans `publication.json`) pendant le
développement, sans modifier ce fichier : créer `.env.development.local` (non suivi par Git) avec
la ligne `VITE_APPS_MASQUEES=1`, puis relancer `npm run dev`. Le site construit ne les montre
jamais.

Vérifications :

```sh
npm run format:check && npm run lint && npm run typecheck && npm test
```

## Notes de version traduites

Les notes d'une release sont dans la langue de l'application (le français, sauf indication
contraire). Ses traductions sont lues dans son dépôt, sur sa branche par défaut, par
`npm run releases` : un fichier Markdown par langue du site, une section `## <version>` par
version, au format des changelogs traduits de Baku (`src/help/changelog/<langue>.md`) ; les
commentaires et les versions restées à traduire (rien que des titres) sont ignorés. Elles vont
dans `historique.json` (`traductions` de chaque version) puis dans le manifeste, avec la langue
d'origine (`langueNotes`).

Réglage : `scripts/notes-traduites.json` (logique testée dans
`scripts/lib/notes-traduites.mjs`).

```json
{
  "langueParDefaut": "fr",
  "fichiers": "src/help/changelog/{langue}.md",
  "applications": { "baku": { "langue": "en" }, "inkoi": { "fichiers": false } }
}
```

Une application sans fichier de traduction garde ses notes d'origine ; une traduction ajoutée
après la release apparaît à la publication suivante du site.

## Publier ou masquer une application

`publication.json`, à la racine du dépôt, dit pour chaque application si elle est publiée :

```json
{
  "applications": {
    "gitsune": true,
    "galerisu": false
  }
}
```

- `true` : l'application est présentée sur le site, et ses installateurs sont récupérés
  (`npm run releases`), listés et déployés.
- `false` : elle disparaît de l'accueil, de sa page (son adresse mène à la page introuvable),
  des téléchargements, du pied de page et du logo ; ses installateurs ne sont ni récupérés, ni
  listés, ni copiés dans le site construit, même s'ils sont déjà dans
  `public/telechargements/`. Ceux qu'un déploiement précédent a mis chez l'hébergeur y
  restent jusqu'à un déploiement avec `--elaguer`.

Chaque application du catalogue doit y figurer : un oubli ne compile pas
(`npm run typecheck`), et les tests le vérifient aussi. Après un changement, republier le site
(tag, lancement manuel du workflow, ou `npm run deployer`).

Le dossier `public/skipped/` sert à garder en local des installateurs ou des paquets qu'on ne
veut pas publier : il n'est ni suivi par Git, ni copié dans le site construit.

## Téléchargements

Les installateurs se rangent dans `public/telechargements/<application>/<version>/`, non
suivis par Git ; `npm run manifeste` produit le manifeste lu par le site. Convention
complète : [public/telechargements/README.md](public/telechargements/README.md).

### Mises à jour automatiques

Kagiryu (et toute application listée dans `scripts/mises-a-jour.json`) se met à jour depuis
ce site, avec `tauri-plugin-updater` : `npm run manifeste` écrit
`telechargements/<application>/updates/stable.json` et `beta.json` d'après les artefacts
signés (`.sig`) des dossiers de version, `npm run releases` recopie aussi les `.sig`, les
archives macOS `.app.tar.gz` et les fichiers de fraîcheur signés par l'application
(`freshness.json`, `freshness.json.sig`, jamais modifiés par le site), et le déploiement les
garde en ligne comme les installateurs. Les adresses des manifestes sont absolues :
`https://bestiaire-apps.runasp.net` par défaut (`scripts/mises-a-jour.json`), ou la variable
`BESTIAIRE_URL`. Une application masquée n'a ni manifestes ni fichiers déployés : ceux de
Kagiryu ne seront en ligne qu'une fois Kagiryu publiée dans `publication.json`. Détails :
[public/telechargements/README.md](public/telechargements/README.md), « Mises à jour
automatiques ».

## Publication (GitHub Pages)

`.github/workflows/publication.yml` publie le site, installateurs compris, à chaque tag de
version (`git tag v0.2.0 && git push origin v0.2.0`), à la main depuis l'onglet Actions, ou
quand une application signale une nouvelle release. Il recopie les installateurs des releases
des applications (`npm run releases`, dépôts dans `scripts/depots.json`), construit le site et
le déploie sur GitHub Pages : `https://mrbiggleux.github.io/bestiaire/`.

Les applications, elles, lisent leurs téléchargements et leurs mises à jour sur
`https://bestiaire-apps.runasp.net` (adresse retenue le 2 novembre 2026 ; manifeste lu par la
mise à jour de Gitsune : `https://bestiaire-apps.runasp.net/telechargements/manifeste.json`).
Ce workflow ne publie pas sur cette adresse.

Le dépôt est public : GitHub Pages et les minutes Actions des runners standard sont gratuits.

À régler une fois dans le dépôt :

1. **Settings → Pages → Build and deployment → Source** : « GitHub Actions ».
2. **Settings → Environments → github-pages → Deployment branches and tags** : ajouter une
   règle de tag `v*` (par défaut, seule la branche principale peut déployer, et un tag serait
   refusé).
3. **Jeton de lecture des releases** : les dépôts des applications sont privés, le jeton du
   workflow ne les voit pas. Créer un jeton à grain fin (GitHub → Settings → Developer
   settings → Fine-grained tokens) limité aux dépôts de `scripts/depots.json`, permission
   **Contents : Read-only**, puis l'enregistrer dans **Settings → Secrets and variables →
   Actions** sous le nom `RELEASES_TOKEN`.
4. Facultatif : variable `MAX_VERSIONS` (même écran, onglet Variables), le nombre de versions
   gardées par application (1 par défaut). GitHub Pages refuse un site de plus de **1 Go** :
   la dernière version de chaque application, avec AppImage, approche déjà les 900 Mo. Le
   workflow affiche la taille du site dans son résumé et échoue avant le déploiement s'il
   dépasse la limite.

### Republier quand une application sort une release

Ajouter à la fin du workflow de release d'une application (avec, dans ce dépôt-là, un secret
`BESTIAIRE_TOKEN` : jeton à grain fin limité au dépôt `bestiaire`, permission
**Contents : Read and write**) :

```yaml
- name: Republier le site du Bestiaire
  env:
    GH_TOKEN: ${{ secrets.BESTIAIRE_TOKEN }}
  run: gh api repos/MrBiggleux/bestiaire/dispatches -f event_type=release-publiee
```

### Publier depuis une application, sans compiler sur Actions

Chaque application de la suite a `npm run publication -- --release` : elle compile ses
installateurs sur le poste, publie sa release GitHub avec eux (le workflow de release de
l'application ne recompile pas une release déjà pourvue) et envoie `release-publiee` à ce
dépôt, qui se republie ; seule la construction du site consomme des minutes. Détails :
`public/telechargements/README.md` et le README de chaque application.

### En local

```sh
GH_TOKEN=… npm run releases -- --apps loginu --versions 2
npm run dev
```

Sous Windows (PowerShell), le jeton se donne à part : `$env:GH_TOKEN = '…'`, puis
`npm run releases`. Sans jeton, les dépôts privés des applications sont introuvables.

## Publication chez un hébergeur

Le site est statique : il suffit de déposer le contenu de `dist/` à la racine du site chez
l'hébergeur (`www`, `public_html`…), à la racine d'un domaine ou dans un sous-dossier.

### Automatique, à chaque publication

Le workflow de publication déploie aussi chez l'hébergeur, par SFTP (SSH, à préférer) ou par
FTP chiffré (FTPS), dès que la variable `FTP_SERVEUR` existe (`scripts/deployer.mjs`). Dans
**Settings → Secrets and variables → Actions** :

| Nom                | Où       | Valeur                                                                                       |
| ------------------ | -------- | -------------------------------------------------------------------------------------------- |
| `FTP_SERVEUR`      | Variable | `sftp://ssh.exemple.fr` (SFTP, `:port` si besoin) ou `ftp.exemple.fr` (FTP)                  |
| `FTP_DOSSIER`      | Variable | dossier du site, relatif au dossier de connexion : `www`, `public_html`…                     |
| `FTP_UTILISATEUR`  | Secret   | identifiant                                                                                  |
| `FTP_MOT_DE_PASSE` | Secret   | mot de passe (SFTP : ou bien une clé, ci-dessous)                                            |
| `FTP_EMPREINTE`    | Variable | SFTP : empreinte de la clé du serveur, `SHA256:…` (voir plus bas), obligatoire               |
| `FTP_CLE`          | Secret   | SFTP, facultatif : clé privée (contenu complet) à la place du mot de passe                   |
| `FTP_CLE_PHRASE`   | Secret   | SFTP, facultatif : phrase de passe de cette clé                                              |
| `FTP_TLS`          | Variable | FTP, facultative : `explicite` (défaut, port 21), `implicite` (port 990), `aucun` (en clair) |
| `GITHUB_PAGES`     | Variable | `non` pour ne plus publier sur GitHub Pages (la limite de 1 Go ne s'applique alors plus)     |

**Empreinte du serveur SFTP** : elle garantit que le mot de passe ou la clé ne partent que
vers le vrai serveur. L'hébergeur la donne souvent dans son espace client ; sinon,
`ssh-keyscan ssh.exemple.fr | ssh-keygen -lf -` l'affiche (à comparer avec celle de
l'hébergeur), et `npm run deployer` en local la montre à la première connexion. Plusieurs
empreintes peuvent être séparées par des virgules.

**Clé SSH dédiée** (plutôt qu'un mot de passe) : `ssh-keygen -t ed25519 -f bestiaire-deploi`,
déclarer `bestiaire-deploi.pub` chez l'hébergeur (clés SSH autorisées), copier le contenu de
`bestiaire-deploi` dans le secret `FTP_CLE`, puis supprimer ce fichier du poste.

L'envoi est incrémental : l'empreinte de chaque fichier envoyé est gardée chez l'hébergeur
(`.deploiement-bestiaire.json`), et seuls les fichiers nouveaux ou modifiés repartent (les
installateurs déjà en ligne ne sont pas renvoyés), les pages en dernier. Ne sont supprimés que
les fichiers d'un déploiement précédent qui n'existent plus : un `.htaccess` ou tout autre
fichier déposé à la main n'est jamais touché. Les **installateurs** absents du site construit
ne sont jamais supprimés sans demande explicite : ils restent en ligne (sans être proposés par
le site), pour qu'un déploiement fait depuis un poste n'efface pas ceux de la CI, et
inversement. Pour faire le ménage, cocher « elaguer » en lançant le workflow à la main, ou
`npm run deployer -- --elaguer` en local. En FTPS, le certificat du serveur est vérifié :
utiliser le nom que l'hébergeur indique pour le FTP (celui de son certificat).

### À la main

```sh
GH_TOKEN=… npm run releases             # installateurs (facultatif)
npm run paquet                          # paquets/bestiaire-site-AAAA-MM-JJ.zip
```

L'archive est à décompresser à la racine du site (gestionnaire de fichiers de l'hébergeur).
Ou, directement par FTP depuis son poste (le mot de passe est demandé au clavier s'il n'est
pas dans `FTP_MOT_DE_PASSE`) :

```sh
GH_TOKEN=… npm run releases             # installateurs, avant le build
FTP_SERVEUR=sftp://ssh.exemple.fr FTP_UTILISATEUR=… FTP_DOSSIER=www npm run deployer -- --essai
FTP_SERVEUR=sftp://ssh.exemple.fr FTP_UTILISATEUR=… FTP_DOSSIER=www npm run deployer
```

`npm run deployer` construit le site, puis l'envoie : les installateurs récupérés juste avant
en font partie. Sous Windows (PowerShell) : `$env:GH_TOKEN = '…'`,
`$env:FTP_SERVEUR = 'sftp://ssh.exemple.fr'`, etc., puis `npm run releases` et
`npm run deployer`. `--essai` affiche ce qui serait envoyé, supprimé et gardé sans rien
changer ; `--elaguer` supprime aussi les installateurs qui ne sont plus dans le site ;
`--tout` renvoie tous les fichiers ; `--cle <fichier>` se connecte en SFTP avec une clé
privée. Sans `FTP_EMPREINTE`, l'empreinte du serveur SFTP est affichée et la connexion
demande confirmation.

## Code partagé des applications (kit)

Le dépôt porte aussi le code commun aux applications de la suite : crates Rust
`crates/bestiaire-*` (trousseau, client HTTP) et paquets TypeScript `packages/*`
(`@bestiaire/*`), utilisés par les applications en sous-module `vendor/bestiaire`. Le site
n'en dépend pas. Organisation, utilisation et versions (tags `kit-vX.Y.Z`) :
[docs/KIT.md](docs/KIT.md).

## Ajouter une application à la suite

1. Son entrée dans `src/data/applications.ts` (icônes des points forts, systèmes,
   captures), ses textes dans les trois langues (`src/i18n/applications/fr.ts`, `en.ts`,
   `sr.ts`), son dépôt dans `scripts/depots.json` et sa ligne dans `publication.json`
   (`false` tant qu'elle ne doit pas paraître).
2. Son icône : `public/apps/<id>.svg` (copie de `public/<id>.svg` de son dépôt).
3. Ses couleurs : le dégradé de son icône dans `src/styles/themes.css` (`[data-app='<id>']`).
4. Ses captures d'écran (WebP, 1440 × 900) dans `public/captures/`.

## Licence

[Mozilla Public License 2.0](LICENSE) (`MPL-2.0`), © 2026 MrBiggleux : site et kit (crates,
paquets `@bestiaire/*`, bibliothèque .NET). Une application peut utiliser le kit quelle que soit
sa licence, publique ou non ; un fichier du kit modifié et distribué doit l'être sous MPL-2.0,
avec son code source. Le code publié avant ce changement reste disponible sous licence MIT. Le code repris d'autres projets garde sa licence d'origine, indiquée à côté
(modèles T4 d'EF 6 et code de `dotnet-gcdump` / `dotnet-counters` : MIT).
