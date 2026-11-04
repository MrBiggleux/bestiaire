// Modèles T4 lus en texte (`?raw` de Vite) : l'application les fournit par `vite/client`, la
// vérification des types du kit par cette déclaration (motif plus étroit, sans conflit).
declare module '*.tt?raw' {
  const text: string;
  export default text;
}
