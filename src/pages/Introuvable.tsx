import { ArrowLeft } from 'lucide-react';
import { Lien } from '../components/Lien';
import { useT } from '../i18n';
import { LogoBestiaire } from '../components/LogoBestiaire';

export function Introuvable() {
  const t = useT();
  return (
    <div className="introuvable">
      <LogoBestiaire taille={72} anime />
      <h1>{t('introuvable.titre')}</h1>
      <p>{t('introuvable.texte')}</p>
      <Lien href="#/" className="bouton bouton-principal">
        <ArrowLeft size={16} aria-hidden /> {t('introuvable.retour')}
      </Lien>
    </div>
  );
}
