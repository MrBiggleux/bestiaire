<p align="center">
  <img src="public/bestiaire.svg" width="96" alt="Bestiaire" />
</p>

<h1 align="center">Bestiaire</h1>

<p align="center">
  Le site vitrine de la suite Bestiaire et la page de téléchargement de ses applications.<br />
  Gitsune · Datanuki · Loginu · Makeneko · Snapitachi · Galerisu · Kodama
</p>

---

Un site statique en React 19 + TypeScript (Vite), sans serveur ni dépendance extérieure à
l'exécution : aucune police, aucun script, aucune mesure d'audience chargés depuis un autre
domaine. Il se dépose tel quel sur n'importe quel hébergement statique (GitHub Pages,
Netlify, un NAS, un partage IIS…), à la racine d'un domaine ou dans un sous-dossier.

## Pages

- **Accueil** (`#/`) : la ronde des six icônes, les cartes des applications, l'origine des
  noms (un mot de la technique + un animal du folklore japonais) et l'esprit de la suite.
- **Une application** (`#/gitsune`…) : présentation, captures d'écran (agrandissement plein
  écran), points forts, téléchargement adapté au système du visiteur.
- **Notes de version** (`#/gitsune/notes`…) : la frise de toutes les versions publiées d'une
  application, tirée automatiquement du texte de ses releases GitHub ; les nouveautés de la
  dernière version figurent aussi sur la page de l'application.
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

Vérifications :

```sh
npm run format:check && npm run lint && npm run typecheck && npm test
```

## Téléchargements

Les installateurs se rangent dans `public/telechargements/<application>/<version>/`, non
suivis par Git ; `npm run manifeste` produit le manifeste lu par le site. Convention
complète : [public/telechargements/README.md](public/telechargements/README.md).

## Publication (GitHub Pages)

`.github/workflows/publication.yml` publie le site, installateurs compris, à chaque tag de
version (`git tag v0.2.0 && git push origin v0.2.0`), à la main depuis l'onglet Actions, ou
quand une application signale une nouvelle release. Il recopie les installateurs des releases
des applications (`npm run releases`, dépôts dans `scripts/depots.json`), construit le site et
le déploie. Adresse : `https://mrbiggleux.github.io/bestiaire/`.

Le dépôt peut rester privé : avec GitHub Pro, le site publié depuis un dépôt privé est public.

À régler une fois dans le dépôt :

1. **Settings → Pages → Build and deployment → Source** : « GitHub Actions ».
2. **Settings → Environments → github-pages → Deployment branches and tags** : ajouter une
   règle de tag `v*` (par défaut, seule la branche principale peut déployer, et un tag serait
   refusé).
3. **Jeton de lecture des releases** : les dépôts des applications sont privés, le jeton du
   workflow ne les voit pas. Créer un jeton à grain fin (GitHub → Settings → Developer
   settings → Fine-grained tokens) limité aux six dépôts de `scripts/depots.json`, permission
   **Contents : Read-only**, puis l'enregistrer dans **Settings → Secrets and variables →
   Actions** sous le nom `RELEASES_TOKEN`.
4. Facultatif : variable `MAX_VERSIONS` (même écran, onglet Variables), le nombre de versions
   gardées par application (1 par défaut). GitHub Pages refuse un site de plus de **1 Go** :
   la dernière version des six applications, avec AppImage, approche déjà les 900 Mo. Le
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

### En local

```sh
GH_TOKEN=… npm run releases -- --apps loginu --versions 2
npm run dev
```

## Publication chez un hébergeur

Le site est statique : il suffit de déposer le contenu de `dist/` à la racine du site chez
l'hébergeur (`www`, `public_html`…), à la racine d'un domaine ou dans un sous-dossier.

### Automatique, à chaque publication

Le workflow de publication déploie aussi par FTP chiffré (FTPS) dès que la variable
`FTP_SERVEUR` existe (`scripts/deployer.mjs`). Dans **Settings → Secrets and variables →
Actions** :

| Nom                | Où       | Valeur                                                                                   |
| ------------------ | -------- | ---------------------------------------------------------------------------------------- |
| `FTP_SERVEUR`      | Variable | `ftp.exemple.fr` (ou `ftp.exemple.fr:2121`)                                              |
| `FTP_DOSSIER`      | Variable | dossier du site chez l'hébergeur : `www`, `public_html`… (sa racine si absente)          |
| `FTP_TLS`          | Variable | facultative : `explicite` (défaut, port 21), `implicite` (port 990), `aucun` (en clair)  |
| `FTP_UTILISATEUR`  | Secret   | identifiant FTP                                                                          |
| `FTP_MOT_DE_PASSE` | Secret   | mot de passe FTP                                                                         |
| `GITHUB_PAGES`     | Variable | `non` pour ne plus publier sur GitHub Pages (la limite de 1 Go ne s'applique alors plus) |

L'envoi est incrémental : l'empreinte de chaque fichier envoyé est gardée chez l'hébergeur
(`.deploiement-bestiaire.json`), et seuls les fichiers nouveaux ou modifiés repartent (les
installateurs déjà en ligne ne sont pas renvoyés), les pages en dernier. Ne sont supprimés que
les fichiers d'un déploiement précédent qui n'existent plus : un `.htaccess` ou tout autre
fichier déposé à la main n'est jamais touché. Le certificat du serveur est vérifié : utiliser le
nom que l'hébergeur indique pour le FTP (celui de son certificat).

### À la main

```sh
GH_TOKEN=… npm run releases             # installateurs (facultatif)
npm run paquet                          # paquets/bestiaire-site-AAAA-MM-JJ.zip
```

L'archive est à décompresser à la racine du site (gestionnaire de fichiers de l'hébergeur).
Ou, directement par FTP depuis son poste (le mot de passe est demandé au clavier s'il n'est
pas dans `FTP_MOT_DE_PASSE`) :

```sh
npm run build
FTP_SERVEUR=ftp.exemple.fr FTP_UTILISATEUR=… FTP_DOSSIER=www npm run deployer -- --essai
FTP_SERVEUR=ftp.exemple.fr FTP_UTILISATEUR=… FTP_DOSSIER=www npm run deployer
```

Sous Windows (PowerShell) : `$env:FTP_SERVEUR = 'ftp.exemple.fr'`, etc., puis
`npm run deployer`. `--essai` affiche ce qui serait envoyé et supprimé sans rien changer ;
`--tout` renvoie tous les fichiers.

## Ajouter une application à la suite

1. Son entrée dans `src/data/applications.ts` (icônes des points forts, systèmes,
   captures), ses textes dans les trois langues (`src/i18n/applications/fr.ts`, `en.ts`,
   `sr.ts`) et son dépôt dans `scripts/depots.json`.
2. Son icône : `public/apps/<id>.svg` (copie de `public/<id>.svg` de son dépôt).
3. Ses couleurs : le dégradé de son icône dans `src/styles/themes.css` (`[data-app='<id>']`).
4. Ses captures d'écran (WebP, 1440 × 900) dans `public/captures/`.

## Licence

MIT.
