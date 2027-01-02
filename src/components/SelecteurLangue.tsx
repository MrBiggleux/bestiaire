import { Check, ChevronDown } from 'lucide-react';
import { useEffect, useId, useRef, useState } from 'react';
import { choisirLangue, infoLangue, LANGUES, useLangue, useT } from '../i18n';

/**
 * Choix de la langue : un bouton avec le drapeau de la langue courante, qui ouvre la liste
 * des langues (dessinée par le site, aux couleurs du thème, comme les menus des applications).
 */
export function SelecteurLangue() {
  const t = useT();
  const langue = useLangue();
  const [ouvert, setOuvert] = useState(false);
  const conteneur = useRef<HTMLDivElement>(null);
  // Astuce React : `useId` fournit un identifiant unique et stable, pour relier le bouton à
  // sa liste (aria-controls) sans risque de collision si le composant apparaît deux fois.
  const idListe = useId();
  const Drapeau = infoLangue(langue).drapeau;

  // Fermeture au clic en dehors et à la touche Échap.
  useEffect(() => {
    if (!ouvert) return;
    const clic = (evenement: PointerEvent) => {
      if (!conteneur.current?.contains(evenement.target as Node)) setOuvert(false);
    };
    const touche = (evenement: KeyboardEvent) => {
      if (evenement.key === 'Escape') setOuvert(false);
    };
    document.addEventListener('pointerdown', clic);
    document.addEventListener('keydown', touche);
    return () => {
      document.removeEventListener('pointerdown', clic);
      document.removeEventListener('keydown', touche);
    };
  }, [ouvert]);

  return (
    <div className="langue" ref={conteneur}>
      <button
        type="button"
        className="langue-bouton"
        aria-haspopup="listbox"
        aria-expanded={ouvert}
        aria-controls={idListe}
        aria-label={`${t('entete.langue')} : ${infoLangue(langue).nom}`}
        title={t('entete.langue')}
        onClick={() => setOuvert((o) => !o)}
      >
        <Drapeau className="drapeau" aria-hidden />
        <span>{langue.toUpperCase()}</span>
        <ChevronDown size={14} aria-hidden />
      </button>
      {ouvert && (
        <ul id={idListe} className="langue-liste" role="listbox" aria-label={t('entete.langue')}>
          {LANGUES.map((l) => (
            <li key={l.code} role="option" aria-selected={l.code === langue} lang={l.locale}>
              <button
                type="button"
                onClick={() => {
                  // La page bascule quand les textes de la langue sont arrivés (choisirLangue).
                  void choisirLangue(l.code);
                  setOuvert(false);
                }}
              >
                <l.drapeau className="drapeau" aria-hidden />
                <span>{l.nom}</span>
                {l.code === langue && <Check size={16} aria-hidden />}
              </button>
            </li>
          ))}
        </ul>
      )}
    </div>
  );
}
