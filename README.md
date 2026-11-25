<p align="center">
  <img src="public/bestiaire.svg" width="96" alt="Bestiaire" />
</p>

<h1 align="center">Bestiaire</h1>

<p align="center">
  Le site vitrine de la suite Bestiaire et la page de téléchargement de ses applications.<br />
  Gitsune · Datanuki · Loginu · Makeneko · Snapitachi · Galerisu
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
le déploie sur GitHub Pages : `https://mrbiggleux.github.io/bestiaire/`.

Les applications, elles, lisent leurs téléchargements et leurs mises à jour sur
`https://bestiaire-apps.runasp.net` (adresse retenue le 2 novembre 2026 ; manifeste lu par la
mise à jour de Gitsune : `https://bestiaire-apps.runasp.net/telechargements/manifeste.json`).
Ce workflow ne publie pas sur cette adresse.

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

## Code partagé des applications (kit)

Le dépôt porte aussi le code commun aux applications de la suite : crates Rust
`crates/bestiaire-*` (trousseau, client HTTP) et paquets TypeScript `packages/*`
(`@bestiaire/*`), utilisés par les applications en sous-module `vendor/bestiaire`. Le site
n'en dépend pas. Organisation, utilisation et versions (tags `kit-vX.Y.Z`) :
[docs/KIT.md](docs/KIT.md).

## Ajouter une application à la suite

1. Son entrée dans `src/data/applications.ts` (icônes des points forts, systèmes,
   captures), ses textes dans les trois langues (`src/i18n/applications/fr.ts`, `en.ts`,
   `sr.ts`) et son dépôt dans `scripts/depots.json`.
2. Son icône : `public/apps/<id>.svg` (copie de `public/<id>.svg` de son dépôt).
3. Ses couleurs : le dégradé de son icône dans `src/styles/themes.css` (`[data-app='<id>']`).
4. Ses captures d'écran (WebP, 1440 × 900) dans `public/captures/`.

## Licence

MIT.
