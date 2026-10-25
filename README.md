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
- **Téléchargements** (`#/telechargements`, `#/telechargements/loginu`) : les fichiers de
  la dernière version de chaque application, leurs empreintes SHA-256, les notes et les
  versions précédentes.

Thème clair ou sombre (suit le système, ou au choix), animations (désactivées si le système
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

## Ajouter une application à la suite

1. Son entrée dans `src/data/applications.ts` (textes, points forts, systèmes, captures).
2. Son icône : `public/apps/<id>.svg` (copie de `public/<id>.svg` de son dépôt).
3. Ses couleurs : le dégradé de son icône dans `src/styles/themes.css` (`[data-app='<id>']`).
4. Ses captures d'écran (WebP, 1440 × 900) dans `public/captures/`.

## Licence

MIT.
