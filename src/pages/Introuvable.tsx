import { ArrowLeft } from 'lucide-react';
import { Lien } from '../components/Lien';
import { LogoBestiaire } from '../components/LogoBestiaire';

export function Introuvable() {
  return (
    <div className="introuvable">
      <LogoBestiaire taille={72} anime />
      <h1>Cet animal s’est échappé</h1>
      <p>La page demandée n’existe pas, ou plus.</p>
      <Lien href="#/" className="bouton bouton-principal">
        <ArrowLeft size={16} aria-hidden /> Retour à l’accueil
      </Lien>
    </div>
  );
}
